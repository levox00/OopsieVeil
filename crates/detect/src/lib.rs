//! Recognition for individual plain-text tokens. No I/O or logging.
#![forbid(unsafe_code)]

use std::net::{IpAddr, SocketAddrV4};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Email,
    Ipv4,
    Ipv6,
    Mac,
    Uuid,
    Password,
    Wallet,
}

/// Adapter-provided metadata only. Never pass the field value as a label.
#[derive(Default)]
pub struct Field<'a> {
    pub protected: bool,
    pub input_type: &'a str,
    pub autocomplete: &'a str,
    pub label: &'a str,
}

impl Field<'_> {
    pub fn kind(&self) -> Option<Kind> {
        let hint =
            format!("{} {} {}", self.input_type, self.autocomplete, self.label).to_lowercase();
        let words = || hint.split(|c: char| !c.is_alphanumeric());
        if self.protected
            || words().any(|w| matches!(w, "password" | "passwort" | "passphrase" | "pwd"))
        {
            Some(Kind::Password)
        } else if words().any(|w| matches!(w, "email" | "mail" | "emailadresse" | "mailadresse")) {
            Some(Kind::Email)
        } else if words().any(|w| matches!(w, "wallet" | "walletadresse" | "walletaddress")) {
            Some(Kind::Wallet)
        } else {
            None
        }
    }
}

/// Classify a complete token, without enclosing punctuation.
pub fn classify(token: &str) -> Option<Kind> {
    // EVM address shape only. No checksum or ownership claim.
    if token.len() == 42
        && (token.starts_with("0x") || token.starts_with("0X"))
        && token[2..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Some(Kind::Wallet);
    }
    if token.contains('@') {
        return looks_like_email(token).then_some(Kind::Email);
    }
    if token.parse::<SocketAddrV4>().is_ok() {
        return Some(Kind::Ipv4);
    }
    if token.len() == 17 && (hex_groups(token, ':', &[2; 6]) || hex_groups(token, '-', &[2; 6])) {
        return Some(Kind::Mac);
    }
    let id = token
        .strip_prefix('{')
        .and_then(|inner| inner.strip_suffix('}'))
        .unwrap_or(token);
    if id.len() == 36 && hex_groups(id, '-', &[8, 4, 4, 4, 12]) {
        return Some(Kind::Uuid);
    }
    match token.parse::<IpAddr>().ok()? {
        IpAddr::V4(_) => Some(Kind::Ipv4),
        IpAddr::V6(_) => Some(Kind::Ipv6),
    }
}

fn hex_groups(value: &str, separator: char, widths: &[usize]) -> bool {
    let mut groups = value.split(separator);
    widths.iter().all(|&width| {
        groups.next().is_some_and(|group| {
            group.len() == width && group.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    }) && groups.next().is_none()
}

// Intentionally broader than address validation. Prefer hiding a whole
// candidate to leaking a prefix attached to an address (e.g. "to=ada@…").
fn looks_like_email(token: &str) -> bool {
    let Some((local, domain)) = token.rsplit_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && domain.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_bounded_plain_text_examples() {
        for token in ["ada+tag@example.invalid", "名@sub.example.invalid"] {
            assert_eq!(classify(token), Some(Kind::Email));
        }
        assert_eq!(classify("192.0.2.1"), Some(Kind::Ipv4));
        assert_eq!(classify("2001:db8::1"), Some(Kind::Ipv6));
    }

    #[test]
    fn recognizes_structured_identifiers_and_endpoints() {
        for mac in ["02:ab:CD:00:01:ef", "02-AB-cd-00-01-EF"] {
            assert_eq!(classify(mac), Some(Kind::Mac));
        }
        let id = "01234567-89ab-4cde-8012-3456789abcde";
        assert_eq!(classify(id), Some(Kind::Uuid));
        assert_eq!(classify(&format!("{{{id}}}")), Some(Kind::Uuid));
        assert_eq!(classify("192.0.2.1:443"), Some(Kind::Ipv4));
        for invalid in [
            "02:ab-CD:00:01:ef",
            "02:ab:CD:00:01:zz",
            "01234567-89ab-4cde-8012-3456789abcdg",
            "192.0.2.1:65536",
        ] {
            assert_eq!(classify(invalid), None);
        }
    }

    #[test]
    fn keeps_handles_versions_and_malformed_values() {
        for token in [
            "@example.invalid",
            "team@local",
            "a@b..c",
            "1.2.3",
            "256.0.0.1",
        ] {
            assert_eq!(classify(token), None);
        }
    }
}
