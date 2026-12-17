# OopsieVeil · Windows-Testlabor

[Zur Übersicht](../README.md) · [Testhost](../desktop/src/main.rs) · [DLL](../crates/runtime/src/lib.rs) · [ABI](../crates/bridge/src/lib.rs)

## Bedienung

Die Rune-App startet ohne DLL. „DLL laden“ aktiviert die Vorschau für die sieben fest eingebauten Beispiele. „DLL entladen“ beendet die Vorschau. Die App greift weder auf fremde Prozesse noch auf echte Eingaben anderer Anwendungen zu. Vor dem Laden und nach dem Entladen erscheint ein Strich. Ein Ladefehler wird im Kopfbereich angezeigt.

| Modus | Verhalten |
| --- | --- |
| Platzhalter | Die Kategorie bleibt sichtbar. |
| Zufall | Ein Ersatz je Kategorie bleibt bis zum Neuwürfeln oder Neustart stabil. Die Zuordnung unterscheidet keine Einzelpersonen innerhalb einer Kategorie. |
| Eigener Wert | Eingabefeld pro Kategorie. Nur erfundene Daten verwenden. Kein Speichern. |

Für E-Mail, IP, MAC und UUID sind eigene Texte bis 32 Zeichen und maximal 127 UTF-8-Bytes vorgesehen. Für Wallet und Passwort sind 1 bis 20 ASCII-Buchstaben, Ziffern oder Bindestriche zugelassen. Die DLL setzt den Namen in eine Demo-Markierung. Zufällige Wallet-Werte sind absichtlich ungültig. Leere und unzulässige Ersatzwerte führen zum Platzhalter. Die Vorschau verändert keine Quelldaten.

## Vertrag und Grenzen

Nur Windows x64 MSVC, beide Artefakte aus demselben vertrauenswürdigen Build-Ordner. Die App lädt ausschließlich die benachbarte veil_runtime.dll. Keine DLL aus Downloads dazukopieren. Die ABI-Prüfung prüft Kompatibilität, keine Signatur. Windows lädt die Bibliothek bereits vor der Versionsabfrage. Das Betriebssystem weist eine inkompatible Architektur beim Laden ab.

Die DLL verarbeitet genau einen synthetischen Feldwert je Aufruf. Der Host erwartet eine Kategorie und die DLL prüft den Wert mit dem Rust-Detektor. Das Passwortfeld hat ein Schutzmerkmal. Unerwartete Kategorien und fehlerhafte Ausgaben sperren die Vorschau. Die Schnittstelle verwendet begrenzte UTF-8-Puffer ohne geteilten Heap. Es gibt keine Hintergrundthreads oder registrierten Rückrufe. Bei einem Wechsel auf eine inkompatible Schnittstelle ist ein neuer Export erforderlich.

## Tests reproduzieren

Die [Build-Anleitung](../README.md) beschreibt die nötigen Werkzeuge. Nach dem ersten Build lassen sich die Tests mit lokalem Cargo-Cache offline wiederholen. Die folgenden Zeilen sind Argumentlisten für Cargo. Der eigene Desktop-Workspace hält die CLI unabhängig von Rune. Das gemeinsame Zielverzeichnis platziert DLL und Host nebeneinander.

```text
test --offline --workspace
build --offline -p veil-runtime --target-dir target
test --offline --manifest-path desktop/Cargo.toml --target-dir target
build --offline --manifest-path desktop/Cargo.toml --target-dir target
```

Danach target/debug/veil-dummy.exe mit dem einzelnen Argument `--self-test` isoliert starten. Erwarteter Exitcode 0 nach Laden, 21 Kombinationen und Entladen. Bei fehlender DLL in einem separaten Testverzeichnis wird 1 erwartet. Für eine Bildprüfung separat die Rune-Argumente `--snap dummy.png` verwenden. Die Startansicht zeigt die deaktivierte DLL. Fehlende Offline-Abhängigkeiten und abweichende Toolchains dokumentieren.

## Ergebnis am 17.12.2026

Beide Debug-Builds liefen offline mit Rust 1.100.1 für Windows x64 MSVC. Die zwei Desktop-Tests prüfen den deaktivierten Start und die Grenzen der voreingestellten Ersatzwerte. Der UUID-Ersatz lautet nun `Test-ID-01` und bleibt unter der Grenze von 32 Zeichen.

- Mit benachbarter DLL bestand `--self-test` alle 21 Kombinationen, einschließlich Laden und Entladen. Ohne DLL lieferte derselbe Test erwartungsgemäß Exitcode 1.
- Das Headless-Skript klickte auf `plugin`. PNG und Elementbaum zeigten alle sieben Platzhalter. Ein zweites Skript klickte anschließend auf `mode-6-2`. Im UUID-Feld und in der Ausgabe stand der eigene Ersatzwert. Keiner der sieben synthetischen Originalwerte erschien in den beiden geprüften Elementbäumen.
- Die Prüfung umfasst keine Aufnahme durch OBS, keine Bildschirmfreigabe und keine fremden Fenster.

Die [HTML-Vorschau](../demos/index.html) ist unabhängig von der DLL.

## App-Symbol

Die [SVG-Datei](../desktop/assets/oopsieveil.svg) liefert das Symbol für die HTML-Demo und die native App. Das [Build-Skript](../desktop/build.rs) erzeugt acht Windows-Bitmaps von 16 bis 256 Pixeln und bindet sie als Icon-Gruppe 1 in die EXE ein. Rune verwendet diese Ressource für Fenster und Taskleiste. Die Kopfzeile behält das Symbol auch bei ausgeschalteter DLL.
