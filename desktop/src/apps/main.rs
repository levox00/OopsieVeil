#![windows_subsystem = "windows"]
//! English app picker. Selection is a policy, never proof of a connection.
mod capture;
mod catalog;
mod fields;
mod live;
mod modes;
mod settings;
mod share;
mod ui;
use std::{
    hash::{BuildHasher, RandomState},
    rc::Rc,
};

use rune::{AppSpec, Key, Pixels, TextEdit, Waker};
use std::sync::mpsc::{self, Receiver};
use veil_bridge::{DEFAULT_RULES, ENABLED, HIDE_ALL, Packet, Request};
use veil_dummy::{
    plugin::{Plugin, VALUES},
    policy::{self, Edit, Rules},
};

struct App {
    id: String,
    name: String,
    likely_game: bool,
    icon: Option<Pixels>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    All,
    Enabled,
    Disabled,
}

impl Scope {
    fn includes(self, flags: u8) -> bool {
        match self {
            Self::All => true,
            Self::Enabled => flags & ENABLED != 0,
            Self::Disabled => flags & ENABLED == 0,
        }
    }
}

enum Scan {
    Batch(Vec<catalog::Entry>),
    Done(bool),
}

struct State {
    prefs: settings::Preferences,
    settings_open: bool,
    login: rune::LoginItemStatus,
    login_error: bool,
    session_changed: bool,
    minimize_once: bool,
    owner: Rc<std::cell::OnceCell<rune::WindowHandle>>,
    live: Option<live::Connection>,
    pending: Option<capture::Picker>,
    source_error: bool,
    allow_originals: bool,
    logo: Pixels,
    apps: Vec<App>,
    rules: Rules,
    profiles: modes::Profiles,
    editor: Option<modes::Editor>,
    runtime: Option<Rc<Plugin>>,
    session: share::Session,
    search: TextEdit,
    motion_paused: bool,
    exceptions: bool,
    bulk: Option<Scope>,
    include_games: bool,
    feedback: Option<String>,
    detail: Option<usize>,
    waker: Option<Waker>,
    loading: Option<Receiver<Scan>>,
    first_batch: bool,
    discovery_error: bool,
    save_error: bool,
    read_only: bool,
    headless: bool,
}

impl State {
    fn new(headless: bool) -> Self {
        let logo = Pixels::from_rgba(
            128,
            128,
            include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
        );
        let lab = App {
            id: policy::key(policy::LAB_ID),
            name: "OopsieVeil Lab".to_string(),
            likely_game: false,
            icon: Some(logo.clone()),
        };
        let saved = if headless {
            Ok(Rules::default())
        } else {
            Rules::load()
        };
        let loaded = if headless {
            Ok(modes::Profiles::default())
        } else {
            modes::Profiles::load()
        };
        let options = if headless {
            Ok(settings::Preferences::default())
        } else {
            settings::Preferences::load()
        };
        let read_only = saved.is_err() || loaded.is_err() || options.is_err();
        let prefs = options.unwrap_or_default();
        let profiles = loaded.unwrap_or_default();
        let runtime = saved
            .as_ref()
            .ok()
            .filter(|r| !read_only && !prefs.paused && r.needs_runtime())
            .and_then(|_| Plugin::open())
            .map(Rc::new);
        let seed = RandomState::new().hash_one("share");
        let rules = saved
            .as_ref()
            .ok()
            .filter(|_| runtime.is_some())
            .map(|r| r.effective(&lab.id))
            .unwrap_or(DEFAULT_RULES);
        Self {
            prefs,
            settings_open: false,
            login: settings::login_status(headless),
            login_error: false,
            session_changed: false,
            minimize_once: false,
            session: share::Session::new(runtime.as_deref(), seed, rules, profiles.get(&lab.id)),
            profiles,
            editor: None,
            logo,
            apps: vec![
                lab,
                App {
                    id: policy::key("oopsieveil:other-window:v1"),
                    name: "Other window".into(),
                    icon: None,
                    likely_game: false,
                },
            ],
            owner: Rc::default(),
            live: None,
            pending: None,
            source_error: false,
            allow_originals: false,
            read_only,
            rules: saved.unwrap_or_default(),
            runtime,
            search: TextEdit::new(""),
            motion_paused: false,
            exceptions: false,
            bulk: None,
            include_games: false,
            feedback: None,
            detail: None,
            waker: None,
            loading: None,
            first_batch: true,
            discovery_error: false,
            save_error: false,
            headless,
        }
    }

    fn init() -> Self {
        let headless = rune::is_headless();
        let mut state = Self::new(headless);
        if headless {
            // Fixed virtual clocks must not race the shell worker. No settings I/O.
            state.scan(None);
            if let Some(rx) = state.loading.take() {
                for update in rx {
                    state.apply(update);
                }
            }
        }
        state
    }

    fn refresh(&mut self) {
        if self.loading.is_some() || self.headless || self.detail.is_some() {
            return;
        }
        self.scan(self.waker.clone());
    }

    fn scan(&mut self, waker: Option<Waker>) {
        let (send, receive) = mpsc::channel();
        self.loading = Some(receive);
        self.first_batch = true;
        self.discovery_error = false;
        std::thread::spawn(move || {
            let publish = |update| {
                let sent = send.send(update).is_ok();
                if let Some(wake) = &waker {
                    wake();
                }
                sent
            };
            let result = catalog::discover(|entries| publish(Scan::Batch(entries)));
            publish(Scan::Done(result.is_ok()));
        });
    }

    fn poll(&mut self) -> bool {
        // Keep indices stable when the user is editing an app during refresh.
        if self.detail.is_some() {
            return false;
        }
        let mut changed = false;
        while let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok(update) => self.apply(update),
                Err(mpsc::TryRecvError::Disconnected) => self.apply(Scan::Done(false)),
                Err(mpsc::TryRecvError::Empty) => break,
            }
            changed = true;
        }
        changed
    }

    fn apply(&mut self, update: Scan) {
        match update {
            Scan::Done(success) => {
                self.loading = None;
                self.discovery_error = !success || self.first_batch;
            }
            Scan::Batch(entries) => {
                if self.first_batch {
                    self.apps.truncate(2);
                    self.first_batch = false;
                }
                self.apps.extend(entries.into_iter().map(|entry| {
                    App {
                        id: entry.key,
                        name: entry.name,
                        likely_game: entry.likely_game,
                        icon: entry
                            .icon
                            .map(|(w, h, bytes)| Pixels::from_rgba(w, h, bytes)),
                    }
                }));
            }
        }
    }

    fn flags(&self, index: usize) -> u8 {
        self.rules.get(&self.apps[index].id)
    }

    fn detached(&self, index: usize) -> bool {
        self.rules.detached(&self.apps[index].id)
    }

    fn edit(&mut self, indices: &[usize], action: Edit) {
        self.cancel_picker();
        if self.read_only {
            return;
        }
        let ids = indices.iter().map(|&i| self.apps[i].id.as_str());
        let result = if self.prefs.autosave {
            self.rules.edit(ids, action)
        } else {
            self.rules.edit_session(ids, action)
        };
        self.save_error = result.is_err();
        self.feedback = None;
        let Ok(count) = result else {
            return;
        };
        if self.bulk.is_some() {
            self.feedback = Some(format!(
                "{} {} updated",
                count,
                if count == 1 { "app" } else { "apps" }
            ));
        }
        self.session_changed |= count > 0 && !self.prefs.autosave;
        self.update_runtime();
        self.sync_outputs();
    }

    fn update_runtime(&mut self) {
        if self.prefs.paused || !self.rules.needs_runtime() {
            self.runtime = None;
        } else if self.runtime.is_none() {
            self.runtime = Plugin::open().map(Rc::new);
        }
    }

    fn sync_outputs(&mut self) {
        self.allow_originals = false;
        if self.live.as_ref().is_some_and(|link| {
            self.rules.effective(&link.id) != link.rules
                || self.profiles.get(&link.id) != link.modes
        }) {
            self.live = None;
        }
        self.session.sync(
            self.runtime.as_deref(),
            if self.runtime.is_some() {
                self.rules.effective(&self.apps[0].id)
            } else {
                DEFAULT_RULES
            },
            self.profiles.get(&self.apps[0].id),
        );
    }

    fn open_editor(&mut self, field: usize) {
        let Some(i) = self.detail else {
            return;
        };
        if self.read_only {
            return;
        }
        self.cancel_picker();
        self.allow_originals = false;
        self.editor = Some(modes::Editor::new(
            field,
            &self.profiles.get(&self.apps[i].id)[field],
        ));
    }

    fn save_mode(&mut self) {
        let (Some(i), Some(editor)) = (self.detail, self.editor.as_ref()) else {
            return;
        };
        if self.read_only || editor.choice().is_none() {
            return;
        }
        if !editor.all
            && editor.choice().as_ref() == Some(&self.profiles.get(&self.apps[i].id)[editor.field])
        {
            self.editor = None;
            return;
        }
        self.save_error = self
            .profiles
            .save(&self.apps[i].id, editor, self.prefs.autosave)
            .is_err();
        if !self.save_error {
            self.session_changed |= !self.prefs.autosave;
            self.editor = None;
            self.sync_outputs();
        }
    }

    fn change(&mut self, index: usize, flags: u8) {
        self.edit(&[index], Edit::Flags(flags));
    }

    fn toggle_link(&mut self, index: usize) {
        let action = if self.detached(index) {
            Edit::Restore
        } else {
            Edit::Detach
        };
        self.edit(&[index], action);
    }

    fn batch_edit(&mut self, edit: Edit) {
        let Some(scope) = self.bulk else {
            return;
        };
        if self.loading.is_some() || self.discovery_error {
            return;
        }
        let indices = self
            .apps
            .iter()
            .enumerate()
            .filter(|(i, app)| match edit {
                Edit::Enable => self.include_games || !app.likely_game,
                Edit::Disable => true,
                Edit::Detach | Edit::Restore => scope.includes(self.flags(*i)),
                Edit::Flags(_) => false,
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        self.edit(&indices, edit);
    }

    fn toggle(&mut self, index: usize) {
        self.change(index, self.flags(index) ^ ENABLED);
    }

    fn category(&mut self, index: usize, field: usize) {
        self.change(index, self.flags(index) ^ (1 << field));
    }

    fn reset_fields(&mut self, index: usize) {
        self.change(index, self.flags(index) | HIDE_ALL);
    }

    fn matches(&self) -> Vec<usize> {
        let term = self.search.text.trim().to_lowercase();
        self.apps
            .iter()
            .enumerate()
            .filter(|(i, app)| {
                (!self.exceptions
                    || self.flags(*i) != DEFAULT_RULES
                    || self.detached(*i)
                    || self.profiles.changed(&app.id))
                    && (term.is_empty() || app.name.to_lowercase().contains(&term))
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn preview(&self, index: usize, field: usize) -> String {
        if self.detached(index) || self.flags(index) & ENABLED == 0 {
            return "—".into();
        }
        let Some(dll) = &self.runtime else {
            return "Unavailable".into();
        };
        if index == 0 {
            return self.session.field(field);
        }
        share::replacement(
            dll,
            self.session.seed,
            self.flags(index),
            field,
            VALUES[field],
            &self.profiles.get(&self.apps[index].id)[field],
        )
        .unwrap_or_else(|| "Unavailable".into())
    }

    fn watching(&self, index: usize) -> bool {
        self.live
            .as_ref()
            .is_some_and(|link| link.id == self.apps[index].id)
    }

    fn can_connect(&self, index: usize) -> bool {
        let rules = self.flags(index);
        index != 0
            && rules & ENABLED != 0
            && !self.detached(index)
            && self.live.is_none()
            && self.pending.is_none()
            && self.runtime.is_some()
            && (rules == veil_bridge::REPLACE_ALL || self.allow_originals)
    }

    fn connect(&mut self, index: usize, source: live::Source) {
        if !self.can_connect(index) {
            return;
        }
        self.source_error = false;
        self.allow_originals = false;
        self.live = Some(live::Connection::start(
            source,
            self.apps[index].id.clone(),
            self.flags(index),
            RandomState::new().hash_one("live"),
            self.profiles.get(&self.apps[index].id),
            self.logo.clone(),
        ));
    }

    fn choose(&mut self, index: usize, file: bool) {
        if !self.can_connect(index) {
            return;
        }
        let Some(source) = self.owner.get().and_then(|h| capture::pick(h, file)) else {
            self.source_error = true;
            return;
        };
        self.source_error = false;
        match source {
            capture::Selection::File(path) => self.connect(index, live::Source::File(path)),
            capture::Selection::Window(picker) => self.pending = Some(picker),
        }
    }

    fn cancel_picker(&mut self) {
        if let Some(picker) = self.pending.take() {
            let _ = picker.Cancel();
        }
    }

    fn poll_live(&mut self, tx: &mut rune::Tx) -> bool {
        if let Some(op) = self.pending.as_ref() {
            if op.Status().ok() == Some(windows_future::AsyncStatus::Started) {
                tx.wake_after(std::time::Duration::from_millis(80));
                return false;
            }
            let item = op.GetResults().ok();
            self.pending = None;
            if let (Some(i), Some(window)) = (self.detail, item) {
                self.connect(i, live::Source::Window(window));
            } else {
                self.source_error = true;
                self.allow_originals = false;
            }
            return true;
        }
        let Some(link) = &self.live else {
            return false;
        };
        if link.finished() {
            self.source_error = link.failed();
            self.live = None;
            return true;
        }
        tx.wake_after(std::time::Duration::from_millis(150));
        false
    }

    fn share(&mut self) {
        self.session.open_share(self.logo.clone());
    }

    fn local(&mut self) {
        if let Some(plugin) = &self.runtime {
            self.session.open_local(plugin.clone(), self.logo.clone());
        }
    }

    fn finish_editor(&mut self) {
        if self.editor.as_ref().is_some_and(|e| e.choice().is_some()) {
            self.save_mode();
        } else {
            self.editor = None;
        }
    }

    fn close_request(&mut self, _: &mut rune::Tx) -> rune::CloseResponse {
        self.finish_editor();
        if self.editor.is_some() {
            return rune::CloseResponse::Defer;
        }
        self.cancel_picker();
        self.allow_originals = false;
        if self.keep_after_close()
            && let Some(main) = self.owner.get()
        {
            main.hide();
            return rune::CloseResponse::Defer;
        }
        rune::CloseResponse::Close
    }

    fn back(&mut self) {
        if self.editor.is_some() {
            self.finish_editor();
            return;
        }
        self.settings_open = false;
        self.cancel_picker();
        self.allow_originals = false;
        self.source_error = false;
        self.detail = None;
        self.bulk = None;
        self.include_games = false;
        self.feedback = None;
        self.poll();
    }
}

fn runtime_self_test() -> bool {
    let mut state = State::new(true);
    state.toggle(0);
    let Some(loaded) = state.runtime.as_ref().map(Rc::downgrade) else {
        return false;
    };
    if !state.keep_after_close() {
        return false;
    }
    state.toggle_keep_running();
    if state.keep_after_close() {
        return false;
    }
    state.toggle_runtime();
    if loaded.upgrade().is_some() || state.runtime.is_some() || state.session.field(0) != "—" {
        return false;
    }
    state.toggle_runtime();
    state.runtime.is_some()
        && state.flags(0) == veil_bridge::REPLACE_ALL
        && state.live.is_none()
        && state.pending.is_none()
}

fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--self-test")
    {
        std::process::exit(
            if runtime_self_test() && share::self_test() && live::self_test() {
                0
            } else {
                1
            },
        );
    }
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--ocr-self-test")
    {
        let ok = std::env::args_os()
            .nth(2)
            .and_then(|path| std::fs::read(path).ok())
            .is_some_and(|bytes| {
                capture::check_image(
                    &bytes,
                    std::env::args_os().nth(3).as_deref() == Some(std::ffi::OsStr::new("email")),
                )
                .unwrap_or(false)
            });
        std::process::exit(if ok { 0 } else { 1 });
    }
    // Headless renders and tests must never forward anything to a live window.
    let first = std::env::args_os().nth(1);
    let startup = first.as_deref() == Some(std::ffi::OsStr::new(settings::STARTUP))
        && std::env::args_os().len() == 2;
    if (first.is_none() || startup) && !rune::single_instance(settings::INSTANCE) {
        return;
    }
    rune::set_app_icon_resource(1);
    let mut spec = AppSpec::new("OopsieVeil", (720.0, 546.0), State::init, ui::view);
    spec.min_size = Some((360.0, 390.0));
    spec.setup = Some(|s, wake| {
        s.waker = Some(wake);
        s.refresh();
    });
    spec.poll = Some(|s, _, tx| {
        if std::mem::take(&mut s.minimize_once) {
            tx.minimize();
        }
        s.session.poll(tx) | s.poll_live(tx) | s.poll()
    });
    spec.on_key = Some(|s, ev, _| {
        if ev.key != Key::Escape {
            return false;
        }
        if s.detail.is_some() || s.bulk.is_some() || s.settings_open {
            s.back();
        } else if !s.search.text.is_empty() {
            s.search = TextEdit::new("");
        } else {
            return false;
        }
        true
    });
    let owner = Rc::new(std::cell::OnceCell::new());
    let bound = owner.clone();
    let app = rune::App::new(spec).app_id(settings::INSTANCE);
    let main = app.handle();
    let app = if startup {
        app.args(Vec::<String>::new()).open_inactive()
    } else {
        app
    };
    app.on_close_request(State::close_request)
        .on_open_args(move |_, _, _| main.open())
        .on_reopen(|s, _, _| {
            if let Some(window) = s.owner.get() {
                window.show();
                window.focus();
                return true;
            }
            false
        })
        .init(move || {
            let mut state = State::init();
            state.minimize_once = startup && state.prefs.minimized;
            state.owner = bound;
            state
        })
        .on_ready(move |window| {
            let _ = owner.set(window.clone());
        })
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_modes_preserves_opt_in_and_field_switches() {
        let mut s = State::new(true);
        s.detail = Some(1);
        s.category(1, 2);
        let flags = s.flags(1);
        s.open_editor(0);
        s.editor.as_mut().unwrap().kind = modes::Kind::Placeholder;
        s.editor = None;
        assert_eq!(s.detail, Some(1));
        assert!(!s.profiles.changed(&s.apps[1].id));
        s.open_editor(0);
        s.editor.as_mut().unwrap().kind = modes::Kind::Placeholder;
        s.back();
        assert_eq!(s.flags(1), flags);
        assert!(s.profiles.get(&s.apps[1].id)[0].kind == modes::Kind::Placeholder);
        assert!(!s.profiles.changed(&s.apps[0].id));
    }

    #[test]
    fn refresh_does_not_replace_an_app_while_its_settings_are_open() {
        let mut state = State::new(true);
        let batch = |id: &str| {
            Scan::Batch(vec![catalog::Entry {
                key: id.to_owned(),
                name: "Same name".to_owned(),
                likely_game: false,
                icon: None,
            }])
        };
        state.apply(batch("first"));
        state.detail = Some(2);
        let (tx, rx) = mpsc::channel();
        state.first_batch = true;
        state.loading = Some(rx);
        tx.send(batch("second")).unwrap();
        tx.send(Scan::Done(true)).unwrap();
        assert!(!state.poll());
        state.toggle(2);
        state.back();
        assert_eq!(state.apps[2].id, "second");
        assert_eq!(state.flags(2), DEFAULT_RULES);
        assert_eq!(state.rules.get("first"), veil_bridge::REPLACE_ALL);
        assert!(state.loading.is_none());
    }

    #[test]
    fn both_games_and_other_apps_require_opt_in_and_start_with_every_field_selected() {
        let mut s = State::new(true);
        s.apply(Scan::Batch(
            [true, false]
                .into_iter()
                .map(|likely_game| catalog::Entry {
                    key: format!("example-{likely_game}"),
                    name: "Example".into(),
                    likely_game,
                    icon: None,
                })
                .collect(),
        ));
        for index in 0..4 {
            assert_eq!(s.flags(index), HIDE_ALL);
            assert_eq!(s.preview(index, 0), "—");
            s.toggle(index);
            assert!((0..7).all(|n| veil_bridge::hides(s.flags(index), n)));
            s.category(index, 2);
            s.toggle(index);
            assert_eq!(s.flags(index), HIDE_ALL ^ 4);
            s.reset_fields(index);
            assert_eq!(s.flags(index), HIDE_ALL);
        }
    }

    #[test]
    fn bulk_edits_respect_scope_and_do_not_reactivate_removed_links() {
        let mut s = State::new(true);
        s.apps.push(App {
            id: "game".into(),
            name: "Game".into(),
            likely_game: true,
            icon: None,
        });
        s.bulk = Some(Scope::All);
        s.batch_edit(Edit::Enable);
        assert_eq!(s.flags(0), veil_bridge::REPLACE_ALL);
        assert_eq!(s.flags(2), DEFAULT_RULES);
        s.bulk = Some(Scope::Disabled);
        s.batch_edit(Edit::Detach);
        assert!(!s.detached(0) && s.detached(2));
        s.bulk = Some(Scope::Enabled);
        s.batch_edit(Edit::Detach);
        assert!(s.detached(0) && s.detached(2));
        assert!(s.runtime.is_none());
        s.batch_edit(Edit::Restore);
        assert!(!s.detached(0) && s.detached(2));
        s.include_games = true;
        s.batch_edit(Edit::Enable);
        assert_eq!(s.flags(2), veil_bridge::REPLACE_ALL);
        assert!(s.detached(2));
        s.batch_edit(Edit::Disable);
        assert_eq!(s.flags(0), DEFAULT_RULES);
        assert_eq!(s.flags(2), DEFAULT_RULES);
    }

    #[test]
    fn search_and_filter_preserve_each_apps_rules() {
        let mut s = State::new(true);
        s.apps.push(App {
            id: "second".into(),
            name: "Writer".into(),
            likely_game: false,
            icon: None,
        });
        s.toggle(2);
        s.category(2, 0);
        s.toggle(2);
        assert_eq!(s.flags(0), DEFAULT_RULES);
        assert_eq!(s.flags(2), HIDE_ALL ^ 1);
        s.search = TextEdit::new("wRI");
        assert_eq!(s.matches(), [2]);
        s.toggle(2);
        assert_eq!(s.flags(2), veil_bridge::REPLACE_ALL ^ 1);
        s.search = TextEdit::new("");
        s.exceptions = true;
        assert_eq!(s.matches(), [2]);
        s.change(2, DEFAULT_RULES);
        assert!(s.matches().is_empty());
    }
}
