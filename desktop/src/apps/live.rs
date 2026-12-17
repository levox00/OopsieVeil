//! One explicit, temporary source per picker. Nothing is reconnected at startup.
use super::{
    Plugin, capture,
    fields::{self, Value},
    ui::*,
};
use rune::{AppSpec, Cx, El, Pixels, ScrollSpec, WindowHandle, WindowSpec, col, el, row};
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use veil_bridge::NAMES;

pub enum Source {
    Window(windows::Graphics::Capture::GraphicsCaptureItem),
    File(PathBuf),
}

#[derive(Default, Clone, PartialEq)]
struct Output {
    values: Vec<Value>,
    note: &'static str,
}

#[derive(Clone, Default)]
struct Channel {
    stopped: Arc<AtomicBool>,
    output: Arc<Mutex<Output>>,
}

impl Channel {
    fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        *self.output.lock().unwrap() = Output {
            note: "Disconnected",
            ..Default::default()
        };
    }
    fn publish(&self, output: Output) {
        let mut current = self.output.lock().unwrap();
        if !self.stopped.load(Ordering::Acquire) {
            *current = output;
        }
    }
}

use super::modes::Modes;
pub struct Feed {
    modes: Modes,
    channel: Channel,
    plugin: Plugin,
    seed: u64,
    rules: u8,
}

impl Feed {
    pub fn stopped(&self) -> bool {
        self.channel.stopped.load(Ordering::Acquire)
    }
    pub fn message(&self, note: &'static str) {
        self.channel.publish(Output {
            note,
            ..Default::default()
        });
    }
    pub fn update(&self, text: &str) {
        let values = fields::project(text, &self.plugin, self.rules, self.seed, &self.modes);
        let note = if values.is_empty() {
            "No supported fields found. Try a larger font or a text file."
        } else if values.iter().any(|v| v.original) {
            "Orange fields show original values."
        } else {
            "Recognized fields only"
        };
        self.channel.publish(Output { values, note });
    }
}

const MAX_BYTES: u64 = 256 * 1024;
fn read_text(path: &Path) -> Option<String> {
    use std::os::windows::fs::MetadataExt;
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let spelling = path.as_os_str().to_string_lossy();
    if !matches!(ext.as_str(), "txt" | "md" | "log" | "csv")
        || spelling.starts_with(r"\\")
        || spelling.starts_with("//")
        || spelling.chars().skip(2).any(|c| c == ':')
    {
        return None;
    }
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.file_attributes() & 0x400 != 0 || meta.len() > MAX_BYTES {
        return None;
    }
    let mut text = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() <= MAX_BYTES as usize && !text.contains('\0')).then_some(text)
}

fn watch(source: Source, channel: Channel, rules: u8, seed: u64, modes: Modes) {
    let Some(plugin) = Plugin::open() else {
        channel.publish(Output {
            note: "DLL unavailable. Stop and reconnect.",
            ..Default::default()
        });
        return;
    };
    let feed = Feed {
        modes,
        channel,
        plugin,
        rules,
        seed,
    };
    match source {
        Source::Window(item) => {
            if capture::watch(item, &feed).is_err() {
                feed.message("Capture or OCR unavailable. Try Watch file.");
            } else {
                feed.message("Source closed.");
            }
        }
        Source::File(path) => {
            let mut last = None;
            while !feed.stopped() {
                if let Some(text) = read_text(&path) {
                    let digest = blake3::hash(text.as_bytes());
                    if last != Some(digest) {
                        feed.update(&text);
                        last = Some(digest);
                    }
                } else {
                    feed.message("File unavailable. Choose a local UTF-8 text file up to 256 KB.");
                    break;
                }
                std::thread::sleep(Duration::from_millis(450));
            }
        }
    }
}

pub struct Connection {
    pub id: String,
    pub rules: u8,
    pub modes: Modes,
    channel: Channel,
    window: WindowHandle,
}

impl Connection {
    pub fn start(
        source: Source,
        id: String,
        rules: u8,
        seed: u64,
        modes: Modes,
        logo: Pixels,
    ) -> Self {
        let channel = Channel::default();
        let kind = match &source {
            Source::Window(_) => "Window · OCR",
            Source::File(_) => "Text file",
        };
        channel.publish(Output {
            note: "Waiting for source…",
            ..Default::default()
        });
        let worker = channel.clone();
        let mut spec = AppSpec::new(
            "OopsieVeil Share · Live",
            (590., 506.),
            || unreachable!(),
            view,
        );
        spec.min_size = Some((395., 310.));
        spec.poll = Some(|s, _, tx| {
            tx.wake_after(Duration::from_millis(120));
            let next = s.channel.output.lock().unwrap();
            if s.shown == *next {
                return false;
            }
            s.shown = next.clone();
            true
        });
        let display = Display {
            channel: channel.clone(),
            shown: Output::default(),
            logo,
            kind,
        };
        let window = rune::open_window(
            WindowSpec::new("live", spec)
                .state(display)
                .on_close(|s, _| s.channel.stop()),
        );
        let snapshot = modes.clone();
        std::thread::spawn(move || watch(source, worker, rules, seed, snapshot));
        Self {
            id,
            rules,
            modes,
            channel,
            window,
        }
    }
    pub fn finished(&self) -> bool {
        self.channel.stopped.load(Ordering::Acquire) || self.window.is_closed()
    }
    pub fn failed(&self) -> bool {
        self.window.failure().is_some()
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.channel.stop();
        if !self.window.is_closed() {
            self.window.close();
        }
    }
}

struct Display {
    channel: Channel,
    shown: Output,
    logo: Pixels,
    kind: &'static str,
}

fn view(s: &Display, _: &mut Cx<Display>) -> El {
    let mut rows = col()
        .key("live-values")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .gap(6.)
        .scroll(ScrollSpec::default());
    for (n, item) in s.shown.values.iter().enumerate() {
        let tone = if item.original { WARN } else { INK };
        rows = rows.child(
            row()
                .w_full()
                .h(46.)
                .px(10.)
                .items_center()
                .gap(10.)
                .fill(c(PANEL))
                .border(1., c(EDGE))
                .radius(9.)
                .child(field_icon(item.category))
                .child(label(NAMES[item.category], 13., 550., SUB).w(74.))
                .child(
                    label(&item.text, 14., 520., tone)
                        .key(format!("live-{n}"))
                        .min_w(0.)
                        .grow(1.)
                        .help_when_truncated(item.text.clone()),
                ),
        );
    }
    let warn = s.shown.values.is_empty() || s.shown.values.iter().any(|v| v.original);
    let body = col()
        .w_full()
        .h_full()
        .padding(18.)
        .gap(12.)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.)
                .child(el().key("app-icon").size(34., 34.).pixels(&s.logo))
                .child(label("Share view", 20., 680., INK).grow(1.))
                .child(
                    action(
                        row()
                            .h(32.)
                            .px(14.)
                            .center()
                            .radius(9.)
                            .fill(c(PANEL))
                            .border(1., c(EDGE)),
                        "stop-source",
                        "Stop source",
                    )
                    .child(label("Stop", 13., 600., INK))
                    .on_press(|s: &mut Display| s.channel.stop()),
                ),
        )
        .child(
            label(s.shown.note, 12., 500., if warn { WARN } else { MINT })
                .w_full()
                .help_when_truncated(s.shown.note),
        )
        .child(rows)
        .child(label(
            format!(
                "{}   ·   {} fields   ·   No window images",
                s.kind,
                s.shown.values.len()
            ),
            12.,
            500.,
            SUB,
        ));
    backdrop(body, 69., false, 0.72)
}

/// Exercise saved changes, removal and stop using the same worker as Watch file.
/// The subprocess owns only a temporary synthetic document.
pub fn self_test() -> bool {
    use veil_bridge::REPLACE_ALL;
    let Ok(dir) = tempfile::tempdir() else {
        return false;
    };
    let path = dir.path().join("live.txt");
    let sample = include_str!("../../../demos/Notepad.txt");
    if std::fs::write(&path, sample).is_err() {
        return false;
    }
    let channel = Channel::default();
    let worker = channel.clone();
    let source = Source::File(path.clone());
    let thread =
        std::thread::spawn(move || watch(source, worker, REPLACE_ALL, 123, Modes::default()));
    let wait = |count: usize| {
        for _ in 0..100 {
            let frame = channel.output.lock().unwrap().clone();
            if frame.values.len() == count {
                return Some(frame);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        None
    };
    let result = (|| -> Option<()> {
        let first = wait(7)?;
        if first
            .values
            .iter()
            .any(|v| v.original || sample.contains(&v.text))
        {
            return None;
        }
        std::fs::write(&path, "updated@example.invalid\n").ok()?;
        let second = wait(1)?;
        if second.values[0].category != 0
            || second.values[0].text == "updated@example.invalid"
            || first.values[0].text == second.values[0].text
        {
            return None;
        }
        std::fs::remove_file(&path).ok()?;
        wait(0)?;
        Some(())
    })();
    channel.stop();
    thread.join().is_ok() && result.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stop_discards_late_frames() {
        let channel = Channel::default();
        channel.stop();
        channel.publish(Output {
            note: "late",
            ..Default::default()
        });
        assert_eq!(channel.output.lock().unwrap().note, "Disconnected");
    }
    #[test]
    fn file_reader_accepts_saved_updates_but_blocks_invalid_input() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("example.txt");
        std::fs::write(&p, "192.0.2.7").unwrap();
        assert_eq!(read_text(&p).as_deref(), Some("192.0.2.7"));
        std::fs::write(&p, "192.0.2.8").unwrap();
        assert_eq!(read_text(&p).as_deref(), Some("192.0.2.8"));
        std::fs::write(&p, [0xff]).unwrap();
        assert!(read_text(&p).is_none());
        std::fs::write(&p, vec![0; MAX_BYTES as usize + 1]).unwrap();
        assert!(read_text(&p).is_none());
    }
}
