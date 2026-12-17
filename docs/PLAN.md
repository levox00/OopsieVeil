# Projektstand und Umsetzungsplan

[Zurück zur Übersicht](../README.md)

## Stand vom 17.12.2026

CLI, Browser-Demo und der Windows-Testhost verwenden synthetische Beispiele. Die Abnahmekriterien der weiteren Phasen beschreiben Entwicklungsziele.

## 1 · Entwurf und Rune — Revision geprüft

| Ergebnis | Stand |
| --- | --- |
| [Architektur](ARCHITECTURE.md) | Komponenten, Datenfluss, Zustände und Rücknahme beschrieben |
| [Bedrohungsmodell](THREAT_MODEL.md) | Risiken und zugehörige Negativtests erfasst |
| [Windows- und App-Matrix](SUPPORT_MATRIX.md) | Plattformquellen geprüft, keine Integration bestätigt |
| [Rune-Prüfbericht](RUNE_PIN.md) | Abstammung von `dev`, neun Patches und Windows-Debug-Build bestätigt |

## 2 · Erkennung und Maskierung — erster CLI-Prototyp

Die [CLI](../README.md) prüft synthetische Eingaben einschließlich geteilter UTF-8-Folgen. Die [Testübersicht](DUMMY.md) beschreibt die separate Windows-DLL.

### Verbleibende Schritte

1. Den Workspace um einen gemeinsamen Kern und versionierte Konfiguration erweitern.
2. Zwischenstände bei gleichzeitiger Verarbeitung und Abbrüchen testen.
3. Für IPv4/IPv6, MAC und UUID liegen erste Regeln vor. Windows-Pfade, lokale Namen, Telefon, adressähnliche Texte, Schlüssel und validierbare Wallet-Formate einzeln ergänzen. Fehlalarme und Erkennungslücken je Kategorie dokumentieren. Regeln für Literale und begrenzte Muster, Ausnahmen, Prioritäten und fünf Ersatzmodi testen.

**Abnahmekriterium**

Ganze Eingabe und alle Blockteilungen ergeben dieselbe Ausgabe. Kein sichtbarer Zwischenstand verrät einen synthetischen Treffer. Zufalls-, Fuzz- und Lasttests prüfen Unicode, Abbrüche, Parallelität und feste Speichergrenzen. Diagnoseartefakte bleiben frei von Originalwerten.

## 3 · Windows-Inventar — App-Katalog angebunden

Die App-Auswahl liest Windows AppsFolder im Hintergrund aus, gruppiert nach Shell-Kennung und lädt die Symbole in Blöcken. Ergänzende Quellen für Registry und laufende Prozesse sind offen. Mit Testinventaren beginnen. Danach nur gezielt die Quellen der Supportmatrix prüfen.

**Abnahmekriterium**

Doppelte Einträge werden nachvollziehbar zugeordnet. Gleichnamige Programme, fehlende Icons, veraltete PIDs und gesperrte Metadaten lösen keine fehlerhafte Aktivierung aus. Alle sieben Kategorien sind standardmäßig ausgewählt. Die Aktivierung eines externen Adapters erfordert eine eigene Integration.

## 4 · Unterstützte Sitzungen — DLL-Testhost geprüft

Zuerst einen synthetischen Ausgabestrom mit einem begrenzten Terminalmodus prüfen. Erst danach Codex CLI und Claude Code getrennt bewerten. Die [Dummy-Integration](DUMMY.md) ist als separater Test mit explizitem Laden angelegt. Der lokale Test bestätigt Laden, 21 Feld-Modus-Kombinationen und Entladen.

**Abnahmekriterium**

Status und Ausgabe stimmen bei Neuzeichnen, Zielwechsel, Rückstau, Verbindungsabbruch und Neustart überein. Ungeprüfte Modi melden keine aktive Abdeckung. Ausgehende Anfragen und externe Logs bleiben getrennt.

## 5 · Rune-Oberfläche und Profile — App-Auswahl und Testlabor vorhanden, Profile offen

Dashboard, Anwendungen, Regeln, Profile, Stream Check, Ereignisse und Einstellungen mit echten Kernzuständen verbinden. Streaming, Entwicklung, maximale lokale Privatsphäre und eigene Profile getrennt verwalten.

**Abnahmekriterium**

PNG, Elementbaum und Eingabeskript je Hauptansicht prüfen. Suche, Tastaturfokus, Schalter, Regeländerung und Profilwechsel einschließlich Rücknahme abdecken. Leere, ladende, teilweise aktive, aktive, fehlerhafte und nicht unterstützte Zustände vergleichen.

## 6 · Stream Check — offen

Checkliste und Grenzen dokumentieren. Eine Testansicht mit ausschließlich erfundenen Daten erstellen. Lokale Darstellung, OBS-Aufzeichnung und Empfängeransicht als getrennte Prüfungen behandeln.

**Abnahmekriterium**

Je Ergebnis sind Quelle, Modus und Prüfzeit bekannt. Manuelle und nicht durchgeführte Schritte bleiben erkennbar. Keine externe Übertragung als Teil der automatischen Tests.

## 7 · Lokale Release-Vorbereitung — offen

Reproduzierbaren Windows-Build, Migrations- und Rücknahmetests, Beispieldaten, Bedienungsanleitung, Testbericht und bekannte Grenzen vorbereiten.

**Abnahmekriterium**

Formatprüfung, Clippy mit Warnungen als Fehler, Workspace-Tests, Headless-Prüfungen und Release-Build bestehen für dieselbe Revision. Installations- und Deinstallationstest nur in einer geeigneten isolierten Testumgebung. Keine Schlüssel oder personenbezogenen Werte im Paket.
