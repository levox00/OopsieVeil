# Rune für OopsieVeil

[Übersicht](../README.md) · [Umsetzungsplan](PLAN.md)

## Versionsentscheidung

Für den Windows-Build ist der [Commit `f283329b6dccddb8ba5f14e410a44761e273191f`](https://github.com/anomalyco/rune/commit/f283329b6dccddb8ba5f14e410a44761e273191f) von `https://github.com/anomalyco/rune` festgehalten. Der separate [Desktop-Workspace](../desktop/Cargo.toml) setzt diesen Pin und neun Patches. Cargo hat Rune und alle neun Patches im [Desktop-Lockfile](../desktop/Cargo.lock) auf dieselbe Git-Revision aufgelöst.

Der lokale Cargo-Cache enthält zwei Checkouts. Der ausgewählte Commit enthält den anderen (`7e158f0a5db3a7845d274c82d29d51c23104c0e1`) in seiner ersten Elternlinie und eine Windows-Korrektur zur Auswahl des DXGI-Adapters. Er ist damit der besser belegte Ausgangspunkt für Windows. Daraus folgt keine Aussage über den neuesten Stand des Remote-Branches.

## Revisionsprüfung

- Die lokale Git-Datenbank nennt in `FETCH_HEAD` das erwartete GitHub-Repository und die vollständige ID. Der lokale Verweis `refs/commit/…` belegt den Abruf per ID. Ein Remote-Verweis für `dev` fehlt.
- Commit-, Tree- und Blob-IDs wurden aus den Git-Objekten nachgerechnet. 13 relevante Dateien stimmten nach Normalisierung der Zeilenenden mit dem Checkout überein. Das prüft den Inhalt, keine Signatur oder Branch-Mitgliedschaft.
- Am 17.12.2026 zeigte die GitHub-API für `refs/heads/dev` auf `b55725f91c408743a08299806347020d7a8a8c9e`. Im [Vergleich der beiden Commits](https://github.com/anomalyco/rune/compare/f283329b6dccddb8ba5f14e410a44761e273191f...b55725f91c408743a08299806347020d7a8a8c9e) meldete GitHub den gewählten Pin als gemeinsamen Vorfahren, 3446 Commits voraus und 0 zurück. Damit ist der Pin als Teil der Historie von `dev` bestätigt.

## Nur für diese Revision

| Quelle | Konsequenz für den Desktop-Workspace |
| --- | --- |
| [Toolchain](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/rust-toolchain.toml) | Rust `1.99.1` mit `clippy` und `rustfmt`. Upstream nennt zusätzlich `wasm32-unknown-unknown`. Das geplante Desktop-Ziel ist `x86_64-pc-windows-msvc` mit Visual Studio C++ Build Tools. |
| [Workspace](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/Cargo.toml) und [Einstieg](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/README.md) | Edition 2024. `rune` als Git-Abhängigkeit, gegebenenfalls `rune-kit` aus derselben Quelle. Durchgängig exakt dieselbe URL und vollständige `rev` verwenden. |
| [Abhängigkeiten](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/crates/rune/README.md#depending-on-rune) | Die neun Patches gehören in `[patch.crates-io]` des Workspace-Roots. Die lokalen `vendor/`-Pfade aus Rune dort durch dieselbe Git-URL und Revision ersetzen. |

Die Namen stimmen in beiden Anleitungen und im Manifest überein.

| Bereich | Vollständige Patch-Liste für den Bereich |
| --- | --- |
| Fenster | `winit`, `sctk-adwaita` |
| Text | `parley_engine` |
| GPU | `wgpu-hal`, `naga` |
| Barrierefreiheit | `accesskit_windows`, `accesskit_macos`, `accesskit_atspi_common`, `accesskit_unix` |

Die [bewegliche README](https://github.com/anomalyco/rune#add-it) beschreibt inzwischen einen Stand ohne diese Patches. Diese Angabe gilt nicht für den hier geprüften Quellbaum. Bei einem Wechsel zuerst dessen Manifest und Anleitungen erneut vergleichen. Im aktualisierten Lockfile und mit `cargo tree -d` auf gemischte Rune-Quellen prüfen.

## Einstieg und Abnahme

Das [Hello-Beispiel](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/examples/hello/src/main.rs) bindet den Zustand über `AppSpec::new` und `rune::run` an die View. Der Switch hat einen stabilen Schlüssel, Rolle, Namen, Fokus und den Zustand `checked`. Der Test sendet Eingaben an die `Runtime` und prüft Zustand und Darstellung. Die [Architektur](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/ARCHITECTURE.md) trennt Frame-Verarbeitung und Hintergrundarbeit. Die [Galerie](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/examples/kit-gallery/src/lib.rs) und das [Kit](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/crates/rune-kit/README.md) zeigen Komponenten mit semantischen Farbtokens.

Die folgenden Schritte beschreiben einen optionalen Referenztest für das Hello-Beispiel. Der projektspezifische Testablauf steht im [Windows-Testlabor](DUMMY.md). Der [Beispielindex](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/examples/README.md) beschreibt die Headless-Werkzeuge für Debug-Builds. Release-Builds brauchen dafür das Feature `tooling`. Keinen Fenstermodus starten.

1. Im Debug-Build `--snap hello.png --scene on` und separat `--tree tree.json --settle` mit derselben Szene verwenden. PNG, Rolle, Beschriftung und eingeschalteten Zustand prüfen.
2. In einer frischen Standardszene per `--script` den Schlüssel `switch` antippen. Das [Skriptformat](https://github.com/anomalyco/rune/blob/f283329b6dccddb8ba5f14e410a44761e273191f/examples/settings/scripts/demo.json) verwendet zeitgesteuerte Ereignisse. Vorher und nachher `checked` sowie die sichtbare Position vergleichen.
3. Für eigene Views zusätzlich Tastaturinteraktionen prüfen. Synthetische Daten für Bilder und Elementbäume verwenden.

Im untersuchten rustup-Verzeichnis war keine separate Installation von `1.99.1` erkennbar. Für die lokalen Prüfungen wurde die vorhandene Toolchain Rust 1.100.1 für `x86_64-pc-windows-msvc` verwendet. Es wurde keine Toolchain installiert oder umgestellt. Das separate Hello-Beispiel wurde nicht ausgeführt.
