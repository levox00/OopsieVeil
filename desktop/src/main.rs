#![windows_subsystem = "windows"]
//! OopsieVeil's only opt-in DLL host. Synthetic single-value fields.
use libloading::os::windows::{LOAD_LIBRARY_SEARCH_SYSTEM32, Library};
use rune::{
    AppSpec, Cx, El, TextEdit, col, row, text, text_input,
    tok::{self, type_},
};
use std::hash::{BuildHasher, RandomState};
use veil_bridge::{ABI, NAMES, Packet, Render, Request, Version};

const VALUES: [&str; 7] = [
    "mira@example.invalid",
    "synthetic-only",
    "192.0.2.7",
    "2001:db8::1",
    "0x0123456789abcdef0123456789abcdef01234567",
    "02:00:00:ab:cd:ef",
    "01234567-89ab-4cde-8012-3456789abcde",
];
const DEFAULTS: [&str; 7] = [
    "studio@example.invalid",
    "Login",
    "203.0.113.8",
    "2001:db8::42",
    "Wallet",
    "02:00:00:00:00:01",
    "Test-ID-01",
];

struct Plugin {
    render: Render,
    _library: Library,
}

impl Plugin {
    fn open() -> Option<Self> {
        let path = std::env::current_exe()
            .ok()?
            .with_file_name("veil_runtime.dll");
        // SAFETY: this test host and the matching DLL must be built and kept
        // together in a trusted directory. No user paths or PATH search.
        // The library stays alive until after the final synchronous call.
        unsafe {
            let lib = Library::load_with_flags(path, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let version = *lib.get::<Version>(b"veil_version\0").ok()?;
            if version() != ABI {
                return None;
            }
            let render = *lib.get::<Render>(b"veil_render_v1\0").ok()?;
            Some(Self {
                render,
                _library: lib,
            })
        }
    }
}

struct State {
    icon: rune::Pixels,
    plugin: Option<Plugin>,
    failed: bool,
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
            icon: rune::Pixels::from_rgba(
                128,
                128,
                include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
            ),
            plugin: None,
            failed: false,
            modes: [0; 7],
            edits: DEFAULTS.map(TextEdit::new),
            seed: random_seed(),
        }
    }
}

impl State {
    fn toggle(&mut self) {
        if self.plugin.take().is_some() {
            self.failed = false;
            return;
        }
        self.plugin = Plugin::open();
        self.failed = self.plugin.is_none();
    }

    fn output(&self, i: usize) -> String {
        let Some(plugin) = &self.plugin else {
            return "—".into();
        };
        let request = Request {
            category: i as u32,
            mode: self.modes[i],
            seed: self.seed.rotate_left(i as u32 * 7),
            value: Packet::new(VALUES[i]).unwrap(),
            custom: Packet::new(self.edits[i].text.as_str()).unwrap_or(Packet::ERROR),
        };
        (plugin.render)(request)
            .read()
            .filter(|s| !s.is_empty())
            .unwrap_or("[Ausgabe gesperrt]")
            .to_owned()
    }
}

fn button(key: String, name: &str, active: bool, action: impl Fn(&mut State) + 'static) -> El {
    let t = tok::theme(true);
    row()
        .key(key)
        .role("button")
        .label(name)
        .focusable(true)
        .size(124.0, 34.0)
        .center()
        .radius(8.0)
        .fill(if active { tok::accent(0, true) } else { t.card })
        .on_press(action)
        .child(text(name.to_owned()).color(t.text))
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let status = if s.failed {
        "Ladefehler · DLL oder Version prüfen"
    } else if s.plugin.is_some() {
        "DLL aktiv · nur Testfelder"
    } else {
        "DLL aus"
    };
    let mut body = col().w_full().h_full().center().gap(14.0).fill(t.bg)
        .child(row().center().gap(10.0)
            .child(rune::el().key("app-icon").size(34.0, 34.0).pixels(&s.icon))
            .child(text("OopsieVeil   /   Testlabor").font(type_::TITLE).color(t.text)))
        .child(row().gap(12.0)
            .child(button("plugin".into(), if s.plugin.is_some() { "DLL entladen" } else { "DLL laden" }, false, State::toggle))
            .child(button("roll".into(), "Neu würfeln", false, |s| s.seed = random_seed()))
            .child(text(status).color(t.text)))
        .child(text("Synthetische Felder   ·   Modus je Kategorie wählen   ·   Eigene Werte nur für diese Sitzung").color(t.text));
    for (i, label) in NAMES.iter().enumerate() {
        let mut line = row()
            .gap(8.0)
            .child(text(*label).size(95.0, 34.0).color(t.text));
        for (m, name) in ["Platzhalter", "Zufall", "Eigener Wert"].iter().enumerate() {
            line = line.child(button(
                format!("mode-{i}-{m}"),
                name,
                s.modes[i] == m as u32,
                move |s| s.modes[i] = m as u32,
            ));
        }
        let editor = if s.modes[i] == 2 {
            text_input(&s.edits[i], type_::BODY)
                .key(format!("alias-{i}"))
                .label(format!("Dummy für {label}"))
                .on_edit(move |s: &mut State| &mut s.edits[i])
                .padding(6.0)
                .fill(t.card)
                .color(t.text)
        } else {
            text(" ").color(t.text)
        };
        body = body.child(
            line.child(editor.size(220.0, 36.0))
                .child(text(s.output(i)).size(345.0, 44.0).color(t.text)),
        );
    }
    body.child(
        text(
            "Wallet und Passwort   ·   Alias mit 1–20 Buchstaben (A–Z), Ziffern oder Bindestrichen",
        )
        .color(t.text),
    )
    .child(
        text("Nur Testdaten verwenden. Ungültige Eingaben werden durch Platzhalter ersetzt.")
            .color(t.text),
    )
}

// Explicit headless opt-in for integration testing beside the built DLL.
fn smoke_test() -> bool {
    let mut s = State::default();
    s.toggle();
    if s.plugin.is_none() {
        return false;
    }
    for (i, original) in VALUES.iter().enumerate() {
        for mode in 0..3 {
            s.modes[i] = mode;
            let out = s.output(i);
            if out == "[Ausgabe gesperrt]" || out.contains(*original) || out != s.output(i) {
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
    rune::run(AppSpec::new(
        "OopsieVeil · Dummy",
        (1160.0, 680.0),
        State::default,
        view,
    ));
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
