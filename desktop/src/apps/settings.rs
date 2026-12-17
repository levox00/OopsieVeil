//! App preferences are independent of per-profile autosave.
//! Login never starts a capture or restores a previously selected file.
use super::{State, policy};
use rune::{LoginItemOptions, LoginItemStatus, login_item};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

pub const INSTANCE: &str = "com.levox00.OopsieVeil";
pub const STARTUP: &str = "--startup";

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Preferences {
    pub autosave: bool,
    pub minimized: bool,
    pub keep_running: bool,
    pub paused: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            autosave: true,
            minimized: false,
            keep_running: true,
            paused: false,
        }
    }
}

impl Preferences {
    fn path() -> io::Result<PathBuf> {
        Ok(PathBuf::from(
            std::env::var_os("LOCALAPPDATA")
                .ok_or_else(|| io::Error::other("Local settings unavailable"))?,
        )
        .join("OopsieVeil")
        .join("settings-v1.json"))
    }
    pub fn load() -> io::Result<Self> {
        Self::read(&Self::path()?)
    }
    fn read(path: &std::path::Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(data) => Ok(serde_json::from_slice(&data)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    fn save(self) -> io::Result<()> {
        let path = Self::path()?;
        Self::read(&path)?;
        policy::write_json(&path, &self)
    }
}

fn registration() -> LoginItemOptions {
    LoginItemOptions::new()
        .app_id("OopsieVeil")
        .display_name("OopsieVeil")
        .arg(STARTUP)
}

pub fn login_status(headless: bool) -> LoginItemStatus {
    if headless {
        LoginItemStatus::Disabled
    } else {
        login_item::status_with(&registration())
    }
}

impl State {
    pub(super) fn set_login(&mut self) {
        let enable = self.login == LoginItemStatus::Disabled;
        self.login_error = false;
        if self.headless {
            self.login = if enable {
                LoginItemStatus::Enabled
            } else {
                LoginItemStatus::Disabled
            };
        } else {
            match login_item::set_enabled_with(enable, &registration()) {
                Ok(status) => self.login = status,
                Err(_) => self.login_error = true,
            }
        }
    }

    fn set_preferences(&mut self, next: Preferences) -> bool {
        if self.read_only {
            return false;
        }
        self.save_error = !self.headless && next.save().is_err();
        if self.save_error {
            return false;
        }
        self.prefs = next;
        true
    }

    pub(super) fn toggle_autosave(&mut self) {
        if self.read_only {
            return;
        }
        if !self.prefs.autosave && self.session_changed {
            // Validate and write both stores before allowing future edits to re-read them.
            if self
                .profiles
                .persist_session()
                .and_then(|_| self.rules.persist_session())
                .is_err()
            {
                self.save_error = true;
                return;
            }
        }
        if self.set_preferences(Preferences {
            autosave: !self.prefs.autosave,
            ..self.prefs
        }) {
            self.session_changed = false;
        }
    }

    pub(super) fn toggle_keep_running(&mut self) {
        self.set_preferences(Preferences {
            keep_running: !self.prefs.keep_running,
            ..self.prefs
        });
    }
    pub(super) fn toggle_minimized(&mut self) {
        self.set_preferences(Preferences {
            minimized: !self.prefs.minimized,
            ..self.prefs
        });
    }
    pub(super) fn toggle_runtime(&mut self) {
        if self.set_preferences(Preferences {
            paused: !self.prefs.paused,
            ..self.prefs
        }) {
            self.cancel_picker();
            if self.prefs.paused {
                self.live = None;
            }
            self.update_runtime();
            self.sync_outputs();
        }
    }

    pub(super) fn keep_after_close(&self) -> bool {
        self.prefs.keep_running && self.runtime.is_some() && !self.prefs.paused
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options_survive_restart_and_corrupt_data_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        assert!(Preferences::read(&path).unwrap().autosave);
        let prefs = Preferences {
            minimized: true,
            keep_running: false,
            paused: true,
            autosave: false,
        };
        policy::write_json(&path, &prefs).unwrap();
        assert_eq!(Preferences::read(&path).unwrap(), prefs);
        fs::write(&path, "{").unwrap();
        assert!(Preferences::read(&path).is_err());
    }
    #[test]
    fn simulated_login_is_independent_of_capture_and_auto_save() {
        let mut s = State::new(true);
        assert!(!s.keep_after_close());
        s.set_login();
        s.toggle_minimized();
        s.toggle_autosave();
        assert!(s.login.is_enabled() && s.prefs.minimized && !s.prefs.autosave);
        s.toggle(0);
        assert!(s.session_changed);
        s.toggle_runtime();
        assert!(!s.keep_after_close() && s.runtime.is_none() && s.live.is_none());
        s.toggle_autosave();
        s.set_login();
        assert!(!s.login.is_enabled() && !s.session_changed);
        assert!(s.pending.is_none());
    }
}
