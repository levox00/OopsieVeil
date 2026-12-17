# Architekturentwurf

[Übersicht](../README.md) · [Bedrohungsmodell](THREAT_MODEL.md) · [Supportmatrix](SUPPORT_MATRIX.md)

## Quellen außerhalb des Labs

Die App-Liste wählt einen Regelsatz. Erst eine separate Auswahl verbindet diesen Regelsatz mit einer Quelle. Bei einer Fensterquelle übergibt der [Windows-Dialog](../desktop/src/apps/capture.rs) genau ein Capture-Objekt. Der Hintergrundthread liest daraus Bilder und erhält von der Windows-Texterkennung einzelne Zeilen. Bei einer Dateiquelle prüft er stattdessen alle 450 ms die ausgewählte Textdatei.

[fields.rs](../desktop/src/apps/fields.rs) prüft einzelne Werte, verwirft freie Textabschnitte und ruft die DLL auf. Zeilen mit Passwort-Hinweis liefern höchstens ein synthetisches Beispiel. Originale anderer Kategorien können nach **Allow originals** sichtbar sein. Die Erkennung kann Werte übersehen oder verwechseln.

[Das Live-Fenster](../desktop/src/apps/live.rs) erhält nur das Ergebnis und feste Statusmeldungen. Die App speichert weder Quelltexte noch Aufnahmen oder die Quellenauswahl in der Regeldatei. Bei Stopp verwirft der Ausgabekanal auch verspätete Ergebnisse. Eine laufende OCR-Abfrage kann noch zu Ende laufen.

## Zwei Ansichten im Windows-Lab

[share.rs](../desktop/src/apps/share.rs) trennt die Eingabefelder im lokalen Fenster von der Ausgabe für die Freigabe. Die DLL bekommt einen Wert, seine Kategorie, einen Sitzungsschlüssel für die Auswahl der Ersatzwerte und die Regeln. Das Freigabefenster erhält nur den vollständigen geprüften Ausgabesatz. Ausnahmen können Originale enthalten. Ein Wechsel der Regeln verwirft den freigegebenen Satz und lädt Beispiele. Die lokale Ansicht prüft den Windows-Schutz am eigenen Fenster. Bei fehlender Bestätigung verwendet sie dieselbe Ausgabe wie die Freigabe.

## Komponenten

Die erste Ausbaustufe arbeitet lokal in einem Prozess. Die Pfeile zeigen, welche Komponente eine andere aufruft. Die Namen stehen für geplante Rust-Crates mit dem Präfix `oopsieveil-`.

```text
app (Rune) ──┐
             ├──► core ──┬──► config        Profile, Version, Validierung
cli ─────────┘           ├──► windows       Inventar und lokale Symbole
                         ├──► integrations Sitzungen und Zustandsmeldungen
                         └──► redact ──► detect
                              Ausgabe    Kandidaten und validierte Bereiche

tests ──► öffentliche Schnittstellen von CLI, Kern und Adaptern
```

`core` entscheidet über Profil, Geltungsbereich und Status. Die Rune-View liest eine Momentaufnahme. Fensterereignisse lösen Anfragen aus, ein Klick kann keinen erfolgreichen Schutz melden. Der Windows-Katalog wird im Hintergrund eingelesen. Für die lokale Ansicht prüft die App den Aufnahmeschutz zusätzlich beim Zeichnen. Die CLI braucht weder eine DLL noch einen Dienst oder Netzwerkzugang. Die separate [Rune-Dummy-App](DUMMY.md) lädt eine lokale Test-DLL und verarbeitet sieben feste Testwerte synchron. Eine spätere Erweiterung setzt eine dokumentierte Schnittstelle und eigene Abnahmetests voraus.

## Datenfluss einer Sitzung

```text
Testdaten oder freigegebene lokale Ausgabe
        │
        ▼
Adapter ──► begrenzte Warteschlange ──► Decoder je Sitzung
                                             │
geprüftes Profil ────────────────────► Erkennung + Regelwahl
                                             │
                                     zurückgehaltener Rest
                                             │
                                             ▼
                                     Ersetzen und Freigabe ──► lokale Anzeige
                                             │
                                             └──► Zähler ohne Originaltext

Nicht erfasst: Anfragen an Anbieter, App-Protokolle, fremde Fenster, Aufnahmeziel
```

1. **Eingrenzen.** Die Vorschau akzeptiert zunächst nur Testdaten. Ein späterer Adapter trennt Sitzungen und Kanäle. Alle Puffer haben feste Grenzen. Bei Überlast blockiert die Zufuhr oder die Ausgabe pausiert mit einer Warnung.
2. **Dekodieren.** Unvollständige UTF-8-Folgen, Erkennungspräfixe und unterstützte Terminalzustände bleiben im jeweiligen Decoder. Bei unbehandelten Steuerfolgen keine unveränderte Ausgabe freigeben. Der Status verliert die aktive Abdeckung.
3. **Entscheiden.** Nur aktivierte Regeln für die App anwenden. Validator, Mindestkonfidenz und regelspezifische Ausnahmen prüfen. Bei Überlappungen den gesamten sensiblen Bereich abdecken. Priorität und stabile Regel-ID entscheiden die Darstellung. Für Schlüssel und Wallets hat ein eindeutig ungültiger Platzhalter Vorrang.
4. **Freigeben.** Nur endgültig entschiedene Zeichen ausgeben. Die maximale Trefferbreite bestimmt den nötigen Rückhalt. Unbegrenzte Regeln im Streaming ablehnen. Bei normalem Ende den Rest validieren, bei Abbruch den unklaren Rest verwerfen. Ein Wechsel des Profils darf ihn nie ungeprüft freigeben.
5. **Beobachten.** Ereignisse enthalten höchstens Kategorie, opake App-ID, Zeit, Anzahl und Status. Keine Rohdaten, Dateipfade oder Ausschnitte in Fehlertexten. Zufällige Aliase bleiben sitzungsgebunden. Selbst gewählte öffentliche Ersatztexte und Modi speichert die Haupt-App separat in `modes-v1.json`. Der [Moduseditor](../desktop/src/apps/modes.rs) prüft Zeichen und Länge vor dem Speichern. Quellwerte gehören nicht in dieses Profil.

**Beispiel für die Abnahme.** Auf `Kontakt ada@` folgt `example.invalid fertig`. Vor dem zweiten Block darf kein Teil der Adresse sichtbar sein. Die kombinierte Ausgabe muss `Kontakt [EMAIL REDACTED] fertig` ergeben. Der gleiche Test läuft an jeder Byte-Grenze und mit zwei parallelen Sitzungen.

## Zustände und Übergänge

| Dimension | Bedeutung |
| --- | --- |
| Discovered | Inventar kennt eine App. Paket- und App-ID oder ein eindeutiges lokales Ziel bestimmen die Zuordnung. Name, Herausgeber und PID allein reichen nicht. |
| Supported / Unsupported | Die Matrix enthält einen bestandenen Test für Version, Adapter und Modus oder es fehlt eine belastbare Abdeckung. |
| Enabled | Das aktive Profil fordert die Integration an. Neue lokale Regelsätze verbergen standardmäßig alle Kategorien. Das stellt keine Verbindung zu einer Anwendung her. |
| Needs restart | Die Freigabe gilt erst für eine neue Sitzung. Keine automatische Schließung fremder Anwendungen. |
| Active | Globaler Modus und Profil sind eingeschaltet, die Kombination ist getestet und die passende Sitzung bestätigt die vollständige vereinbarte Abdeckung. |
| Partial / Error | Ein Teilbereich fehlt oder die Integration ist ausgefallen. Grund und betroffene Oberfläche anzeigen. Kein grüner Schutzstatus. |

Die Anzeige nennt immer die konkrete Oberfläche. Ohne aktuelle Bestätigung verfällt `Active`, auch bei Prozessende, Moduswechsel oder veralteter Profilgeneration. Das Dashboard zählt nur Anwendungen mit bestätigter Abdeckung aller angeforderten Oberflächen als vollständig aktiv.

## Profile und Rücknahme

Konfiguration zunächst separat laden, Schema und Grenzen prüfen und größere Änderungen als Differenz darstellen. Nach Bestätigung die neue Generation atomar übernehmen. Bei Fehlern die letzte gültige Konfiguration behalten. Verspätete Erfolgsmeldungen alter Generationen ignorieren. Beim Ausschalten Sitzungen beenden, Puffer verwerfen und Status zurücksetzen. Exporte enthalten weder lokale Identitäten noch vertrauliche Literale.
