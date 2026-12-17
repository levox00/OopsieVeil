//! Offline demonstration. Accepts no user content.
#![forbid(unsafe_code)]

use oopsieveil_redact::Preview;
use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

const HELP: &str = "oopsieveil-cli demo\nLokale Vorschau mit Testdaten. Kein aktiver Schutz.";

fn demo() -> String {
    let mut preview = Preview::default();
    let mut output = String::new();
    for chunk in [
        "Kontakt ada@",
        "example.invalid fertig\nIPv4 192.0.",
        "2.1\nIPv6 2001:db8:",
        ":1\nMAC 02:00:00:",
        "00:ab:cd\nUUID 01234567-89ab-4cde-8012-3456789abcde\nKontrolle · Grüße aus dem Test.",
    ] {
        output.push_str(&preview.push(chunk.as_bytes()));
    }
    output.push_str(&preview.finish());
    output
}

fn run(mut args: impl Iterator<Item = OsString>) -> Result<String, &'static str> {
    let Some(command) = args.next() else {
        return Ok(HELP.to_owned());
    };
    if args.next().is_some() {
        return Err(HELP);
    }
    match command.to_str() {
        Some("demo") => Ok(format!(
            "Synthetische Vorschau · Kein aktiver Schutz\n{}",
            demo()
        )),
        Some("-h" | "--help") => Ok(HELP.to_owned()),
        _ => Err(HELP),
    }
}

fn main() -> ExitCode {
    match run(env::args_os().skip(1)) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_preview_matches_expected_output() {
        let output = run(["demo"].into_iter().map(OsString::from)).unwrap();
        assert_eq!(
            output,
            concat!(
                "Synthetische Vorschau · Kein aktiver Schutz\n",
                "Kontakt [EMAIL REDACTED] fertig\n",
                "IPv4 [IPV4 REDACTED]\n",
                "IPv6 [IPV6 REDACTED]\n",
                "MAC [MAC REDACTED]\n",
                "UUID [UUID REDACTED]\n",
                "Kontrolle · Grüße aus dem Test."
            )
        );
    }

    #[test]
    fn rejects_user_content_without_echoing_it() {
        let unexpected = "ada@example.invalid";
        assert_eq!(run([unexpected].into_iter().map(OsString::from)), Err(HELP));
        let extra = ["demo", unexpected].into_iter().map(OsString::from);
        assert_eq!(run(extra), Err(HELP));
    }
}
