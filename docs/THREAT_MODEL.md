# Bedrohungsmodell

[Übersicht](../README.md) · [Datenfluss](ARCHITECTURE.md) · [Abdeckung](SUPPORT_MATRIX.md)

## Ziel und Grenzen

Eine Person teilt eine Bildschirmansicht. Ein einziger sichtbarer Frame kann persönliche Daten, interne Pfade oder Zugangsdaten offenlegen. Empfänger können Aufnahmen dauerhaft speichern. Eine spätere Korrektur nimmt bereits sichtbare Daten nicht zurück.

Zu schützen sind Originaltexte, lokale Identitäten, Geheimnisse, Zwischenablage, Sitzungszuordnungen und private Regeln. Auch die Richtigkeit der Statusanzeige ist schützenswert. Eine unzutreffende Freigabe kann dazu führen, dass jemand vertrauliche Inhalte zeigt.

Die Vertrauensgrenze liegt zwischen externen Eingaben und dem lokalen Kern, zwischen dem Kern und der Anzeige sowie zwischen Anzeige und Aufnahmeziel. App-Metadaten, Terminaldaten und importierte Profile gelten als ungeprüft. Nur der konkrete, getestete Ausgabepfad gehört zum Schutzumfang. Ein kompromittiertes Betriebssystem, absichtliche Datenausleitung und die Identität gegenüber entfernten Diensten liegen außerhalb dieses Modells.

## Risiken und geplante Prüfungen

| Offenlegungsweg | Geplante Gegenmaßnahme | Negativtest und verbleibendes Risiko |
| --- | --- | --- |
| Ein Präfix wird vor dem vollständigen Treffer sichtbar | Unentschiedene Zeichen zurückhalten und pro Sitzung dekodieren | Jeden Zwischenstand bei allen Blockteilungen prüfen. Unbekannte Formate können unerkannt bleiben. |
| ANSI, Cursorbewegung oder Fortschrittsanzeige setzt Text neu zusammen | Nur geprüfte Modi freigeben, sonst Ausgabe anhalten und Status ändern | Geteilte Steuerfolge, Zeilenrücklauf und alternativen Bildschirm simulieren. Fremder Scrollback bleibt außerhalb. |
| Adresse oder Token erscheint im Fehlerbericht | Ausschließlich typisierte Metadaten an Diagnosen weitergeben | Synthetischen Marker durch Fehler-, Abbruch- und Migrationspfade schicken. Logs, Ereignisse und Artefakte durchsuchen. Externe Speicherabbilder bleiben ein Risiko. |
| Vorschau, Elementbaum oder Accessibility-Text enthält Originalwerte | Testdaten für Vorschau und Aufnahmen, maskierte Beschriftungen, opake Schlüssel | Sichtbare Ausgabe und semantischen Baum getrennt prüfen. Andere UI-Oberflächen bleiben unkontrolliert. |
| Importierte Regeln erschöpfen Ressourcen oder ersetzen zu viel | Größen-, Laufzeit- und Treffergrenzen, validierte Ausnahmen, Vorschau vor Übernahme | Übergroße Muster, Überschneidungen und ungültige Profile ablehnen. Ähnliche harmlose Werte können weiterhin betroffen sein. |
| Teilmaskierung oder Alias verrät einen Schlüssel | Für sensible Schlüssel und Wallets ausschließlich ungültige Platzhalter, keine persistente Zuordnung | Alle Ersatzmodi und benutzerdefinierte Ausnahmen prüfen. Wiederkehrende Aliase erlauben Korrelation innerhalb einer Sitzung. |
| Ein App-Eintrag erhält den Status eines früheren Prozesses | Identität, Sitzung, Version und Profilgeneration binden | PID erneut vergeben, Bestätigung verzögern, Profil wechseln und Sitzung beenden. Zwischen Ausfall und Erkennung bleibt ein Zeitfenster. |
| Aufnahme enthält Titel, Benachrichtigung, Taskleiste oder zweites Fenster | Aufnahmequelle minimieren und Empfängeransicht mit Testdaten prüfen | Fensterwechsel und Pop-up in einer Probeaufnahme nachstellen. Ein späterer Quellenwechsel entwertet den Test. |
| Maskierte Anzeige wird mit bereinigter Übertragung verwechselt | Lokale Ausgabe, ausgehende Anfrage und gespeicherte Daten getrennt kennzeichnen | Testadapter zeigt Maskierung, während eine synthetische Eingabe unverändert bleibt. Keine stillen Änderungen an Befehlen. |
| Zwischenablage wird vor dem Filter gelesen oder später überschrieben | Standardmäßig aus, getrennte Zustimmung und Wiederherstellung nur bei unverändertem Zustand | Während der Wiederherstellung einen neueren Eintrag simulieren. Verlauf und Synchronisierung können vorherige Kopien enthalten. |

## Verhalten bei Unsicherheit

Unklassifizierte Ausgabe zurückhalten, die betroffene Oberfläche nennen und die aktive Anzeige zurücknehmen. Vor dem Fortsetzen der Übertragung die Quelle ausblenden und mit synthetischen Daten neu prüfen. Der Schutz fremder Fenster lässt sich aus einem erfolgreichen lokalen Texttest nicht ableiten.

Keine echten Zugangsdaten in Tests, Bildschirmfotos oder Beispielkonfigurationen verwenden. Eine fehlende Erkennung, sichtbare Zwischenwerte, Originaltexte in Diagnoseartefakten oder ein falscher Aktivstatus sperren die Freigabe des betroffenen Modus.
