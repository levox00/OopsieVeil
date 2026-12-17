//! Bounded streaming preview for plain text, not a terminal emulator.
#![forbid(unsafe_code)]

use oopsieveil_detect::{Field, Kind, classify};

const MAX_TOKEN_BYTES: usize = 320;
const HIDDEN: &str = "[TOKEN REDACTED]";

/// One instance per input stream. Dropping it discards unfinished input.
#[derive(Default)]
pub struct Preview {
    pending: Vec<u8>,
    oversized: bool,
}

impl Preview {
    /// Returns only finalized output. Never pass an undecided suffix through.
    pub fn push(&mut self, input: &[u8]) -> String {
        let mut out = String::new();
        for &byte in input {
            if is_separator(byte) {
                self.flush(&mut out);
                out.push(char::from(byte));
            } else if self.pending.len() == MAX_TOKEN_BYTES {
                self.oversized = true;
            } else {
                self.pending.push(byte);
            }
        }
        out
    }

    /// Call only at normal end of input, never at an arbitrary chunk boundary.
    pub fn finish(mut self) -> String {
        let mut out = String::new();
        self.flush(&mut out);
        out
    }

    fn flush(&mut self, out: &mut String) {
        if self.oversized {
            out.push_str(HIDDEN);
        } else if let Ok(token) = str::from_utf8(&self.pending)
            && !token.chars().any(char::is_control)
        {
            redact_token(token, out);
        } else {
            out.push_str(HIDDEN);
        }
        self.pending.clear();
        self.oversized = false;
    }
}

fn is_separator(byte: u8) -> bool {
    matches!(
        byte,
        b' ' | b'\n' | b'\r' | b'\t' | b',' | b';' | b'<' | b'>' | b'(' | b')' | b'[' | b']' | b'"'
    )
}

fn redact_token(token: &str, out: &mut String) {
    // Colons may belong to IPv6, including the final "::".
    let value = token.trim_end_matches(['.', '!', '?']);
    out.push_str(match classify(value) {
        Some(kind) => placeholder(kind),
        None => value,
    });
    out.push_str(&token[value.len()..]);
}

/// Render a complete field snapshot. Sensitive metadata wins even for
/// partial or multi-word input. The original field is never modified.
pub fn render_field(field: &Field<'_>, value: &str) -> String {
    if let Some(kind) = field.kind() {
        return placeholder(kind).to_owned();
    }
    let mut preview = Preview::default();
    let mut output = preview.push(value.as_bytes());
    output.push_str(&preview.finish());
    output
}

fn placeholder(kind: Kind) -> &'static str {
    match kind {
        Kind::Password => "[PASSWORD REDACTED]",
        Kind::Wallet => "[WALLET REDACTED]",
        Kind::Email => "[EMAIL REDACTED]",
        Kind::Ipv4 => "[IPV4 REDACTED]",
        Kind::Ipv6 => "[IPV6 REDACTED]",
        Kind::Mac => "[MAC REDACTED]",
        Kind::Uuid => "[UUID REDACTED]",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_masks_incomplete_fields_and_overrides_content() {
        for field in [
            Field {
                protected: true,
                ..Field::default()
            },
            Field {
                autocomplete: "section-login new-password",
                ..Field::default()
            },
            Field {
                label: "Passwort",
                ..Field::default()
            },
        ] {
            for value in ["", "a", "two words", "a@example.invalid"] {
                assert_eq!(render_field(&field, value), "[PASSWORD REDACTED]");
            }
        }
        let mail = Field {
            label: "E-Mail-Adresse",
            ..Field::default()
        };
        assert_eq!(render_field(&mail, "a"), "[EMAIL REDACTED]");
        assert_eq!(render_field(&Field::default(), "Test 42"), "Test 42");
    }

    #[test]
    fn wallet_candidates_are_masked_across_chunks() {
        let address = format!("0x{}", "ab".repeat(20));
        for split in 0..=address.len() {
            let mut stream = Preview::default();
            let (left, right) = address.as_bytes().split_at(split);
            assert!(stream.push(left).is_empty());
            assert!(stream.push(right).is_empty());
            assert_eq!(stream.finish(), "[WALLET REDACTED]");
        }
        assert_eq!(render_field(&Field::default(), "0x123"), "0x123");
    }

    #[test]
    fn all_byte_splits_including_inside_unicode_are_safe() {
        let input = "Für <名@example.invalid>, 192.0.2.1 und [2001:db8::1].";
        let expected = "Für <[EMAIL REDACTED]>, [IPV4 REDACTED] und [[IPV6 REDACTED]].";
        for split in 0..=input.len() {
            let (left, right) = input.as_bytes().split_at(split);
            let mut stream = Preview::default();
            let mut output = stream.push(left);
            assert!(expected.starts_with(&output));
            output.push_str(&stream.push(right));
            assert!(expected.starts_with(&output));
            output.push_str(&stream.finish());
            assert_eq!(output, expected);
        }
    }

    #[test]
    fn structured_values_are_hidden_at_every_chunk_size() {
        let input = concat!(
            "Netz 192.0.2.7:443, [2001:db8::1]:443 ",
            "02-00-00-00-ab-CD; {01234567-89ab-4cde-8012-3456789abcde}."
        );
        let expected = concat!(
            "Netz [IPV4 REDACTED], [[IPV6 REDACTED]]:443 ",
            "[MAC REDACTED]; [UUID REDACTED]."
        );
        for size in 1..=input.len() {
            let mut stream = Preview::default();
            let mut output = String::new();
            for chunk in input.as_bytes().chunks(size) {
                output.push_str(&stream.push(chunk));
                assert!(expected.starts_with(&output));
            }
            output.push_str(&stream.finish());
            assert_eq!(output, expected);
        }
    }

    #[test]
    fn releases_no_prefix_before_end_of_input() {
        for token in ["ada@example.invalid", "192.0.2.1", "2001:db8::"] {
            let mut stream = Preview::default();
            for byte in token.bytes() {
                assert!(stream.push(&[byte]).is_empty());
            }
            assert!(stream.finish().ends_with(" REDACTED]"));
        }
    }

    #[test]
    fn preserves_ordinary_text_and_keeps_streams_apart() {
        let mut a = Preview::default();
        let mut b = Preview::default();
        assert_eq!(a.push(b"Kontakt ada@"), "Kontakt ");
        let text = "Grüße, Version 1.2.3!\r\n";
        assert_eq!(b.push(text.as_bytes()), text);
        assert_eq!(a.push(b"example.invalid fertig"), "[EMAIL REDACTED] ");
        assert_eq!(a.finish(), "fertig");
        assert!(b.finish().is_empty());
    }

    #[test]
    fn oversized_and_invalid_tokens_are_suppressed_and_state_recovers() {
        let mut stream = Preview::default();
        assert!(stream.push(&[b'x'; MAX_TOKEN_BYTES]).is_empty());
        assert!(stream.push(&[b'y'; 8192]).is_empty());
        assert_eq!(stream.pending.len(), MAX_TOKEN_BYTES);
        assert_eq!(stream.push(b" ok "), "[TOKEN REDACTED] ok ");
        assert_eq!(
            stream.push(b"\xff \0 "),
            "[TOKEN REDACTED] [TOKEN REDACTED] "
        );
        assert!(stream.finish().is_empty());
    }
}
