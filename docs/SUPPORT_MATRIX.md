# Windows und Anwendungen

[Übersicht](../README.md) · [Architektur](ARCHITECTURE.md) · [Risiken](THREAT_MODEL.md)

**Zielplattform** ist zunächst Windows 11 x64, MSVC, Standardbenutzer. Die lokalen Debug-Tests decken den eigenen Testhost, die Dateiquelle und OCR mit synthetischen Eingabebildern ab. Es gibt keine Freigabe für eine bestimmte Windows-Version, Drittanwendung oder Aufnahmemethode. ARM64, andere Betriebssysteme und privilegierte Dienste gehören nicht zum ersten Testumfang.

## Freigegebener lokaler Testhost

Die englische App-Auswahl verwendet die lokale DLL für die Vorschau. OopsieVeil Lab übernimmt seine eigenen gespeicherten Regeln nach **Load DLL**. Beide Programme erwarten ABI 1 mit dem Export `veil_filter_v1` aus demselben Build. Der Windows-Katalog liefert die App-Namen und Icons. Eine Katalogkarte ist ein Profil. Die eigentliche Quelle wird ausdrücklich ausgewählt. [Testbericht](DUMMY.md).

## Quellen für echte Programme

| Quelle | Arbeitsweise | Grenze |
| --- | --- | --- |
| Pick window | [Windows Graphics Capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture) mit Systemauswahl, lokaler Windows-OCR und DLL | Die Wahl des richtigen Fensters liegt beim Nutzer. Erkennung hängt von Schrift, Sprache und Aufnahmeunterstützung ab. Keine Aussage über beliebige Anwendungen. |
| Watch file | Eine vom Nutzer gewählte lokale Textdatei nach jedem Speichern lesen und erkannte Felder verarbeiten | Keine ungespeicherten Änderungen. UTF-8, max. 256 KiB. Beim Entfernen der Datei wird die Ausgabe geleert. |
| Other window | Profil für ein frei ausgewähltes Programm, auch ohne AppsFolder-Eintrag | Kein automatischer Abgleich mit dem Prozess der Quelle. |

Die Ausgabe enthält strukturierte Felder. Es gibt keine vollständige Kopie des Fensters und keine Änderung der fremden Oberfläche. Im isolierten Test waren weder eine interaktive Windows-Fensterauswahl noch die Übertragung an einen Konferenzclient enthalten.

## Bildschirmfreigabe im Lab

Die Fenster **OopsieVeil Share** und **OopsieVeil Local** gehören zur App-Auswahl. Der isolierte Test eines unsichtbaren eigenen Windows-Fensters bestätigte das Setzen, Abfragen und Zurücksetzen von [WDA_EXCLUDEFROMCAPTURE](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity). Der Headless-Test der App prüfte den Rückfall auf Ersatzwerte. Eine echte Aufnahme durch einen Konferenzclient sowie die Eingabe in einem sichtbaren geschützten Fenster stehen aus.

## Machbarkeit nach Microsoft-Dokumentation

Die Links beschreiben Plattformfunktionen. Jede Zeile benennt eine noch offene lokale Prüfung.

| Aufgabe | Möglicher Weg | Grenze und Test |
| --- | --- | --- |
| Startmenü | [Known Folders](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid) für persönliche und gemeinsame Programme, [IShellLinkW](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ishelllinkw) für lokale Verknüpfungen | Ziel lesen, keine Verknüpfung starten. Beschädigte und entfernte Ziele überspringen, keine Netzwerkauflösung. |
| Installierte Programme | [Uninstall-Metadaten](https://learn.microsoft.com/en-us/windows/win32/msi/uninstall-registry-key) für Anzeigename, Version und Herausgeber | Fehlende Einträge und doppelte Registry-Ansichten erwarten. Befehlsfelder nie ausführen. |
| Laufende Programme | [Prozess-Snapshot](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-createtoolhelp32snapshot) und [QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew) mit minimalem Abfragerecht | Zugriff verweigert, Prozessende und wiederverwendete PID simulieren. Keine Hochstufung. |
| Paket-Apps | [FindPackagesForUser](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager.findpackagesforuser?view=winrt-28000) für den aktuellen Nutzer | Berechtigung und Verpackungsmodell prüfen. Pakete können mehrere Apps oder nur Infrastruktur enthalten. |
| Symbole | [SHGetFileInfoW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shgetfileinfow) im Hintergrund für lokale Ziele | Fehlende Symbole durch neutrales Icon ersetzen, Handles freigeben. Langsame Quellen dürfen die Oberfläche nicht blockieren. |
| Terminal | [ConPTY](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session) für eine eigens gestartete, ausdrücklich ausgewählte Sitzung | Ein- und Ausgabe getrennt bedienen. Stau, Abbruch, VT-Steuerfolgen und Rückstau beim Schließen testen. Keine Übernahme offener Terminals. |
| Eigene Fenster | [SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) mit `WDA_EXCLUDEFROMCAPTURE` | Nur eigene Fenster der obersten Ebene. Ergebnis und tatsächliche Aufnahme getrennt prüfen. Keine Garantie für beliebige Recorder oder Kameras. |
| Zwischenablage | [AddClipboardFormatListener](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-addclipboardformatlistener) meldet Änderungen | Eine Benachrichtigung verhindert keine vorherige Lektüre. Bis zu einem geprüften Zustimmungs- und Wiederherstellungskonzept ausgeschaltet lassen. |
| Lokaler Dienstkanal | Falls nötig [Named Pipes mit expliziter ACL](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) | Zunächst kein IPC. Später Fremdnutzer, Remote-Zugriffe und falsche Sitzungen abweisen und die Gegenstelle authentifizieren. |

## Nachweis pro Oberfläche

Nur die eigenen synthetischen Testfälle sind geprüft. Für externe Programme ist kein Schutz aktiv. Ein Fund bei der App-Suche ändert daran nichts.

| Anwendung oder Oberfläche | Engster geplanter Umfang | Fehlender Nachweis und ausgeschlossene Bereiche |
| --- | --- | --- |
| OopsieVeil-Vorschau | CLI-Demo und [Testhost](DUMMY.md) mit synthetischen Daten geprüft | 21 DLL-Kombinationen und zwei Elementbäume geprüft. Keine Aussage über fremde Apps oder Aufnahmen. |
| Codex CLI | Nur sichtbarer Ausgabestrom einer neuen Testsitzung | Version und Modus einzeln testen, einschließlich Fortschrittsanzeige und Neuzeichnen. Ausgehende Anfragen, Verlauf und Cache bleiben separat. |
| Claude Code | Separat geprüfte neue Testsitzung | Geteilte Treffer, Unicode, ANSI und alternativen Bildschirm prüfen. Keine Übertragung eines Codex-Testergebnisses. |
| Windows Terminal und andere Konsolen | Anleitung zur Auswahl der Aufnahmequelle | Andere Tabs, Titel, Scrollback und bestehende Sitzungen bleiben außerhalb des Adapters. |
| Browser, IDEs, Messenger, Spiele | Allenfalls Inventareintrag | Keine bestätigte Integration. Adresszeile, Downloads, Profile, Tabs und Benachrichtigungen manuell prüfen. |
| OBS Studio | Manuelle Probeaufnahme einer ausgewählten Quelle | Datei lokal wiedergeben. Fenster- und Bildschirmaufnahme getrennt testen, einschließlich Pop-ups und Quellenwechsel. |
| Bildschirmfreigabe | Manuelle Prüfung der Empfängeransicht mit Testdaten | Lokale Vorschau reicht nicht aus. Ohne bestätigte Gegenprüfung Status „ungeprüft“ beibehalten. |

Für jede spätere Freigabe Windows-Build, App-Version, Adapterversion, Oberfläche, Modus, Testfall, Ergebnis und Datum erfassen. Änderungen an diesen Merkmalen entwerten den bisherigen Laufzeitnachweis. Ein manueller Haken im Stream Check bestätigt ausschließlich den jeweiligen Prüfschritt.
