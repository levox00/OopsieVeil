**[English](README.md) · Deutsch** · [Frühere README und Oberfläche](README.legacy.md)

<p align="center">
  <img src="desktop/assets/oopsieveil.svg" width="84" height="84" alt="">
</p>

# OopsieVeil

Die Windows-App stellt erkannte Felder aus einem selbst gewählten Fenster oder einer Textdatei in **OopsieVeil Share · Live** dar. Das Quellprogramm zeigt weiterhin die Originale. Für die Freigabe wählst du ausschließlich das Ausgabefenster. Die App überträgt selbst nichts an einen Konferenzdienst.

> [!IMPORTANT]
> Nur **OopsieVeil Share · Live** zeigt die gefilterten Felder der gewählten Quelle. Screenshots der ursprünglichen App und die Freigabe des gesamten Desktops können weiterhin Originalwerte zeigen.

[Windows-App bauen](#windows-app-bauen) · [Ersatz pro App wählen](#ersatz-pro-app-wählen) · [Browser-Demo](demos/index.html)

## Windows-Vorschau

Lade die [Vorschau für Windows x64](https://github.com/levox00/OopsieVeil/releases/tag/v0.1.0-preview.1) herunter. Wähle den Installer für dein Windows-Konto oder entpacke die portable ZIP vollständig und öffne `oopsieveil.exe`. Beide Downloads sind unsigniert. Die SHA-256-Prüfsummen stehen beim Release. Beende für Updates und Deinstallation das separate Testlabor und wähle **Settings → Quit app**.

Die Regler oben in der App-Liste öffnen **Settings**.

![Einstellungen bei geladener DLL](docs/media/settings.png)

| Schalter | Funktion |
| --- | --- |
| **Start with Windows** | Bei der Erstinstallation vorausgewählt und abwählbar. Die portable Ausgabe trägt sich nicht selbst ein. Schalte den Autostart vor dem Verschieben aus. |
| **Start minimized** | Beim Anmelden in die Taskleiste minimieren. Ein manueller Start öffnet das Hauptfenster. Quellen bleiben beim Neustart getrennt. |
| **Keep running on close** | Standardmäßig an. Wenn die DLL geladen ist, läuft der Benutzerprozess beim Schließen des Hauptfensters weiter. Eine aktive Freigabe bleibt geöffnet. Es gibt kein Tray-Symbol und keinen Systemdienst. Starte die App erneut, um die Steuerung wieder zu öffnen. Ohne geladene DLL beendet das Schließen die App. |
| **Auto-save settings** | Standardmäßig an. Bei ausgeschaltetem Schalter bleiben Profiländerungen temporär. Das erneute Einschalten speichert die aktuellen Änderungen einschließlich eigener Ersatztexte. Die globalen Schalter speichert die App immer in `settings-v1.json`. |
| **Runtime DLL** | Ausschalten trennt die Quelle und gibt die DLL der Haupt-App frei. Das Einschalten lädt sie für aktive verknüpfte Profile neu. Das separate Testlabor verwaltet seine eigene DLL. |

**Quit app** beendet den Prozess samt seinen Fenstern. Bei der Deinstallation bleiben die persönlichen Profile erhalten.

## Mit dem Windows-Editor ausprobieren

1. Öffne [Notepad.txt](demos/Notepad.txt) im Windows-Editor und speichere eine lokale Kopie. Verwende Testdaten.
2. Suche in OopsieVeil nach **Editor** oder **Notepad**. Alternativ gibt es **Other window** für Programme ohne Katalogeintrag. Schalte das Profil ein und öffne **…**. **Replace all** wählt alle Kategorien aus.
3. **Watch file** beobachtet die gewählte Datei. Du kannst sie auch auf die Schaltflächenzeile ziehen. Ändere die Beispieladresse im Editor und speichere. Im Modus **Random** ändert sich die Ersatzadresse im separaten Fenster. Die Beispiele im Profil dienen weiter als Vorschau.
4. Für sichtbare Inhalte ohne Speichern beende die Dateiquelle mit **Stop**. Klicke auf **Pick window** und wähle im [Windows-Dialog](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture) das Editorfenster aus. Verwende große Schrift und nur ein Fenster. Die Auswahl wird nicht anhand des Profils erzwungen.
5. Teile im Anruf nur **OopsieVeil Share · Live**. Prüfe mit Beispieldaten, was beim Empfänger erscheint. **Stop**, Schließen der Live-Ansicht und Änderungen an den aktiven Regeln beenden die Verbindung. Beim Neustart bleibt die Quelle getrennt.

![Quellen für den Editor](docs/media/editor-source.png)

[Beispielausgabe nach Laden der Testdatei](docs/media/live-output.png)

**Grenzen** Die Ausgabe enthält bis zu 64 unterschiedliche erkannte Felder. Fensterbilder, Dateipfade, Titel und der übrige Text werden nicht in die Ausgabe kopiert. Die [lokale Windows-Texterkennung](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine) kann Werte übersehen oder falsch lesen. Geschützte Fenster und fehlende OCR-Sprachen können die Erkennung verhindern. Die Quelle bleibt unverändert. **Watch file** verarbeitet eine lokale UTF-8-Datei bis 256 KiB mit der Endung `.txt`, `.md`, `.csv` oder `.log`.

**Ausnahmen** Nach **Allow originals** können ausgeschaltete Kategorien im Ausgabefenster als Original erscheinen. Diese Werte sind orange markiert. Eine Zeile mit Passwort-Hinweis bekommt höchstens einen synthetischen Testwert. Die App liest keine geschützten Passwortfelder aus. Beliebige Geheimnisse können wie ein anderes Feld aussehen. Keine echten Zugangsdaten für den Test verwenden.

## Ersatz pro App wählen

[Modusauswahl mit Beispielwert ansehen](docs/media/replacement-mode.png)

Öffne **…** beim gewünschten Profil und klicke in der Zeile **Email** rechts auf **Random ›** oder den aktuell eingestellten Modus. Der Schalter daneben bestimmt, ob die Kategorie ersetzt wird. Lass ihn zum Verbergen eingeschaltet. Prüfe **Sample output**. Zurück oder **Esc** übernimmt einen gültigen Wert automatisch.

| Modus | Wirkung |
| --- | --- |
| **Random** | Standard. Ein erkannter Wert behält während derselben Live-Verbindung seinen zufälligen Ersatz. |
| **Custom** | Ersetzt die Kategorie durch einen selbst gewählten öffentlichen Text. Für Passwort und Wallet gelten 1 bis 20 ASCII-Buchstaben, Ziffern oder Bindestriche und eine Demo-Markierung. Andere Texte dürfen höchstens 32 Zeichen und 127 UTF-8-Bytes lang sein. |
| **Placeholder** | Zeigt einen festen Hinweis wie `[EMAIL REDACTED]`. |

**Apply to all fields in this app** setzt Random oder Placeholder für alle sieben Kategorien dieses Profils und entfernt dessen bisherige eigene Ersatztexte. Die Schalter bleiben unverändert. **Discard** verwirft den Entwurf. Ungültige Eingaben werden beim Verlassen verworfen. Eine Änderung am verbundenen Profil beendet dessen Quelle. Wähle sie anschließend neu aus.

**No source** bedeutet, dass nur das Profil konfiguriert ist. **Pick window** verändert das ausgewählte Fenster nicht. Direkte Screenshots, Bildschirmfreigaben und Aufnahmen des Quellfensters können Originale enthalten. Gib ausschließlich **OopsieVeil Share · Live** frei. Dieses Fenster zeigt erkannte Felder und bildet die Quelloberfläche nicht ab.

Die Haupt-App speichert die Moduswahl und eigene Ersatztexte in `%LOCALAPPDATA%\OopsieVeil\modes-v1.json` im Klartext unter der gehashten Profilkennung. Verwende nur erfundene Werte. Eingelesene Originale werden nicht in dieser Datei gespeichert.

### Antigravity und Screenshots

Für die Antigravity App beschreibt [Google in den Einstellungen](https://antigravity.google/docs/settings/) unter **Account** die Option **Hide name and email**. Öffne die globalen Einstellungen mit **Strg + ,** und suche nach dem Namen des Schalters. Falls er vorhanden ist, kannst du damit die Anzeige von Name, E-Mail und Profilbild in der Begrüßung, den Einstellungen und im Feedback ausblenden. OopsieVeil zeigt dazu einen Hinweis im Profil. Es ändert und prüft diese Einstellung nicht. Andere Inhalte wie E-Mails in Dokumenten können sichtbar bleiben. Prüfe vor dem Teilen einen neuen Screenshot. Schon erstellte Aufnahmen bleiben unverändert.

## App-Auswahl

- Oben rechts pausierst du die Lichtwelle für die laufende Sitzung. Wenn Rune reduzierte Bewegung meldet, bleibt der Hintergrund von Beginn an ruhig. **Share view** und **Local view** verwenden immer eine statische Variante.
- **Search apps** durchsucht die Windows-Einträge. Das Fenster startet mit zwei Spalten und wechselt je nach Breite zwischen einer und vier Spalten.
- **Jede App ist vor der ersten Aktivierung ausgeschaltet**, auch das Lab. Mit einem Klick auf Symbol, Name, Karte oder Schalter aktivierst du nur diese App. Alle sieben Kategorien sind vorausgewählt. Beim Aus- und Wiedereinschalten bleiben eigene Ausnahmen erhalten.
- **Game?** markiert mögliche Spiele anhand von Namen, Windows-Kennung und dem [Verknüpfungsziel](https://learn.microsoft.com/en-us/windows/win32/properties/props-system-link-targetparsingpath). Diese Schätzung kann falsch sein. Auch unerkannte Spiele sind standardmäßig aus. OopsieVeil startet keine Spiele und lädt keine DLL in fremde Prozesse.
- Öffne mit **…** die Ansicht **What to replace**. Alle Kategorien sind zunächst eingeschaltet. Schalte eine Kategorie aus, um den ursprünglichen Beispielwert zu sehen. **Replace all** wählt alle Kategorien aus und lässt den App-Schalter unverändert.
- **Customized** zeigt nur geänderte Einträge. **Esc** führt zur Liste zurück oder löscht die Suche. Das Aktualisierungssymbol liest den Windows-Katalog erneut ein.

### DLL-Zuordnungen

- Unter **…** trennt **Remove DLL link** die Zuordnung für eine App. **Restore DLL link** stellt sie wieder her. Der App-Schalter und die Feldauswahl bleiben dabei erhalten. Ein aktivierter Eintrag mit **Unlinked** hat keine DLL-Ausgabe.
- **Bulk actions** (bei schmalem Fenster **Manage**) gilt für den gesamten geladenen Katalog, unabhängig von der Suche. **Enable all** lässt erkannte mögliche Spiele unverändert, bis du **Include possible games** auswählst. **Disable all** schaltet auch Spiele aus. Die Schalter ändern keine Zuordnungen.
- Unter **DLL links** wählst du **All**, **Enabled** oder **Disabled** nach dem App-Schalter. **Remove links** und **Restore links** bearbeiten die gewählte Gruppe. Wiederherstellen lässt ausgeschaltete Apps aus. Änderungen einer Gruppe werden gemeinsam gespeichert.
- Die Zuordnung steuert, ob OopsieVeil die lokale DLL für diese Vorschau verwenden darf. Sobald keine aktive Zuordnung mehr besteht, gibt die App die Bibliothek frei. Die gemeinsame Datei bleibt erhalten. Die DLL wird im eigenen Prozess geladen. Ein Profil startet keine Aufnahme.

Aktivierungen, Zuordnungen und Feldausnahmen werden in `%LOCALAPPDATA%\OopsieVeil\apps-v2.json` gespeichert. Fehlt diese Datei, übernimmt die App aus `apps-v1.json` nur die Feldauswahl. Der alte App-Schalter konnte auch automatisch aktiv sein. Die neue Datei entsteht bei der ersten Änderung. Die alte bleibt erhalten. Jeder Eintrag enthält einen BLAKE3-Hash der Windows-Kennung und einen Zahlenwert für die Schalter. Programme ohne Eintrag im Windows-Katalog, etwa manche portablen Anwendungen, können fehlen. Kann Windows kein Symbol liefern, erscheint der Anfangsbuchstabe.

![Sieben Regeln im englischen Windows-Fenster](docs/media/app-rules.png)

## Das separate Lab ausprobieren

1. Starte `oopsieveil.exe`, schalte **OopsieVeil Lab** ein und öffne **…**. **Replace all** aktiviert die sieben Kategorien und behält die gewählten Modi bei. Die DLL erzeugt je Sitzung stabile Ersatzwerte.
2. Öffne **Share view**. Wähle im Anruf nur das Fenster **OopsieVeil Share** aus. Prüfe in der Empfängeransicht mit Beispieldaten, welche Felder sichtbar sind. Orange bedeutet, dass der Originalwert freigegeben ist.
3. **Local view** zeigt die Ausgangswerte, wenn Windows den Ausschluss dieses Fensters aus unterstützten Aufnahmen bestätigt. Andernfalls erscheint auch hier nur die Freigabeansicht. Die Eingabe bleibt dann gesperrt.
4. Bearbeite bei Bedarf die lokalen Felder. Das Passwort bleibt ein festes Testbeispiel. **Apply to share** aktualisiert die Ausgabe. Bei Ausnahmen ist zusätzlich **Confirm originals** nötig. Geänderte Lab-Regeln setzen die Ausgabe auf Beispieldaten zurück. **Reset samples** verwirft auch die lokalen Eingaben.

Die Fenster zeigen die sieben Lab-Felder. Das Lab verwendet nur seine eigenen Eingaben. Eine Freigabe des gesamten Desktops kann andere Fenster, Hinweise oder Originale enthalten. [Windows-Aufnahmeschutz](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) gilt nur für unterstützte Aufnahmepfade. Keine echten Zugangsdaten eingeben.

![Ausgabefenster mit sieben Beispielwerten](docs/media/share-view.png)

## Schnell ausprobieren

| Einstieg | Was du ausprobieren kannst |
| --- | --- |
| [Browser-Demo](demos/index.html) | Lade das Repository herunter und öffne `demos/index.html` lokal. Teste Formulare, Benachrichtigungen und Freitext. Links bleibt der Ausgangstext sichtbar. Die Seite startet auf Englisch. Wähle oben **Deutsch**, um die Sprache zu wechseln. Die Seite arbeitet mit eigenen JavaScript-Regeln. |
| [Windows-Testlabor](docs/DUMMY.md) | Lade die mitgelieferte Rust-DLL per Klick. Wechsle zwischen den Modi Random, Custom und Placeholder für E-Mail, Passwort, IPv4, IPv6, Wallet, MAC und UUID. |
| [Rust-CLI](crates/cli/src/main.rs) | Prüfe, wie ein in mehrere Blöcke aufgeteilter Text beim Zusammenfügen maskiert wird. Die Demo nimmt ausschließlich eingebaute Beispiele an. |

## Grafik

Die Windows-App rendert mit Rune und der nativen WebGPU-Implementierung `wgpu` über DirectX 12. Der [WGSL-Shader](desktop/src/veil.wgsl) zeichnet die Lichtbänder im Kopfbereich. Die [gemeinsame Darstellung](desktop/src/visual.rs) enthält die Farbtöne, Feldsymbole und einen einfachen Verlauf für den Fall, dass Rune keine eigenen Shader ausführen kann. Alle Bedienelemente bleiben unabhängig von der Animation.

## Windows-App bauen

Getestet mit Rust 1.100.1 für Windows x64 MSVC, Visual Studio C++ Build Tools und Windows SDK. Für den ersten Desktop-Build braucht Cargo Zugriff auf GitHub und crates.io. Der Haupt-Workspace verwendet ausschließlich lokale Crates. Der [separate Desktop-Workspace](desktop/Cargo.toml) bindet Rune über einen [festen Commit](docs/RUNE_PIN.md) ein.

Im Projektverzeichnis in PowerShell ausführen.

```powershell
cargo build --locked -p veil-runtime --target-dir target
cargo build --locked --manifest-path desktop/Cargo.toml --target-dir target
.\target\debug\oopsieveil.exe
```

Für den separaten DLL-Test starte zusätzlich `target/debug/veil-dummy.exe`. Schalte in der App-Auswahl **OopsieVeil Lab** ein und wähle im Lab **Load DLL**. Das Lab liest die Regeln bei geladener DLL etwa zweimal pro Sekunde neu. Seine Ersatzwerte und Modi gelten nur für die Sitzung. **Unload DLL** beendet die Vorschau.

Beide EXE-Dateien und `veil_runtime.dll` gehören in denselben vertrauenswürdigen Build-Ordner. Lade keine fremden DLLs dazu. Bei einem Ladefehler prüfe zuerst, ob beide Builds dasselbe Zielverzeichnis verwenden.

## CLI und Tests

```powershell
cargo run --locked --offline -- demo
cargo test --locked --workspace
cargo test --locked --manifest-path desktop/Cargo.toml --target-dir target
.\target\debug\oopsieveil.exe --self-test
.\target\debug\veil-dummy.exe --self-test
$LASTEXITCODE
```

Die Selbsttests benötigen die beiden Windows-Builds von oben. Sie laufen ohne Fenster und liefern bei Erfolg `0`. Die CLI und die Windows-Oberfläche verwenden Englisch. Die Namen installierter Programme und Windows-Dialoge folgen den Systemeinstellungen. Die CLI zeigt unter anderem diese Ausgabe.

```text
Contact [EMAIL REDACTED] complete
IPv4 [IPV4 REDACTED]
IPv6 [IPV6 REDACTED]
MAC [MAC REDACTED]
UUID [UUID REDACTED]
Control · Test message.
```

### Geprüfter Stand vom 17.12.2026

- 15 Rust-Tests im Hauptprojekt und 26 reguläre Tests im Desktop-Workspace bestanden. Formatprüfung und Clippy mit Warnungen als Fehler bestanden in beiden Workspaces.
- Der DLL-Selbsttest bestand alle 21 Kombinationen. Der Selbsttest der Haupt-App prüft auch eine Dateiquelle mit Speichern, Änderung und Entfernen. Mit `target/debug/oopsieveil.exe --ocr-self-test docs/media/live-output.png` lässt sich die lokale Erkennung und Ersetzung einer IPv4-Adresse in einem Testbild prüfen. Dieser Test öffnet keinen Aufnahmedialog. Ohne DLL meldete der Testhost den erwarteten Fehler.
- Headless-Tests prüften das App-Symbol, den Wechsel der Modi und die Ersatzwerte im Rune-Elementbaum. Chromium meldete 35 von 35 bestandenen Regeltests für die HTML-Demo.

### Grenzen

Die Rust-Textvorschau puffert das letzte Wort bis zum Trennzeichen oder Eingabeende. Ungültiges UTF-8 und Wörter über 320 Byte ersetzt sie vollständig. Die Regeln können harmlose Werte verdecken oder Adressen in URLs übersehen. Wallet-Erkennung prüft das EVM-Format mit 40 Hex-Zeichen, keine Prüfsumme. Beliebige Passwörter ohne passenden Feldhinweis werden nicht zuverlässig erkannt. Terminal-Steuerfolgen, Aufnahmesoftware und externe Anfragen sind außerhalb des Testumfangs.

## Weiterführende Dokumentation

[Bedienung und DLL-Vertrag](docs/DUMMY.md) · [Architektur](docs/ARCHITECTURE.md) · [Bedrohungsmodell](docs/THREAT_MODEL.md) · [Unterstützte Oberflächen](docs/SUPPORT_MATRIX.md) · [Projektplan](docs/PLAN.md)
