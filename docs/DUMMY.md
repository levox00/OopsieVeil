# OopsieVeil · Windows-Testlabor

[Zur Übersicht](../README.md) · [Testhost](../desktop/src/main.rs) · [DLL](../crates/runtime/src/lib.rs) · [ABI](../crates/bridge/src/lib.rs)

## Freigabefenster im Hauptprogramm

Schalte zuerst **OopsieVeil Lab** ein. Beim Ausschalten oder Entfernen der Zuordnung leert sich die Freigabe und das lokale Eingabefenster schließt sich. Die App-Auswahl öffnet über **OopsieVeil Lab …** die Ansichten **Share view** und **Local view** direkt im Hauptprogramm. Nur **OopsieVeil Share** als Aufnahmequelle auswählen. Beide Ansichten starten mit Beispieldaten. Die lokale Ansicht fordert für ihr eigenes Fenster `WDA_EXCLUDEFROMCAPTURE` an. Sie prüft die Einstellung über [GetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowdisplayaffinity) vor dem Zeichnen, beim Übernehmen und regelmäßig während der Sitzung. Ohne Bestätigung zeigt sie die Freigabeausgabe. Andere Apps und nicht unterstützte Aufnahmeverfahren bleiben außerhalb dieser Prüfung.

Lokal sind sechs Felder editierbar, das Passwort bleibt ein festes Beispiel. Nur typgerechte Testwerte bis 127 UTF-8-Bytes verwenden. Die Freigabe erhält erst mit **Apply to share** sieben gemeinsam geprüfte Werte. Bei orange markierten Ausnahmen muss **Confirm originals** folgen. Bei einem Fehler bleibt die letzte Ausgabe stehen. Eine Regeländerung setzt die Ausgabe auf Beispiele zurück. **Reset samples** verwirft zusätzlich die Eingaben. Die Anwendung schreibt die Feldinhalte nicht in die Einstellungsdatei.

Im Hauptprogramm wählst du den Ersatz rechts neben jedem Feld über **Random**, **Custom** oder **Placeholder** und gehst zurück, um die Änderung zu übernehmen. Eigene öffentliche Ersatztexte speichert das Hauptprogramm lokal im Klartext. Bei Änderungen springt die Freigabe auf Beispieldaten zurück.

## Separates Testlabor

Das Lab startet ohne DLL. **Load DLL** fordert die Bibliothek an. Solange das Lab aus oder seine Zuordnung entfernt ist, wartet die App. Nach einer Aktivierung mit vorhandener Zuordnung lädt sie die DLL und zeigt die Vorschau für sieben fest eingebaute Beispiele. **Unload DLL** beendet sie. Die [App-Auswahl](../desktop/src/apps/main.rs) liest die installierten Programme aus Windows AppsFolder und bietet pro App einen eigenen Regelsatz. Im Lab wirken nur die Regeln des Eintrags **OopsieVeil Lab**. Nach **Load DLL** liest das Lab Änderungen etwa alle 500 ms ein. Es entlädt die DLL beim Entfernen der Zuordnung und lädt sie beim Wiederherstellen erneut, sofern der App-Schalter an ist. Mit **Cancel** oder **Unload DLL** beendest du die Anforderung. Ausgeschaltete Kategorien geben den synthetischen Ausgangswert frei. Bei ausgeschaltetem Lab oder nicht lesbaren Regeln bleiben die Ausgaben leer. Die App greift weder auf fremde Prozesse noch auf echte Eingaben anderer Anwendungen zu. Vor dem Laden und nach dem Entladen erscheint ein Strich. Ein Ladefehler wird im Kopfbereich angezeigt.

| Modus | Verhalten |
| --- | --- |
| Random | Standard. Ein Ersatz je Kategorie bleibt bis zum Neuwürfeln oder Neustart stabil. Die Zuordnung unterscheidet keine Einzelpersonen innerhalb einer Kategorie. |
| Placeholder | Zeigt einen festen Platzhalter wie `[EMAIL REDACTED]`. |
| Custom | Eingabefeld pro Kategorie. Nur erfundene Daten verwenden. Kein Speichern. |

Für E-Mail, IP, MAC und UUID sind eigene Texte bis 32 Zeichen und maximal 127 UTF-8-Bytes vorgesehen. Für Wallet und Passwort sind 1 bis 20 ASCII-Buchstaben, Ziffern oder Bindestriche zugelassen. Die DLL setzt den Namen in eine Demo-Markierung. Zufällige Wallet-Werte sind absichtlich ungültig. Leere und unzulässige Ersatzwerte sperren die Lab-Ausgabe für dieses Feld. Die Vorschau verändert keine Quelldaten.

## Vertrag und Grenzen

Nur Windows x64 MSVC, beide Artefakte aus demselben vertrauenswürdigen Build-Ordner. Die App lädt ausschließlich die benachbarte veil_runtime.dll. Keine DLL aus Downloads dazukopieren. Die ABI-Prüfung prüft Kompatibilität, keine Signatur. Windows lädt die Bibliothek bereits vor der Versionsabfrage. Das Betriebssystem weist eine inkompatible Architektur beim Laden ab.

Der optionale ABI-1-Export `veil_filter_v1` erhält einen `Request` und ein Byte mit den App-Regeln. Bit 7 aktiviert die Ersetzung. Bits 0 bis 6 stehen für Email, Password, IPv4, IPv6, Wallet, MAC und UUID. Die Vorgabe ist `0x7f` mit sieben ausgewählten Feldern und ausgeschalteter App. Nach dem ersten Einschalten gilt ohne Ausnahmen `0xff`. Das zusätzliche Zuordnungsbit in der lokalen Regeldatei wird vor dem DLL-Aufruf ausgewertet und gehört nicht zur ABI. Der bestehende Export `veil_render_v1` bleibt verfügbar. Die DLL verarbeitet genau einen Feldwert je Aufruf. Der Host erwartet eine Kategorie und die DLL prüft den Wert mit dem Rust-Detektor. Das Passwortfeld hat ein Schutzmerkmal. Unerwartete Kategorien und fehlerhafte Ausgaben sperren die Vorschau. Die Schnittstelle verwendet begrenzte UTF-8-Puffer ohne geteilten Heap. Es gibt keine Hintergrundthreads oder registrierten Rückrufe. Bei einem Wechsel auf eine inkompatible Schnittstelle ist ein neuer Export erforderlich.

## Tests reproduzieren

Die [Build-Anleitung](../README.md) beschreibt die nötigen Werkzeuge. Nach dem ersten Build lassen sich die Tests mit lokalem Cargo-Cache offline wiederholen. Die folgenden Zeilen sind Argumentlisten für Cargo. Der eigene Desktop-Workspace hält die CLI unabhängig von Rune. Das gemeinsame Zielverzeichnis platziert DLL und Host nebeneinander.

```text
test --offline --workspace
build --offline -p veil-runtime --target-dir target
test --offline --manifest-path desktop/Cargo.toml --target-dir target
build --offline --manifest-path desktop/Cargo.toml --target-dir target
```

Der Aufruf `target/debug/oopsieveil.exe --self-test` prüft die DLL mit allen 256 Regelwerten, einer absichtlichen Kollision und einer ungültigen E-Mail. Der zusätzliche Windows-Test für ein unsichtbares Fenster läuft mit `cargo test --locked --manifest-path desktop/Cargo.toml --target-dir target --bin oopsieveil hidden_window_affinity -- --ignored`.

Danach target/debug/veil-dummy.exe mit dem einzelnen Argument `--self-test` isoliert starten. Erwarteter Exitcode 0 nach Laden, 21 Kombinationen und Entladen. Bei fehlender DLL in einem separaten Testverzeichnis wird 1 erwartet. Für eine Bildprüfung separat die Rune-Argumente `--snap dummy.png` verwenden. Die Startansicht zeigt die deaktivierte DLL. Fehlende Offline-Abhängigkeiten und abweichende Toolchains dokumentieren.

## Ergebnis am 17.12.2026

Beide Debug-Builds liefen offline mit Rust 1.100.1 für Windows x64 MSVC. Die Desktop-Tests prüfen Start, Schalter, Suche, Größenwechsel, Aktualisierung und Speichern. Der UUID-Ersatz lautet nun `Test-ID-01` und bleibt unter der Grenze von 32 Zeichen.

- Mit benachbarter DLL bestand `--self-test` alle 21 Kombinationen, einschließlich Laden und Entladen. Der Test speichert außerdem für jede Kategorie eine einzelne Ausnahme in einem temporären Verzeichnis und prüft die sieben Ausgaben nach dem Einlesen. Ohne DLL lieferte derselbe Test erwartungsgemäß Exitcode 1.
- Headless-Tests des Hauptprogramms prüften die ausgeschaltete Vorgabe, das Aktivieren, die Feldauswahl und das Entfernen und Wiederherstellen der Zuordnungen. Der Selbsttest des separaten Labs prüft auch das Entladen und erneute Laden bei einer Zuordnungsänderung.
- Die Prüfung umfasst keine Aufnahme durch OBS, keine Bildschirmfreigabe und keine fremden Fenster.

![Das englische Testlabor mit drei Modi wartet auf die Aktivierung des Lab-Profils](media/lab-controls.png)

Die [HTML-Vorschau](../demos/index.html) ist unabhängig von der DLL.

## App-Symbol

Die [SVG-Datei](../desktop/assets/oopsieveil.svg) liefert das Symbol für die HTML-Demo und die native App. Das [Build-Skript](../desktop/build.rs) erzeugt acht Windows-Bitmaps von 16 bis 256 Pixeln und bindet sie als Icon-Gruppe 1 in die EXE ein. Rune verwendet diese Ressource für Fenster und Taskleiste. Die Kopfzeile behält das Symbol auch bei ausgeschalteter DLL.
