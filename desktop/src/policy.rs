//! Only exceptions to the default are stored, keyed by a digest of the shell ID.
use std::{collections::BTreeMap, fs, io, path::PathBuf};
use veil_bridge::{DEFAULT_RULES, ENABLED};

// The high byte is local policy only. The runtime still receives exactly one byte.
const DETACHED: u16 = 1 << 8;
const BASE: u16 = DEFAULT_RULES as u16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Flags(u8),
    Enable,
    Disable,
    Detach,
    Restore,
}

impl Edit {
    fn apply(self, current: u16) -> u16 {
        match self {
            Self::Flags(flags) => (current & DETACHED) | u16::from(flags),
            Self::Enable => current | u16::from(ENABLED),
            Self::Disable => current & !u16::from(ENABLED),
            Self::Detach => current | DETACHED,
            Self::Restore => current & !DETACHED,
        }
    }
}

pub const LAB_ID: &str = "oopsieveil:lab:v1";

pub fn key(id: &str) -> String {
    blake3::hash(id.as_bytes()).to_hex().to_string()
}

#[derive(Default)]
pub struct Rules {
    path: Option<PathBuf>,
    entries: BTreeMap<String, u16>,
}

impl Rules {
    pub fn load() -> io::Result<Self> {
        let local = std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other("Local settings unavailable"))?;
        Self::from_dir(PathBuf::from(local).join("OopsieVeil"))
    }

    fn from_dir(dir: PathBuf) -> io::Result<Self> {
        let path = dir.join("apps-v2.json");
        if path.try_exists()? {
            return Self::open(path);
        }
        // v1 enabled apps implicitly. Its enable bit is not proof of opt-in.
        // Copy only field preferences into memory until the first explicit edit.
        let mut rules = Self::open(dir.join("apps-v1.json"))?;
        rules.path = Some(path);
        rules.entries.retain(|_, flags| {
            *flags &= BASE;
            *flags != BASE
        });
        Ok(rules)
    }

    pub fn open(path: PathBuf) -> io::Result<Self> {
        let entries = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e),
        };
        if entries.values().any(|&value| value > 0x1ff) {
            return Err(io::Error::other("Unknown app policy bits"));
        }
        Ok(Self {
            path: Some(path),
            entries,
        })
    }

    pub fn get(&self, id: &str) -> u8 {
        self.entries.get(id).copied().unwrap_or(BASE) as u8
    }

    pub fn detached(&self, id: &str) -> bool {
        self.entries
            .get(id)
            .is_some_and(|bits| bits & DETACHED != 0)
    }

    pub fn needs_runtime(&self) -> bool {
        self.entries
            .values()
            .any(|bits| bits & (DETACHED | u16::from(ENABLED)) == u16::from(ENABLED))
    }

    pub fn effective(&self, id: &str) -> u8 {
        if self.detached(id) {
            DEFAULT_RULES
        } else {
            self.get(id)
        }
    }

    pub fn set(&mut self, id: &str, value: u8) -> io::Result<()> {
        self.edit([id], Edit::Flags(value)).map(|_| ())
    }

    /// Apply a profile change only to this running process.
    pub fn edit_session<'a>(
        &mut self,
        ids: impl IntoIterator<Item = &'a str>,
        action: Edit,
    ) -> io::Result<usize> {
        let path = self.path.take();
        let result = self.edit(ids, action);
        self.path = path;
        result
    }

    pub fn persist_session(&self) -> io::Result<()> {
        if let Some(path) = &self.path {
            Self::open(path.clone())?;
            write_json(path, &self.entries)?;
        }
        Ok(())
    }

    pub fn edit<'a>(
        &mut self,
        ids: impl IntoIterator<Item = &'a str>,
        edit: Edit,
    ) -> io::Result<usize> {
        // Re-read to retain changes made by another window. Never overwrite bad JSON.
        let mut next = match &self.path {
            Some(path) if path.try_exists()? => Self::open(path.clone())?.entries,
            _ => self.entries.clone(),
        };
        let mut count = 0;
        for id in ids {
            let prev = next.get(id).copied().unwrap_or(BASE);
            let value = edit.apply(prev);
            if value == prev {
                continue;
            }
            if value == BASE {
                next.remove(id);
            } else {
                next.insert(id.to_owned(), value);
            }
            count += 1;
        }
        if count == 0 {
            self.entries = next;
            return Ok(0);
        }
        if let Some(path) = &self.path {
            write_json(path, &next)?;
        }
        self.entries = next;
        Ok(count)
    }
}

pub fn write_json(path: &std::path::Path, value: &impl serde::Serialize) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("No settings directory"))?;
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut temp, value)?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use veil_bridge::hides;

    #[test]
    fn session_edits_only_reach_disk_when_enabled() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("prefs.json");
        let mut rules = Rules::open(path.clone()).unwrap();
        rules.edit_session(["test"], Edit::Enable).unwrap();
        assert!(!path.exists());
        rules.persist_session().unwrap();
        assert_eq!(
            Rules::open(path).unwrap().get("test"),
            veil_bridge::REPLACE_ALL
        );
    }

    #[test]
    fn exceptions_survive_restart_and_toggling_only_for_the_chosen_app() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("apps.json");
        let mut rules = Rules::open(path.clone()).unwrap();
        let a = key("one");
        let b = key("two");
        assert!((0..7).all(|i| !hides(rules.get(&a), i)));
        rules.set(&a, rules.get(&a) ^ ENABLED).unwrap();
        assert!((0..7).all(|i| hides(rules.get(&a), i)));
        rules.set(&a, rules.get(&a) ^ 2).unwrap();
        rules.set(&a, rules.get(&a) ^ ENABLED).unwrap();
        let mut reopened = Rules::open(path.clone()).unwrap();
        assert_eq!(reopened.get(&a) & ENABLED, 0);
        reopened.set(&a, reopened.get(&a) ^ ENABLED).unwrap();
        assert!(!hides(reopened.get(&a), 1));
        assert!(hides(reopened.get(&a), 2));
        assert_eq!(reopened.get(&b), DEFAULT_RULES);
        reopened.set(&a, DEFAULT_RULES).unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "{}");
    }

    #[test]
    fn legacy_defaults_never_opt_in_and_explicit_enables_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let load = || Rules::from_dir(dir.path().to_owned()).unwrap();
        let old = dir.path().join("apps-v1.json");
        let v1 = r#"{"a":254,"b":127,"c":255,"d":123}"#;
        fs::write(&old, v1).unwrap();
        let mut rules = load();
        assert_eq!(rules.get("a"), 126);
        assert_eq!(rules.get("b"), DEFAULT_RULES);
        assert_eq!(rules.get("c"), DEFAULT_RULES);
        assert_eq!(rules.get("d"), 123);
        assert!(!dir.path().join("apps-v2.json").exists());
        rules.set("c", veil_bridge::REPLACE_ALL).unwrap();
        let saved = load();
        assert_eq!(saved.get("c"), veil_bridge::REPLACE_ALL);
        assert_eq!(saved.get("a"), 126);
        assert_eq!(saved.get("d"), 123);
        assert_eq!(fs::read_to_string(old).unwrap(), v1);
    }

    #[test]
    fn detach_and_restore_are_independent_of_switches_across_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let load = || Rules::from_dir(dir.path().to_owned()).unwrap();
        let mut rules = load();
        rules.set("a", 254).unwrap();
        assert_eq!(rules.edit(["a", "b"], Edit::Detach).unwrap(), 2);
        let mut rules = load();
        assert!(rules.detached("b"));
        assert_eq!(rules.get("a"), 254);
        assert_eq!(rules.effective("a"), DEFAULT_RULES);
        rules.edit(["a", "b"], Edit::Enable).unwrap();
        assert_eq!(rules.effective("b"), DEFAULT_RULES);
        rules.edit(["a"], Edit::Restore).unwrap();
        assert_eq!(load().effective("a"), 254);
        assert!(load().detached("b"));
        rules.edit(["a", "b"], Edit::Disable).unwrap();
        rules.edit(["b"], Edit::Restore).unwrap();
        assert_eq!(load().get("a"), 126);
        assert_eq!(load().get("b"), DEFAULT_RULES);
    }

    #[test]
    fn corrupted_file_is_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("apps.json");
        let mut rules = Rules::open(path.clone()).unwrap();
        fs::write(&path, "broken").unwrap();
        assert!(rules.set(&key("one"), 0).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "broken");
    }
}
