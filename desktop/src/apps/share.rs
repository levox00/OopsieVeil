//! Only the local window owns editable source fields. The audience receives
//! complete output frames, never a reference to the editor or its drafts.
use super::{Packet, Plugin, Request, VALUES, ui::*};
use rune::{
    AppSpec, Cx, El, Pixels, ScrollSpec, TextEdit, Tx, WindowHandle, WindowSpec, col, el,
    raw_window_handle::RawWindowHandle, row, text_input,
};
use std::{
    cell::{OnceCell, RefCell},
    rc::Rc,
    time::Duration,
};
use veil_bridge::{ENABLED, NAMES, REPLACE_ALL, hides};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{GetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE},
};

use super::modes::{Kind, Mode, Modes};
type Fields = [String; 7];

pub(super) fn replacement(
    dll: &Plugin,
    seed: u64,
    rules: u8,
    i: usize,
    source: &str,
    mode: &Mode,
) -> Option<String> {
    let req = Request {
        category: i as u32,
        mode: match mode.kind {
            Kind::Placeholder => 0,
            Kind::Random => 1,
            Kind::Custom => 2,
        },
        seed: seed.rotate_left(i as u32 * 7),
        value: Packet::new(source)?,
        custom: Packet::new(&mode.alias)?,
    };
    let packet = (dll.render)(req, rules);
    let output = packet.read()?;
    if output.is_empty()
        || (hides(rules, req.category)
            && (output.contains(source)
                || (mode.kind == Kind::Random && output.contains("REDACTED"))))
    {
        return None;
    }
    Some(output.to_owned())
}

fn render(
    dll: &Plugin,
    seed: u64,
    rules: u8,
    inputs: [&str; 7],
    modes: &Modes,
) -> Result<Fields, usize> {
    let mut output = Fields::default();
    for (i, source) in inputs.iter().enumerate() {
        if !hides(rules, i as u32) {
            // Validate even a deliberately visible field against its declared type.
            replacement(dll, seed, REPLACE_ALL, i, source, &modes[i]).ok_or(i)?;
        }
        output[i] = replacement(dll, seed, rules, i, source, &modes[i]).ok_or(i)?;
    }
    // A visible field must not repeat a value protected in another field.
    for (i, source) in inputs.iter().enumerate() {
        if hides(rules, i as u32) && output.iter().any(|s| s.contains(source)) {
            return Err(i);
        }
    }
    Ok(output)
}

struct Frame {
    fields: Fields,
    modes: Modes,
    rules: u8,
    samples: bool,
    revision: u64,
}

impl Frame {
    fn samples(dll: Option<&Plugin>, seed: u64, rules: u8, modes: Modes, revision: u64) -> Self {
        let fields = if rules & ENABLED == 0 {
            std::array::from_fn(|_| "—".into())
        } else {
            dll.and_then(|d| render(d, seed, rules, VALUES, &modes).ok())
                .unwrap_or_else(|| std::array::from_fn(|_| "Unavailable".into()))
        };
        Self {
            fields,
            modes,
            rules,
            samples: true,
            revision,
        }
    }
}
type Feed = Rc<RefCell<Frame>>;

pub(super) struct Session {
    pub seed: u64,
    feed: Feed,
    share: Option<WindowHandle>,
    local: Option<WindowHandle>,
    seen: u64,
    error: bool,
}

impl Session {
    pub fn new(dll: Option<&Plugin>, seed: u64, rules: u8, modes: Modes) -> Self {
        Self {
            seed,
            feed: Rc::new(RefCell::new(Frame::samples(dll, seed, rules, modes, 0))),
            share: None,
            local: None,
            seen: 0,
            error: false,
        }
    }
    pub fn field(&self, n: usize) -> String {
        self.feed.borrow().fields[n].clone()
    }
    pub fn samples(&self) -> bool {
        self.feed.borrow().samples
    }
    pub fn failed(&self) -> bool {
        self.error
    }
    pub fn sync(&mut self, dll: Option<&Plugin>, rules: u8, modes: Modes) {
        let mut frame = self.feed.borrow_mut();
        if modes != frame.modes
            || rules != frame.rules
            || (dll.is_some() && frame.fields.iter().all(|v| v == "Unavailable"))
        {
            if rules & ENABLED == 0
                && let Some(local) = self.local.take()
            {
                local.close();
            }
            // Relaxing a rule must never publish an existing draft.
            *frame = Frame::samples(dll, self.seed, rules, modes, frame.revision + 1);
        }
    }
    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        let mut changed = false;
        for slot in [&mut self.share, &mut self.local] {
            if let Some(window) = slot {
                if window.is_closed() {
                    self.error |= window.failure().is_some();
                    *slot = None;
                    changed = true;
                } else {
                    schedule(tx);
                }
            }
        }
        let rev = self.feed.borrow().revision;
        changed |= self.seen != rev;
        self.seen = rev;
        changed
    }
    pub fn open_share(&mut self, icon: Pixels) {
        if self.feed.borrow().rules & ENABLED == 0 || show_existing(&self.share) {
            return;
        }
        self.error = false;
        let mut spec = AppSpec::new("OopsieVeil Share", (570., 460.), unused, audience);
        spec.min_size = Some((390., 330.));
        spec.poll = Some(|s, _, tx| s.refresh(tx));
        self.share = Some(rune::open_window(
            WindowSpec::new("share", spec).state(Display::new(self.feed.clone(), icon)),
        ));
    }
    pub fn open_local(&mut self, dll: Rc<Plugin>, icon: Pixels) {
        if self.feed.borrow().rules & ENABLED == 0 || show_existing(&self.local) {
            return;
        }
        self.error = false;
        let mut spec = AppSpec::new("OopsieVeil Local", (600., 528.), unused, local);
        spec.min_size = Some((430., 360.));
        spec.poll = Some(|s, _, tx| s.poll(tx));
        let handle = Rc::new(OnceCell::new());
        let state = Local {
            display: Display::new(self.feed.clone(), icon),
            handle: handle.clone(),
            dll,
            seed: self.seed,
            verified: false,
            edits: VALUES.map(TextEdit::new),
            error: None,
            confirm: None,
        };
        let window = rune::open_window(
            WindowSpec::new("local", spec)
                .exclude_from_capture(true)
                .state(state),
        );
        let _ = handle.set(window.clone());
        self.local = Some(window);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for window in [&self.share, &self.local].into_iter().flatten() {
            if !window.is_closed() {
                window.close();
            }
        }
    }
}

fn unused<T>() -> T {
    unreachable!("window state is provided at creation")
}
fn show_existing(window: &Option<WindowHandle>) -> bool {
    if let Some(w) = window
        && !w.is_closed()
    {
        w.show();
        w.focus();
        return true;
    }
    false
}
fn schedule(tx: &mut Tx) {
    tx.wake_after(Duration::from_millis(150));
}

struct Display {
    feed: Feed,
    icon: Pixels,
    seen: u64,
}
impl Display {
    fn new(feed: Feed, icon: Pixels) -> Self {
        Self {
            feed,
            icon,
            seen: 0,
        }
    }
    fn refresh(&mut self, tx: &mut Tx) -> bool {
        schedule(tx);
        let rev = self.feed.borrow().revision;
        std::mem::replace(&mut self.seen, rev) != rev
    }
}

struct Local {
    display: Display,
    handle: Rc<OnceCell<WindowHandle>>,
    dll: Rc<Plugin>,
    seed: u64,
    verified: bool,
    edits: [TextEdit; 7],
    error: Option<usize>,
    confirm: Option<u64>,
}

fn protected(handle: Option<&WindowHandle>) -> bool {
    if rune::is_headless() {
        return false;
    }
    handle
        .and_then(|h| {
            h.with_raw_handle(|raw| {
                let RawWindowHandle::Win32(win) = raw.as_raw() else {
                    return false;
                };
                // SAFETY: Rune lends this live HWND for the duration of the callback.
                unsafe { capture_excluded(HWND(win.hwnd.get() as *mut _)) }
            })
            .ok()
        })
        .unwrap_or(false)
}

/// The caller must own a live window on this thread.
unsafe fn capture_excluded(window: HWND) -> bool {
    let mut value = 0;
    // SAFETY: window is borrowed for this call and value is writable.
    let result = unsafe { GetWindowDisplayAffinity(window, &mut value) };
    result.is_ok() && value == WDA_EXCLUDEFROMCAPTURE.0
}

impl Local {
    fn poll(&mut self, tx: &mut Tx) -> bool {
        let verified = protected(self.handle.get());
        let changed = self.display.refresh(tx);
        if changed || !verified {
            self.confirm = None;
        }
        let transition = std::mem::replace(&mut self.verified, verified) != verified;
        transition || changed
    }
    fn apply(&mut self) {
        if !self.verified || !protected(self.handle.get()) {
            return;
        }
        let mut frame = self.display.feed.borrow_mut();
        if frame.rules & ENABLED == 0 {
            return;
        }
        if frame.rules != REPLACE_ALL && self.confirm != Some(frame.revision) {
            self.confirm = Some(frame.revision);
            return;
        }
        self.confirm = None;
        let inputs = std::array::from_fn(|i| self.edits[i].text.as_str());
        match render(&self.dll, self.seed, frame.rules, inputs, &frame.modes) {
            Err(i) => self.error = Some(i),
            Ok(fields) => {
                self.error = None;
                frame.fields = fields;
                frame.samples = false;
                frame.revision += 1;
            }
        }
    }
    fn reset(&mut self) {
        self.confirm = None;
        self.error = None;
        self.edits = VALUES.map(TextEdit::new);
        let mut frame = self.display.feed.borrow_mut();
        *frame = Frame::samples(
            Some(&self.dll),
            self.seed,
            frame.rules,
            frame.modes.clone(),
            frame.revision + 1,
        );
    }
}

fn shell(display: &Display, title: &str, note: &str, tone: u32) -> El {
    col()
        .w_full()
        .h_full()
        .padding(18.)
        .gap(12.)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(10.)
                .child(el().key("app-icon").size(34., 34.).pixels(&display.icon))
                .child(label(title, 20., 680., INK).grow(1.)),
        )
        .child(
            label(note, 12., 500., tone)
                .w_full()
                .help_when_truncated(note.to_string()),
        )
}
fn rows() -> El {
    col()
        .key("values")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .gap(6.)
}
fn line(i: usize, visible: bool) -> El {
    row()
        .w_full()
        .h(44.)
        .items_center()
        .gap(9.)
        .px(12.)
        .radius(9.)
        .fill(c(PANEL))
        .border(1., c(EDGE))
        .child(field_icon(i))
        .child(label(NAMES[i], 13., 550., if visible { WARN } else { SUB }).w(75.))
}
fn output(display: &Display, fallback: bool) -> El {
    let frame = display.feed.borrow();
    let mut list = rows();
    for (i, s) in frame.fields.iter().enumerate() {
        let visible = frame.rules & ENABLED != 0 && !hides(frame.rules, i as u32);
        list = list.child(
            line(i, visible).child(
                label(s, 13., 500., if visible { WARN } else { INK })
                    .key(format!("output-{i}"))
                    .grow(1.)
                    .help_when_truncated(s.clone()),
            ),
        );
    }
    let (msg, color) = if frame.rules & ENABLED == 0 {
        ("Lab is off. Turn it on in OopsieVeil to resume.", SUB)
    } else if frame.fields.iter().all(|v| v == "Unavailable") {
        ("Output unavailable. Check the runtime DLL.", WARN)
    } else if fallback {
        (
            "Capture exclusion unavailable. Showing share output only.",
            WARN,
        )
    } else if frame.rules != REPLACE_ALL {
        ("Original values are visible in orange.", WARN)
    } else if frame.samples {
        ("Lab samples  ·  All seven fields replaced", MINT)
    } else {
        ("All seven fields replaced", MINT)
    };
    let view = shell(
        display,
        if fallback { "Local view" } else { "Share view" },
        msg,
        color,
    )
    .child(list);
    backdrop(view, 69., false, 0.72)
}
fn audience(display: &Display, _: &mut Cx<Display>) -> El {
    output(display, false)
}

fn local(s: &Local, _: &mut Cx<Local>) -> El {
    if s.display.feed.borrow().rules & ENABLED == 0 || !s.verified || !protected(s.handle.get()) {
        return output(&s.display, true);
    }
    let frame = s.display.feed.borrow();
    let mut list = rows();
    for (i, edit) in s.edits.iter().enumerate() {
        let visible = !hides(frame.rules, i as u32);
        let field = if i == 1 {
            label("synthetic-only  ·  Fixed sample", 13., 500., SUB).grow(1.)
        } else {
            text_input(edit, font(13., 450.))
                .key(format!("source-{i}"))
                .grow(1.)
                .label(NAMES[i])
                .color(c(INK))
                .on_edit(move |s: &mut Local| &mut s.edits[i])
                .on_input_change(|s: &mut Local, _| {
                    s.confirm = None;
                    s.error = None;
                })
        };
        list = list.child(line(i, visible).child(field).child(label(
            if visible { "Original" } else { "Replace" },
            11.,
            550.,
            if visible { WARN } else { BLUE },
        )));
    }
    let (note, tone) = if let Some(i) = s.error {
        (format!("Check {}. Share output unchanged.", NAMES[i]), WARN)
    } else if frame.rules != REPLACE_ALL {
        (
            "Orange fields will show their originals in Share view.".into(),
            WARN,
        )
    } else {
        (
            "Windows capture exclusion on. Share only OopsieVeil Share.".into(),
            MINT,
        )
    };
    let title = if s.confirm == Some(frame.revision) {
        "Confirm originals"
    } else {
        "Apply to share"
    };
    let view = shell(&s.display, "Local view", &note, tone)
        .child(list)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.)
                .child(
                    action(
                        row().h(34.).center().px(10.).radius(8.).fill(c(PANEL)),
                        "samples",
                        "Reset samples",
                    )
                    .child(label("Reset samples", 12., 550., SUB))
                    .on_press(Local::reset),
                )
                .child(el().grow(1.))
                .child(
                    action(
                        row().h(34.).center().px(12.).radius(8.).fill(c(0x243b62)),
                        "apply",
                        title,
                    )
                    .child(label(
                        title,
                        12.,
                        600.,
                        if s.confirm.is_some() { WARN } else { BLUE },
                    ))
                    .on_press(Local::apply),
                ),
        );
    backdrop(view, 69., false, 0.72)
}

/// Exercise the release entry point with only synthetic, in-memory sources.
pub(super) fn self_test() -> bool {
    let Some(dll) = Plugin::open() else {
        return false;
    };
    let mut inputs = VALUES;
    inputs[0] = "presenter@example.invalid";
    inputs[2] = "198.51.100.1"; // deliberately collide with the first generated value
    let mut modes = Modes::default();
    for kind in [Kind::Placeholder, Kind::Custom] {
        modes.fill(Mode {
            kind,
            alias: if kind == Kind::Custom {
                "Alias-01".into()
            } else {
                String::new()
            },
        });
        let Ok(out) = render(&dll, 0, REPLACE_ALL, inputs, &modes) else {
            return false;
        };
        let expected = if kind == Kind::Placeholder {
            "REDACTED"
        } else {
            "Alias-01"
        };
        if !out.iter().all(|v| v.contains(expected)) {
            return false;
        }
    }
    let modes = Modes::default();
    for flags in 0..=u8::MAX {
        let Ok(fields) = render(&dll, 0, flags, inputs, &modes) else {
            return false;
        };
        for (i, original) in inputs.iter().enumerate() {
            if hides(flags, i as u32) {
                if fields.iter().any(|v| v.contains(original)) {
                    return false;
                }
            } else if fields[i] != *original {
                return false;
            }
        }
    }
    inputs[0] = "invalid";
    render(&dll, 0, REPLACE_ALL, inputs, &modes) == Err(0)
        && render(&dll, 0, 0, inputs, &modes) == Err(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires Windows capture exclusion support and a composited desktop"]
    fn hidden_window_affinity() {
        use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
        // SAFETY: a private top-level system control with no WS_VISIBLE, created
        // and destroyed on this thread. No show, activation or capture.
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!(""),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                32,
                32,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let initial = capture_excluded(hwnd);
            let request = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
            let enabled = capture_excluded(hwnd);
            let clear = SetWindowDisplayAffinity(hwnd, WDA_NONE);
            let after = capture_excluded(hwnd);
            DestroyWindow(hwnd).unwrap();
            request.unwrap();
            clear.unwrap();
            assert!(!initial && enabled && !after);
        }
    }

    #[test]
    fn missing_handle_blocks_editor() {
        assert!(!protected(None));
    }
    #[test]
    fn disabling_lab_clears_the_shared_frame() {
        let mut session = Session::new(None, 42, REPLACE_ALL, Modes::default());
        session.feed.borrow_mut().fields[0] = "previous".into();
        session.sync(None, veil_bridge::DEFAULT_RULES, Modes::default());
        assert!(session.samples());
        assert!((0..7).all(|n| session.field(n) == "—"));
    }

    #[test]
    fn changing_rules_discards_published_frame() {
        let mut session = Session::new(None, 42, REPLACE_ALL, Modes::default());
        session.feed.borrow_mut().fields[0] = "previous".into();
        session.sync(None, REPLACE_ALL ^ 1, Modes::default());
        assert!(session.samples());
        assert_eq!(session.field(0), "Unavailable");
    }
}
