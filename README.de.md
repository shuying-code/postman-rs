<p align="center">🌐 <b>Sprache</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

Ein **lokaler, kontoloser, kostenloser und uneingeschränkter** API-Client im Postman-Stil in Rust. Kompatibel mit **Postman Collection v2.1**, plattformübergreifendes Einzelbinary (Windows / macOS / Linux).

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Verbindet sich nie mit der Postman-Cloud: kein Login, kein Abo, keine Testphase, kein Stripe, keine Telemetrie.

---

## Warum postman-rs (warum „unbegrenzt“)

Postmans Bezahl-Grenzen betreffen vor allem **Cloud-Funktionen**. Dieses Tool bietet ausschließlich **lokale** Funktionen ohne Konto oder Kontingent.

- **Zwei Einzelbinaries**: `pmrs` (CLI) und `pmrs-gui` (reines Rust `egui/eframe` ohne WebView).
- **Paralleler 8-Crate-Workspace**: 4-Schichten-DDD-Architektur.

---

## Funktionen

Alle HTTP-Methoden, Variablen `{{name}}` und dynamische Variablen, Bearer/Basic/API Key/OAuth2, Collections/Environments/Globals/Historie, Collection Runner, Codegen für 13 Sprachen, Import (Postman/OpenAPI/cURL/HAR), Export v2.1, deklarative Assertions + `pm.test`, WebSocket/SSE/MQTT/GraphQL/Mock/Perf, Proxy, mTLS und Cookie-Jar.

## Tech-Stack & Architektur

`reqwest 0.12` (`rustls`), `tungstenite 0.29`, `clap 4`, `egui/eframe 0.29`, `serde` / `serde_json` / `serde_yaml` / `csv` / `regex`, Rust `edition = "2021"`, thin-LTO.

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

### Warum nach Crate aufteilen — Cargo Workspace Multi-Crate-Parallelität

Cargo löst Abhängigkeiten, plant parallele Kompilierung und verwaltet inkrementelles Caching auf Ebene von **Crate (Package)** — nicht pro `.rs`-Datei oder `[[bin]]`-Ziel. In einem einzelnen Crate laufen Frontend-Prüfungen weitgehend single-threaded, und eine kleine Änderung baut alles neu. Ein breiter, flacher **Cargo Workspace**-DAG (die gängigste Rust-Optimierung mit dem höchsten ROI) lässt nachgelagerte Crates parallel starten, sobald vorgelagerte `.rmeta`-Dateien vorliegen. Zusammen mit `default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]` und gestaffelten Profilen (`[profile.dev]` mit `debug = "line-tables-only"` und voroptimierten Dependencies, `[profile.release-fast]` sowie `[profile.release]` mit `thin LTO`) bleiben Entwicklung und Release-Builds schnell.

```mermaid
flowchart BT
    subgraph L0["L0: Reiner DDD-Domänenkern (1–2s .rmeta / null Netz, GUI)"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: 4-fach parallele Multicore-Schicht"]
        pmrs_script["pmrs-script<br/>Skripte und Assertions"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>aus 330 KB gui.rs gelöst / reines egui"]
    end

    subgraph L2["L2: Anwendungsorchestrierung"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: Physisch isolierte Auslieferungsschalen (default-members)"]
        pmrs_cli["pmrs-cli (bin: pmrs)<br/>nur clap / null eframe"]
        pmrs_gui["pmrs-gui (bin: pmrs-gui)<br/>schlankes eframe / null clap"]
    end

    pmrs_domain --> pmrs_script
    pmrs_domain --> pmrs_infra_http
    pmrs_domain --> pmrs_infra_realtime
    pmrs_domain --> pmrs_ui
    pmrs_domain --> pmrs_application

    pmrs_script --> pmrs_application
    pmrs_infra_http --> pmrs_application

    pmrs_application --> pmrs_cli
    pmrs_infra_realtime --> pmrs_cli

    pmrs_application --> pmrs_gui
    pmrs_infra_realtime --> pmrs_gui
    pmrs_ui --> pmrs_gui
```

| Schicht / Crate | Isolierte schwere Abhängigkeiten / Entkopplungsgrenze | Direkter Nutzen |
|---|---|---|
| `crates/pmrs-domain` | Collection-v2.1-Modelle, `ResponseRecord`, Variablen, 13-Sprachen-Codegen (ohne Netz/GUI) | Senkt `ResponseRecord` ab, bricht die umgekehrte Wartekette auf `reqwest`; `.rmeta` in ~1–2 s |
| `crates/pmrs-script` | Pre-Request-Skripte und deklarative Assertions (rein im Speicher) | Entkoppelt von Netz und UI; 1 von 4 parallelen Zweigen |
| `crates/pmrs-infra-http` | `reqwest` (blocking/rustls/cookies/socks), SSE, lokaler JSON-Speicher, HMAC/SHA/MD5 | Isoliert schwere HTTP/TLS-Dependencies; 1 von 4 Zweigen |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, lokaler Mock-Server | Kompiliert blockierungsfrei parallel zu HTTP; 1 von 4 Zweigen |
| `crates/pmrs-ui` | Aus dem früheren `gui.rs` (330 KB / 7.109 Zeilen) herausgelöst; reine `egui`-Panels/Themes/States (ohne Netz) | Beseitigt den Monolith-Engpass; 4-fach parallel kompilierbar |
| `crates/pmrs-application` | Runner, Postman/OpenAPI/cURL/HAR Import/Export, Perf; isoliert `serde_yaml`/`csv` | Hält schwere Parser aus den Basisschichten fern |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap`-derive-CLI + Integrationstests (**null `eframe`/`egui`-Deps**) | Behebt die Einzel-Crate-Falle: Das alte `Dockerfile` (`--bin pmrs`) lud und baute dennoch die komplette GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Schlanker `eframe`-Fensterhost + `mpsc`-Worker-Dispatch (**null `clap`-Deps**) | Physische Trennung von CLI- und GUI-Hülle |

**Inkrementelle & Cross-Target-Vorteile:**

- **Docker / CLI überspringt die GUI zu 100 %**: Beim Bau von `pmrs-cli` (`--bin pmrs`) werden `eframe`/`egui`/`glow`/`winit` weder heruntergeladen noch kompiliert.
- **Schnelle UI-Iterationen**: Änderungen in `pmrs-ui` überspringen `reqwest`, `tungstenite` und `clap`.
- **Gezielte Tests**: `cargo test -p pmrs-cli` oder `cargo test -p pmrs-script` läuft schnell ohne GUI.
- **4-fach paralleler DAG**: Nach `.rmeta` aus `pmrs-domain` bauen `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime` und `pmrs-ui` gleichzeitig.

## GUI (pmrs-gui)

Desktop-App mit `egui/eframe` (Multi-Tab, vollständiger Body-Editor, Konsole und **8 Themes**).

## Unterstützte Plattformen

| Plattform | Status | Hinweise |
|---|---|---|
| Windows x64 | ✅ geprüft | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal) | ✅ CI | `release.yml` (oder `scripts/build-macos.sh`) |
| Linux x64 | ✅ CI | `release.yml` (CLI + GUI) |

## Build

```bash
cargo build --release
```

## Vorgefertigte / plattformübergreifende Artefakte

- **Releases**: <https://github.com/shuying-code/postman-rs/releases>
- **Einheitlicher Workflow**: `.github/workflows/release.yml` (`Release Build`) — automatische `vXX.XX.XX`-Tags, 3 Plattformen, `SHA256SUMS.txt` und GHCR-CLI-Image.

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## Verwendung

```bash
pmrs send "https://httpbin.org/get" -m GET
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
```

## Konfiguration

| Variable | Beschreibung |
|---|---|
| `PMRS_HOME` | Arbeitsbereich (Standard `~/.postman-rs`) |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Proxy und TLS/mTLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Timeouts, Redirects und max. Antwortgröße (16 MiB) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | GUI-Theme (`0..7`) und initialer Sidebar-Tab (`0..5`) |

## Arbeitsbereich & Datenverzeichnisse

Standard `~/.postman-rs` (`collections/`, `environments/`, `exports/`, `cookies.json`, `gui_theme.txt`, `history.jsonl`).

## API / CLI

16 Unterbefehle: `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`.

## Projektstruktur

**Paralleler 8-Crate-Cargo-Workspace**: `crates/pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui` (`examples/`, `scripts/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Verifikation

`cargo test` (`crates/pmrs-cli/tests/integration.rs`), `cargo build --release`.

## FAQ

**Warum lässt es sich unter Windows nicht „installieren“?** Es ist eine portable Einzeldatei — einfach `pmrs-gui-windows-x64.exe` doppelklicken. **Wie wechsle ich das Theme?** Dropdown oben rechts oder `PMRS_GUI_THEME=0..7`.

## Feedback (Issues)

<https://github.com/shuying-code/postman-rs/issues/new/choose> (**[Leitfaden](docs/FEEDBACK.md)**). Bearbeitung i. d. R. **einmal pro Woche**.

## Update-Zusammenfassung

- **8-Crate-Workspace (v0.2.0)**, einheitliches **`.github/workflows/release.yml`**, chinesische Zeilenkommentare und P0–P3-Verbesserungen. Siehe [CHANGELOG.md](CHANGELOG.md).

## Dokumentation

| Datei | Beschreibung |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Handbuch (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Handbuch (ZH) |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | macOS-Paketierung |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/README.md](docs/README.md) | Dokumentationsindex |
| [CHANGELOG.md](CHANGELOG.md) | Änderungsprotokoll |

## Lizenz

MIT OR Apache-2.0. Unabhängige Implementierung ohne Postman-Markenassets.
