#![windows_subsystem = "windows"]
//! OopsieVeil Lab. Synthetic single-value fields.
use rune::{AppSpec, Cx, El, TextEdit, col, row, text, text_input, tok::type_};
use std::hash::{BuildHasher, RandomState};
use veil_bridge::{DEFAULT_RULES, ENABLED, NAMES, Packet, REPLACE_ALL, Request};
use veil_dummy::plugin::{Plugin, VALUES};
use veil_dummy::policy::{LAB_ID, Rules, key};
use veil_dummy::visual::*;

const DEFAULTS: [&str; 7] = [
    "studio@example.invalid",
    "Login",
    "203.0.113.8",
    "2001:db8::42",
    "Wallet",
    "02:00:00:00:00:01",
    "Test-ID-01",
];

struct State {
    rules: u8,
    next_check: f64,
    icon: rune::Pixels,
    plugin: Option<Plugin>,
    failed: bool,
    requested: bool,
    modes: [u32; 7],
    edits: [TextEdit; 7],
    seed: u64,
}

fn random_seed() -> u64 {
    RandomState::new().hash_one("synthetic-demo")
}

impl Default for State {
    fn default() -> Self {
        Self {
            rules: DEFAULT_RULES,
            next_check: 0.,
            icon: rune::Pixels::from_rgba(
                128,
                128,
                include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
            ),
            plugin: None,
            failed: false,
            requested: false,
            modes: [1; 7],
            edits: DEFAULTS.map(TextEdit::new),
            seed: random_seed(),
        }
    }
}

impl State {
    fn toggle(&mut self) {
        self.requested = !self.requested;
        self.failed = false;
        self.next_check = 0.;
        if !self.requested {
            self.plugin = None;
            self.rules = DEFAULT_RULES;
            return;
        }
        if rune::is_headless() {
            self.apply_policy(Ok(Rules::default()));
        } else {
            self.apply_policy(Rules::load());
        }
    }

    fn apply_policy(&mut self, policy: std::io::Result<Rules>) -> bool {
        let next = policy.unwrap_or_default().effective(&key(LAB_ID));
        let changed = self.rules != next;
        self.rules = next;
        if !self.requested || next & ENABLED == 0 {
            self.plugin = None;
        } else if self.plugin.is_none() {
            self.plugin = Plugin::open();
            self.failed = self.plugin.is_none();
            if self.failed {
                self.requested = false;
            }
            return true;
        }
        changed
    }

    fn poll(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        if !self.requested || rune::is_headless() || now < self.next_check {
            return false;
        }
        self.next_check = now + 0.5;
        tx.wake_after(std::time::Duration::from_millis(510));
        self.apply_policy(Rules::load())
    }

    fn output(&self, i: usize) -> String {
        let Some(plugin) = &self.plugin else {
            return "—".into();
        };
        if self.rules & ENABLED == 0 {
            return "—".into();
        }
        let request = Request {
            category: i as u32,
            mode: self.modes[i],
            seed: self.seed.rotate_left(i as u32 * 7),
            value: Packet::new(VALUES[i]).unwrap(),
            custom: Packet::new(self.edits[i].text.as_str()).unwrap_or(Packet::ERROR),
        };
        (plugin.render)(request, self.rules)
            .read()
            .filter(|s| !s.is_empty())
            .filter(|s| self.modes[i] == 0 || !s.contains("REDACTED"))
            .unwrap_or("[Output blocked]")
            .to_owned()
    }
}

fn button(key: String, name: &str, active: bool, action: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key)
        .role("button")
        .label(name)
        .focusable(true)
        .cursor(rune::Cursor::Pointer)
        .size(94., 32.)
        .center()
        .radius(8.)
        .fill(c(if active { 0x263e79 } else { 0x101727 }))
        .border(1., c(if active { 0x4161a6 } else { EDGE }))
        .hover_border(c(ACCENT))
        .press_scale(0.975)
        .on_press(action)
        .child(
            text(name.to_owned())
                .font(rune::TextStyle::new(13., 580.))
                .color(c(if active { INK } else { SUB })),
        )
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let (status, tone) = if s.failed {
        ("Check DLL version or location", WARN)
    } else if s.requested && s.plugin.is_none() {
        ("Waiting for Lab to be enabled and linked", SUB)
    } else if s.plugin.is_some() {
        ("DLL loaded  ·  Lab rules applied", MINT)
    } else {
        ("DLL off", SUB)
    };
    let heading = row()
        .w_full()
        .h(48.)
        .items_center()
        .gap(12.)
        .child(rune::el().key("app-icon").size(42., 42.).pixels(&s.icon))
        .child(
            text("OopsieVeil Lab")
                .font(rune::TextStyle::new(22., 680.))
                .color(c(INK)),
        );
    let toolbar = row()
        .w_full()
        .items_center()
        .gap(10.)
        .child(button(
            "plugin".into(),
            if s.requested && s.plugin.is_none() {
                "Cancel"
            } else if s.plugin.is_some() {
                "Unload DLL"
            } else {
                "Load DLL"
            },
            false,
            State::toggle,
        ))
        .child(button("roll".into(), "Shuffle", false, |s| {
            s.seed = random_seed()
        }))
        .child(text(status).color(c(tone)));
    let mut body = col()
        .w_full()
        .h_full()
        .padding(20.)
        .gap(12.)
        .child(heading)
        .child(toolbar);
    let mut rows = col()
        .w_full()
        .gap(7.)
        .key("lab-fields")
        .grow(1.)
        .min_h(0.)
        .scroll(rune::ScrollSpec::default());
    for (i, label) in NAMES.iter().enumerate() {
        let mut line = row()
            .w_full()
            .h(52.)
            .items_center()
            .px(12.)
            .gap(9.)
            .fill(c(PANEL))
            .border(1., c(EDGE))
            .radius(11.)
            .child(field_icon(i))
            .child(text(*label).w(86.).color(c(INK)));
        for (m, name) in [(1, "Random"), (2, "Custom"), (0, "Placeholder")] {
            line = line.child(button(
                format!("mode-{i}-{m}"),
                name,
                s.modes[i] == m,
                move |s| s.modes[i] = m,
            ));
        }
        if s.modes[i] == 2 {
            line = line.child(
                text_input(&s.edits[i], type_::BODY)
                    .key(format!("alias-{i}"))
                    .label(format!("Alias for {label}"))
                    .on_edit(move |s: &mut State| &mut s.edits[i])
                    .padding(6.)
                    .size(135., 34.)
                    .radius(6.)
                    .fill(c(BACKGROUND))
                    .color(c(INK)),
            );
        }
        let output = s.output(i);
        let tone = if s.rules & ENABLED != 0
            && s.plugin.is_some()
            && !veil_bridge::hides(s.rules, i as u32)
        {
            WARN
        } else {
            INK
        };
        rows = rows.child(
            line.child(
                text(output.clone())
                    .grow(1.)
                    .min_w(0.)
                    .truncate()
                    .help_when_truncated(output)
                    .font(rune::TextStyle::new(13., 480.))
                    .color(c(tone)),
            ),
        );
    }
    body = body
        .child(rows)
        .child(
            text("Sample data only. Orange values are original samples allowed by the Lab rules.")
                .color(c(SUB)),
        )
        .child(
            text("Wallet and password aliases accept 1–20 letters, digits or hyphens.")
                .color(c(SUB)),
        );
    backdrop(body, 88., false, 0.82)
}

// Explicit headless opt-in for integration testing beside the built DLL.
fn smoke_test() -> bool {
    let mut s = State::default();
    if s.modes != [1; 7] {
        return false;
    }
    s.requested = true;
    s.apply_policy(Ok(Rules::default()));
    if s.plugin.is_some() || s.output(0) != "—" {
        return false;
    }
    let mut enabled = Rules::default();
    let id = key(LAB_ID);
    if enabled.set(&id, REPLACE_ALL).is_err() {
        return false;
    }
    s.apply_policy(Ok(enabled));
    if s.plugin.is_none() {
        return false;
    }
    for (i, original) in VALUES.iter().enumerate() {
        for mode in 0..3 {
            s.modes[i] = mode;
            let out = s.output(i);
            if out == "[Output blocked]" || out.contains(*original) || out != s.output(i) {
                return false;
            }
            if mode == 0 && !out.contains("REDACTED") {
                return false;
            }
            if mode == 1 && out.contains("REDACTED") {
                return false;
            }
            if mode == 2 && !out.contains(DEFAULTS[i]) {
                return false;
            }
        }
    }
    // Exercise the same persisted policy as the app picker with isolated test data.
    let Ok(dir) = tempfile::tempdir() else {
        return false;
    };
    let path = dir.path().join("test.json");
    let Ok(mut rules) = Rules::open(path.clone()) else {
        return false;
    };
    for (i, original) in VALUES.iter().enumerate() {
        if rules.set(&key(LAB_ID), REPLACE_ALL ^ (1 << i)).is_err() {
            return false;
        }
        s.apply_policy(Rules::open(path.clone()));
        for (j, value) in VALUES.iter().enumerate() {
            if (i == j && s.output(j) != *original) || (i != j && s.output(j) == *value) {
                return false;
            }
        }
    }
    for edit in [
        veil_dummy::policy::Edit::Detach,
        veil_dummy::policy::Edit::Restore,
    ] {
        if rules.edit([id.as_str()], edit).is_err() {
            return false;
        }
        s.apply_policy(Rules::open(path.clone()));
        if s.plugin.is_some() != (edit == veil_dummy::policy::Edit::Restore) {
            return false;
        }
    }
    s.apply_policy(Err(std::io::Error::other("settings unavailable")));
    if s.rules != DEFAULT_RULES {
        return false;
    }
    s.toggle();
    s.plugin.is_none() && s.output(0) == "—"
}

fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--self-test")
    {
        std::process::exit(if smoke_test() { 0 } else { 1 });
    }
    rune::set_app_icon_resource(1);
    let mut spec = AppSpec::new("OopsieVeil Lab", (960.0, 640.0), State::default, view);
    spec.min_size = Some((790., 395.));
    spec.poll = Some(State::poll);
    rune::run(spec);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_aliases_fit_the_custom_mode() {
        for alias in DEFAULTS {
            assert!(Packet::new(alias).is_some());
            assert!((1..=32).contains(&alias.chars().count()));
        }
    }

    #[test]
    fn disabled_until_opt_in() {
        let s = State::default();
        for i in 0..7 {
            assert_eq!(s.output(i), "—");
        }
    }
}
