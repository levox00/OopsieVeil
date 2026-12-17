//! Fixed-size UTF-8 packets. No pointers or shared allocator across the ABI.
#![forbid(unsafe_code)]

pub const ABI: u32 = 1;
pub const NAMES: [&str; 7] = ["Email", "Password", "IPv4", "IPv6", "Wallet", "MAC", "UUID"];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Packet(pub [u8; 128]);

impl Packet {
    pub const ERROR: Self = Self([0; 128]);

    pub fn new(s: &str) -> Option<Self> {
        if s.len() >= 128 || s.chars().any(char::is_control) {
            return None;
        }
        let mut p = Self::ERROR;
        p.0[..s.len()].copy_from_slice(s.as_bytes());
        Some(p)
    }

    pub fn read(&self) -> Option<&str> {
        let end = self.0.iter().position(|&b| b == 0)?;
        let s = str::from_utf8(&self.0[..end]).ok()?;
        (!s.chars().any(char::is_control)).then_some(s)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request {
    pub category: u32,
    pub mode: u32,
    pub seed: u64,
    pub value: Packet,
    pub custom: Packet,
}

pub type Version = extern "C" fn() -> u32;
pub type Render = extern "C" fn(Request) -> Packet;

/// High bit enables this app. Low seven bits select which fields to hide.
/// Start with each app off, with all categories preselected. Toggling the
/// app changes only ENABLED and preserves the user's category choices.
pub const ENABLED: u8 = 0x80;
pub const HIDE_ALL: u8 = 0x7f;
pub const DEFAULT_RULES: u8 = HIDE_ALL;
pub const REPLACE_ALL: u8 = ENABLED | HIDE_ALL;

pub fn hides(rules: u8, category: u32) -> bool {
    category < NAMES.len() as u32 && rules & ENABLED != 0 && rules & (1 << category) != 0
}

/// Optional v1 extension. A host supplies one app's policy and one typed field.
pub type Filter = extern "C" fn(Request, u8) -> Packet;
