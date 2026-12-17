//! Project untrusted text onto known fields only. Never copy arbitrary lines,
//! screenshots, window titles, file names or parser errors into the share view.
use super::{Plugin, share};
use oopsieveil_detect::{Kind, classify};
use std::collections::BTreeSet;
use veil_bridge::{ENABLED, hides};

pub const LIMIT: usize = 64;
#[derive(Clone, PartialEq, Eq)]
pub struct Value {
    pub category: usize,
    pub text: String,
    pub original: bool,
}

fn index(kind: Kind) -> usize {
    match kind {
        Kind::Email => 0,
        Kind::Password => 1,
        Kind::Ipv4 => 2,
        Kind::Ipv6 => 3,
        Kind::Wallet => 4,
        Kind::Mac => 5,
        Kind::Uuid => 6,
    }
}

fn candidates(input: &str) -> Vec<(usize, &str)> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for line in input.lines() {
        let line = line.trim();
        // Never collect a password value or pass it through as another category.
        if line.split(|c: char| !c.is_alphanumeric()).any(|w| {
            ["password", "passwort", "passphrase", "pwd"]
                .iter()
                .any(|k| w.eq_ignore_ascii_case(k))
        }) {
            if seen.insert((1, "synthetic-only")) {
                result.push((1, "synthetic-only"));
            }
        } else {
            for part in line.split(|c: char| c.is_whitespace() || ",;|<>\"=()[]".contains(c)) {
                let part = part.trim_matches(['\'', '.', '!', '?', '{', '}']);
                if part.is_empty() || part.len() >= 128 {
                    continue;
                }
                let Some(kind) = classify(part) else {
                    continue;
                };
                if kind == Kind::Email {
                    // The detector intentionally accepts broad email-like tokens.
                    // Never treat a URL, label or a credential prefix as an address.
                    let Some((local, _)) = part.split_once('@') else {
                        continue;
                    };
                    if part.matches('@').count() != 1
                        || !local
                            .chars()
                            .all(|c| c.is_alphanumeric() || "._+-".contains(c))
                    {
                        continue;
                    }
                }
                let candidate = (index(kind), part);
                if seen.insert(candidate) {
                    result.push(candidate);
                }
                if result.len() >= LIMIT {
                    break;
                }
            }
        }
        if result.len() >= LIMIT {
            break;
        }
    }
    result
}

pub fn project(
    input: &str,
    dll: &Plugin,
    rules: u8,
    seed: u64,
    modes: &super::modes::Modes,
) -> Vec<Value> {
    if rules & ENABLED == 0 {
        return vec![];
    }
    let mut values = Vec::new();
    let mut sources = Vec::new();
    for (category, source) in candidates(input) {
        let original = !hides(rules, category as u32);
        if category == 1 && original {
            continue;
        }
        // Stable aliases within this connection. The secret key is never persisted.
        let mut key = [0; 32];
        key[..8].copy_from_slice(&seed.to_le_bytes());
        let hash = blake3::keyed_hash(&key, source.as_bytes());
        let salt = u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap());
        if !original {
            sources.push(source);
        }
        if let Some(text) = share::replacement(dll, salt, rules, category, source, &modes[category])
        {
            values.push(Value {
                category,
                text,
                original,
            });
        }
    }
    values.retain(|v| !sources.iter().any(|src| v.text.contains(src)));
    values
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_fields_and_never_password_content() {
        let values = candidates(
            "Private title\nPassword: test@example.invalid\nEmail: yes@example.invalid\nhttps://user:secret@example.invalid\n192.0.2.12, 192.0.2.12",
        );
        assert_eq!(
            values,
            [
                (1, "synthetic-only"),
                (0, "yes@example.invalid"),
                (2, "192.0.2.12")
            ]
        );
    }
    #[test]
    fn test_document_contains_all_fields() {
        let set = candidates(include_str!("../../../demos/Notepad.txt"))
            .into_iter()
            .map(|(n, _)| n)
            .collect::<BTreeSet<_>>();
        assert_eq!(set, (0..7).collect());
    }
    #[test]
    fn bounded_and_deduplicated() {
        let many = (0..200)
            .map(|i| format!("192.0.2.{i} "))
            .collect::<String>();
        assert_eq!(candidates(&many).len(), LIMIT);
    }
}
