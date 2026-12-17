//! Explicit opt-in renderer for synthetic, single-value fields.
use oopsieveil_detect::{Field, Kind, classify};
use oopsieveil_redact::render_field;
use veil_bridge::{ABI, Packet, Request};

#[unsafe(no_mangle)]
pub extern "C" fn veil_version() -> u32 {
    ABI
}

#[unsafe(no_mangle)]
pub extern "C" fn veil_render_v1(req: Request) -> Packet {
    std::panic::catch_unwind(|| render(req))
        .ok()
        .flatten()
        .unwrap_or(Packet::ERROR)
}

fn render(req: Request) -> Option<Packet> {
    let value = req.value.read()?;
    let field = Field {
        protected: req.category == 1,
        ..Field::default()
    };
    let kind = field.kind().or_else(|| classify(value))?;
    let expected = [
        Kind::Email,
        Kind::Password,
        Kind::Ipv4,
        Kind::Ipv6,
        Kind::Wallet,
        Kind::Mac,
        Kind::Uuid,
    ];
    if expected.get(req.category as usize) != Some(&kind) {
        return None;
    }
    let fallback = || render_field(&field, value);
    let n = req.seed;
    let mut result = match req.mode {
        0 => fallback(),
        1 => match kind {
            Kind::Email => format!("demo-{:08x}@example.invalid", n as u32),
            Kind::Password => format!("[DEMO-PASSWORT-{:06X}]", n & 0xffffff),
            Kind::Ipv4 => format!("198.51.100.{}", 1 + n % 254),
            Kind::Ipv6 => format!("2001:db8:ffff::{:x}", n as u16),
            Kind::Wallet => format!("0xDEMO-{:016X}-INVALID", n),
            Kind::Mac => format!(
                "02:00:00:{:02X}:{:02X}:{:02X}",
                (n >> 16) as u8,
                (n >> 8) as u8,
                n as u8
            ),
            Kind::Uuid => format!("00000000-0000-4000-8000-{:012x}", n & 0xffffffffffff),
        },
        2 => {
            let alias = req.custom.read()?.trim();
            if alias.is_empty() || alias.chars().count() > 32 {
                fallback()
            } else if matches!(kind, Kind::Wallet | Kind::Password) {
                if alias.len() > 20
                    || !alias
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-')
                {
                    fallback()
                } else {
                    format!("[DEMO-{alias}]")
                }
            } else {
                alias.to_owned()
            }
        }
        _ => return None,
    };
    if !value.is_empty() && result.contains(value) {
        result = fallback();
    }
    Packet::new(&result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modes_and_invalid_requests() {
        for (i, sample) in [
            "a@example.invalid",
            "synthetic-only",
            "192.0.2.1",
            "2001:db8::1",
            "0x0123456789abcdef0123456789abcdef01234567",
            "02:00:00:ab:cd:ef",
            "01234567-89ab-4cde-8012-3456789abcde",
        ]
        .iter()
        .enumerate()
        {
            let mut r = Request {
                category: i as u32,
                mode: 0,
                seed: 42,
                value: Packet::new(sample).unwrap(),
                custom: Packet::new("Studio").unwrap(),
            };
            for mode in 0..3 {
                r.mode = mode;
                let p = veil_render_v1(r);
                let out = p.read().unwrap();
                assert!(!out.is_empty() && !out.contains(*sample));
                assert_eq!(veil_render_v1(r).read(), Some(out));
                if mode == 2 {
                    assert!(out.contains("Studio"));
                }
                if mode == 1 && i == 4 {
                    assert!(classify(out).is_none());
                }
            }
            r.custom = Packet::ERROR;
            assert!(veil_render_v1(r).read().unwrap().contains("REDACTED"));
            r.category = 99;
            assert_eq!(veil_render_v1(r).read(), Some(""));
        }
        assert!(Packet::new(&"a".repeat(128)).is_none());
        assert!(Packet([255; 128]).read().is_none());
    }
}
