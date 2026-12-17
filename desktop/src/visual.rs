//! Shared paint for the picker, Lab and presentation windows.
use rune::{Color, El, ElementShader, Icon, ShaderSpec, col, el, icon, row};
use std::sync::LazyLock;

pub const BACKGROUND: u32 = 0x0b0f1a;
pub const PANEL: u32 = 0x161d2e;
pub const EDGE: u32 = 0x27334c;
pub const INK: u32 = 0xf3f6ff;
pub const SUB: u32 = 0xa2b1cd;
pub const ACCENT: u32 = 0x577eff;
pub const BLUE: u32 = 0xa7c6ff;
pub const MINT: u32 = 0x69ecd6;
pub const WARN: u32 = 0xffc480;

pub fn c(rgb: u32) -> Color {
    let ch = |shift: u32| rune::color::srgb_decode(((rgb >> shift) & 255) as f32 / 255.);
    Color {
        r: ch(16),
        g: ch(8),
        b: ch(0),
        a: 1.,
    }
}

static VEIL: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("veil.wgsl")));

/// Isolate only the decoration. Text and controls stay in the normal Rune pass,
/// and the gradient remains readable if the shader is unavailable.
pub fn backdrop(content: El, height: f32, animated: bool, strength: f32) -> El {
    let shader = ElementShader::new(&*VEIL)
        .clock(animated)
        .uniform_f32(strength)
        .uniform_f32(if animated { 1. } else { 0. });
    let sky = el()
        .key("veil-light")
        .absolute(0., 0.)
        .w_full()
        .h(height)
        .gradient(c(0x1b2b56), c(BACKGROUND))
        .shader(shader);
    col()
        .w_full()
        .h_full()
        .fill(c(BACKGROUND))
        .child(sky)
        .child(content)
}

// Keep the same symbol and color per category across all windows.
macro_rules! glyph {
    ($name:literal,$path:literal) => {
        Icon { name: concat!("ov-", $name), view:24.,
            body:concat!(r#"<path stroke="currentColor" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d=""#, $path, r#""/>"#) }
    }
}

pub static SHARE: Icon = glyph!("share", "M4 13v6h16v-6M12 15V3m-5 5 5-5 5 5");
pub static MONITOR: Icon = glyph!("monitor", "M3 4h18v13H3zM12 17v4m-4 0h8");
pub static RESET: Icon = glyph!("reset", "M4 11a8 8 0 1 1 2 6M4 5v6h6");

static FIELDS: [(Icon, u32); 7] = [
    (glyph!("mail", "M3 5h18v14H3zM3 6l9 7 9-7"), 0x80b5ff),
    (
        glyph!("lock", "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3"),
        0xc1a2ff,
    ),
    (
        glyph!(
            "globe",
            "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M3 12h18M12 3q-8 9 0 18 8-9 0-18"
        ),
        0x66e4d7,
    ),
    (
        glyph!(
            "network",
            "M9 3h6v5H9zM3 16h6v5H3zM15 16h6v5h-6zM12 8v4M6 16v-4h12v4"
        ),
        0x77d6ff,
    ),
    (
        glyph!(
            "wallet",
            "M4 7l13-4v4M4 7h16v13H4zM20 11h-6v5h6M16.5 13.5h.2"
        ),
        0xffc583,
    ),
    (
        glyph!(
            "chip",
            "M6 6h12v12H6zM10 10h4v4h-4zM9 3v3m6-3v3M9 18v3m6-3v3M3 9h3m-3 6h3m12-6h3m-3 6h3"
        ),
        0xf3a5cf,
    ),
    (
        glyph!("id", "M10 3L6 21M18 3l-4 18M4 9h17M3 15h17"),
        0x9caaff,
    ),
];

pub fn field_icon(index: usize) -> El {
    let (symbol, tint) = &FIELDS[index];
    let mut tile = c(*tint);
    tile.a = 0.105;
    row()
        .size(28., 28.)
        .center()
        .radius(8.)
        .fill(tile)
        .child(icon(symbol, 17.).color(c(*tint)))
}
