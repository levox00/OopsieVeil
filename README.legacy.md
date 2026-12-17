[English](README.md) · [Deutsch](README.de.md) · **Archive / Archiv**

# OopsieVeil · Original Windows lab

The first Windows interface let you try replacements on seven sample fields. This page preserves the original German README and screenshot from [the first published version](https://github.com/levox00/OopsieVeil/tree/68abfbb2bdc71eadbf18187d7b2379f14f462ab1). Use that revision to reproduce the instructions below. The [current Windows app](README.md) opens the app picker instead.

Die folgende Anleitung gehört zur ersten veröffentlichten Version. Für die aktuelle App gilt die [deutsche Anleitung](README.de.md).

---

<p align="center">
  <img src="desktop/assets/oopsieveil.svg" width="84" height="84" alt="">
</p>

# OopsieVeil

Wie sieht eine Bildschirmdemo aus, wenn E-Mail-Adressen, Passwörter oder Gerätekennungen durch Testwerte ersetzt werden? Mit OopsieVeil kannst du drei Varianten direkt vergleichen. Wähle je Feld einen Platzhalter, einen zufälligen Alias oder einen eigenen Wert.

**Lokaler Prototyp für Windows.** Die Maskierung gilt nur für die Vorschau. Andere Anwendungen, dein Bildschirm und OBS-Aufnahmen bleiben unverändert. Verwende ausschließlich erfundene Daten.

![OopsieVeil unter Windows mit geladenem Testmodul und sieben maskierten Feldern](docs/media/legacy-lab.png)

## Schnell ausprobieren

| Einstieg | Was du ausprobieren kannst |
| --- | --- |
| [Browser-Demo](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/demos/index.html) | Lade das Repository herunter und öffne `demos/index.html` lokal. Teste Formulare, Benachrichtigungen und Freitext. Links bleibt der Ausgangstext sichtbar. Die Seite arbeitet mit eigenen JavaScript-Regeln. |
| [Windows-Testlabor](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/DUMMY.md) | Lade die mitgelieferte Rust-DLL per Klick. Wechsle zwischen den drei Modi für E-Mail, Passwort, IPv4, IPv6, Wallet, MAC und UUID. |
| [Rust-CLI](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/crates/cli/src/main.rs) | Prüfe, wie ein in mehrere Blöcke aufgeteilter Text beim Zusammenfügen maskiert wird. Die Demo nimmt ausschließlich eingebaute Beispiele an. |

## Windows-App bauen

Getestet mit Rust 1.100.1 für Windows x64 MSVC, Visual Studio C++ Build Tools und Windows SDK. Für den ersten Desktop-Build braucht Cargo Zugriff auf GitHub und crates.io. Der Haupt-Workspace verwendet ausschließlich lokale Crates. Der [separate Desktop-Workspace](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/desktop/Cargo.toml) bindet Rune über einen [festen Commit](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/RUNE_PIN.md) ein.

Im Projektverzeichnis in PowerShell ausführen.

```powershell
cargo build --locked -p veil-runtime --target-dir target
cargo build --locked --manifest-path desktop/Cargo.toml --target-dir target
.\target\debug\veil-dummy.exe
```

Die App startet mit ausgeschalteter DLL. Wähle **DLL laden** und danach beispielsweise **Eigener Wert** in der UUID-Zeile. **Neu würfeln** aktualisiert die Zufallswerte. **DLL entladen** beendet die Vorschau. Einstellungen gelten für die laufende Sitzung.

Die EXE und `veil_runtime.dll` gehören in denselben vertrauenswürdigen Build-Ordner. Lade keine fremden DLLs dazu. Bei einem Ladefehler prüfe zuerst, ob beide Builds dasselbe Zielverzeichnis verwenden.

## CLI und Tests

```powershell
cargo run --locked --offline -- demo
cargo test --locked --workspace
cargo test --locked --manifest-path desktop/Cargo.toml --target-dir target
.\target\debug\veil-dummy.exe --self-test
$LASTEXITCODE
```

Der Selbsttest benötigt die beiden Windows-Builds von oben. Er läuft ohne Fenster und liefert bei Erfolg `0`. Die CLI zeigt unter anderem diese Ausgabe.

```text
Kontakt [EMAIL REDACTED] fertig
IPv4 [IPV4 REDACTED]
IPv6 [IPV6 REDACTED]
MAC [MAC REDACTED]
UUID [UUID REDACTED]
Kontrolle · Grüße aus dem Test.
```

### Geprüfter Stand vom 17.12.2026

- 13 Rust-Tests im Hauptprojekt und zwei im Desktop-Workspace bestanden. Formatprüfung und Clippy mit Warnungen als Fehler bestanden in beiden Workspaces.
- Der DLL-Selbsttest bestand alle 21 Kombinationen. Ohne DLL meldete der Testhost den erwarteten Fehler.
- Headless-Tests prüften das App-Symbol, den Wechsel der Modi und die maskierten Werte im Rune-Elementbaum. Chromium meldete 35 von 35 bestandenen Regeltests für die HTML-Demo.

### Grenzen

Die Rust-Textvorschau puffert das letzte Wort bis zum Trennzeichen oder Eingabeende. Ungültiges UTF-8 und Wörter über 320 Byte ersetzt sie vollständig. Die Regeln können harmlose Werte verdecken oder Adressen in URLs übersehen. Wallet-Erkennung prüft das EVM-Format mit 40 Hex-Zeichen, keine Prüfsumme. Beliebige Passwörter ohne passenden Feldhinweis werden nicht zuverlässig erkannt. Terminal-Steuerfolgen, Aufnahmesoftware und externe Anfragen sind außerhalb des Testumfangs.

## Weiterführende Dokumentation

[Bedienung und DLL-Vertrag](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/DUMMY.md) · [Architektur](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/ARCHITECTURE.md) · [Bedrohungsmodell](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/THREAT_MODEL.md) · [Unterstützte Oberflächen](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/SUPPORT_MATRIX.md) · [Projektplan](https://github.com/levox00/OopsieVeil/blob/68abfbb2bdc71eadbf18187d7b2379f14f462ab1/docs/PLAN.md)

[Zwischenstand des englischen Testlabors](docs/media/testlabor.png)
