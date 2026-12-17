//! Public replacement preferences only. Source values never enter this store.
use rune::TextEdit;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};
use veil_bridge::Packet;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Random,
    Custom,
    Placeholder,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Random => "Random",
            Self::Custom => "Custom",
            Self::Placeholder => "Placeholder",
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mode {
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alias: String,
}

impl Mode {
    fn valid(&self, field: usize) -> bool {
        let value = self.alias.as_str();
        if self.kind != Kind::Custom {
            return value.is_empty();
        }
        !value.is_empty()
            && value == value.trim()
            && Packet::new(value).is_some()
            && if matches!(field, 1 | 4) {
                value.len() <= 20
                    && value
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            } else {
                value.chars().count() <= 32
            }
    }
}

pub type Modes = [Mode; 7];

pub struct Editor {
    pub field: usize,
    pub kind: Kind,
    pub text: TextEdit,
    pub all: bool,
}

impl Editor {
    pub fn new(field: usize, mode: &Mode) -> Self {
        Self {
            field,
            kind: mode.kind,
            text: TextEdit::new(&mode.alias),
            all: false,
        }
    }

    pub fn choice(&self) -> Option<Mode> {
        let alias = if self.kind == Kind::Custom {
            self.text.text.trim().to_owned()
        } else {
            String::new()
        };
        let mode = Mode {
            kind: self.kind,
            alias,
        };
        mode.valid(self.field).then_some(mode)
    }
}

#[derive(Default)]
pub struct Profiles {
    path: Option<PathBuf>,
    entries: BTreeMap<String, Modes>,
}

impl Profiles {
    pub fn load() -> io::Result<Self> {
        let local = std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other("Local settings unavailable"))?;
        Self::open(
            PathBuf::from(local)
                .join("OopsieVeil")
                .join("modes-v1.json"),
        )
    }

    fn open(path: PathBuf) -> io::Result<Self> {
        let entries: BTreeMap<String, Modes> = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e),
        };
        if entries
            .values()
            .any(|m| m.iter().enumerate().any(|(i, v)| !v.valid(i)))
        {
            return Err(io::Error::other("Invalid replacement"));
        }
        Ok(Self {
            path: Some(path),
            entries,
        })
    }

    pub fn get(&self, id: &str) -> Modes {
        self.entries.get(id).cloned().unwrap_or_default()
    }

    pub fn changed(&self, id: &str) -> bool {
        self.entries.contains_key(id)
    }

    pub fn persist_session(&self) -> io::Result<()> {
        if let Some(path) = &self.path {
            Self::open(path.clone())?;
            veil_dummy::policy::write_json(path, &self.entries)?;
        }
        Ok(())
    }

    pub fn save(&mut self, id: &str, draft: &Editor, persist: bool) -> io::Result<()> {
        let mode = draft
            .choice()
            .ok_or_else(|| io::Error::other("Invalid alias"))?;
        let path = self.path.as_ref().filter(|_| persist);
        let mut next = match path {
            Some(path) => Self::open(path.clone())?.entries,
            None => self.entries.clone(),
        };
        let fields = next.entry(id.into()).or_default();
        if draft.all && mode.kind != Kind::Custom {
            fields.fill(mode);
        } else {
            fields[draft.field] = mode;
        }
        if *fields == Modes::default() {
            next.remove(id);
        }
        if let Some(path) = path {
            veil_dummy::policy::write_json(path, &next)?;
        }
        self.entries = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_round_trip_and_clear_replaced_aliases() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("modes.json");
        let mut store = Profiles::open(path.clone()).unwrap();
        let mut edit = Editor::new(0, &Mode::default());
        edit.kind = Kind::Custom;
        assert!(edit.choice().is_none());
        edit.text = TextEdit::new("   Presenter   ");
        store.save("lab", &edit, false).unwrap();
        assert!(!path.exists());
        store.persist_session().unwrap();
        let mut store = Profiles::open(path.clone()).unwrap();
        assert_eq!(store.get("lab")[0].alias, "Presenter");
        assert!(!store.changed("other"));
        edit.kind = Kind::Placeholder;
        edit.all = true;
        store.save("lab", &edit, true).unwrap();
        assert!(
            store
                .get("lab")
                .iter()
                .all(|m| m.kind == Kind::Placeholder && m.alias.is_empty())
        );
        assert!(!fs::read_to_string(&path).unwrap().contains("Presenter"));
        edit.kind = Kind::Random;
        store.save("lab", &edit, true).unwrap();
        assert!(!store.changed("lab"));
        fs::write(&path, "bad").unwrap();
        assert!(store.save("lab", &edit, true).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "bad");
    }

    #[test]
    fn custom_limits_match_the_runtime() {
        let mut edit = Editor::new(0, &Mode::default());
        edit.kind = Kind::Custom;
        for (text, normal, restricted) in [
            ("A-1", true, true),
            ("x@y", true, false),
            ("a\nb", false, false),
            (&"é".repeat(32), true, false),
            (&"x".repeat(33), false, false),
            (&"🪐".repeat(32), false, false),
        ] {
            edit.text = TextEdit::new(text);
            for field in 0..7 {
                edit.field = field;
                assert_eq!(
                    edit.choice().is_some(),
                    if matches!(field, 1 | 4) {
                        restricted
                    } else {
                        normal
                    }
                );
            }
        }
    }
}
