<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

> 📘 **[User Manual](docs/用户操作手册.en.md)** · [简体中文手册](docs/用户操作手册.md)

A **local, account-free, pay-free, membership-free** Postman-style API client written in Rust. It reproduces Postman's most-used **local** capabilities, uses the **Postman Collection v2.1** compatible format, and is a cross-platform single binary (Windows / macOS / Linux).

<p>
  <a href="https://github.com/shuying-code/postman-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/postman-rs/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> This project never connects to the Postman cloud; no login, subscription, trial, Stripe, or telemetry. **All features are unconditionally available to everyone.**

---

## Why postman-rs (Why "unlimited")

Postman's paid/login constraints are mainly **cloud** features (sync, teams, cloud Mock/Monitor, Vault, Governance, AI, etc.). This tool implements only **cloud-independent local** capabilities, so it needs no account, no payment, no quota. By design, login / subscription / membership limits are removed; all local features are unconditionally available.

- **Dual single binaries**: `pmrs` (CLI) and `pmrs-gui` (pure Rust `egui/eframe` desktop app, no WebView, portable).
- **Plain-file local workspace**: JSON / JSONL storage, no database, no cloud, Git-friendly.
- **8-Crate parallel Workspace**: split along DDD four-layer boundaries; CLI and GUI share one core.

---

## Features

- Any HTTP method; Header / Query / Body (raw / json / urlencoded / form-data / file / graphql)
- Variables `{{name}}`; scopes `cli vars > iteration data > environment > collection > globals`; dynamic variables (`$randomInt`, `$guid`, `$timestamp`, `$isoTimestamp`, `$randomLorem*`, `$randomImageUrl`, `$randomAvatar`, ...)
- Auth: Bearer / Basic / API Key (header or query)
- Collection / folder / request tree; collection variables
- Environments / globals; history
- Collection Runner: multiple iterations, CSV/JSON data-driven, delay, assertion stats, CI exit code
- Code generation: curl / http / rust(reqwest) / python(requests) / js(fetch) / go / nodejs(axios) / java(okhttp) / csharp / php / ruby / powershell / swift
- Import: Postman v2.1/v2.0/v1, OpenAPI 3 / Swagger 2 (JSON), cURL, HAR
- Export: Postman Collection v2.1 / Environment
- Assertions: declarative (status / json_path / header / max_time_ms / regex ...) + common `pm.test(...)` parsing
- Protocols: WebSocket (`pmrs ws`), SSE, MQTT, GraphQL, local Mock (`pmrs mock`), performance (`pmrs perf`)
- Network: proxy (`PMRS_PROXY`), CA bundle, client cert, insecure skip (`PMRS_INSECURE=1`), timeouts, redirects, max response size (`PMRS_MAX_RESPONSE_MB`), persistent cookie jar (`~/.postman-rs/cookies.json`)
- OAuth2: client_credentials / password / refresh_token / accessToken

### Differences from Postman cloud features (intentionally omitted)

- Full JS script runtime (entire Hermes `pm.*` API) — currently declarative assertions + common pattern parsing.
- Socket.IO / gRPC workbench, cloud sync, teams, cloud Mock/Monitor, Vault, Governance, AI, etc.

## Tech Stack & Architecture

| Layer / Category | Technology / Notes |
|---|---|
| HTTP client | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, zero OpenSSL) |
| Realtime protocols | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + native SSE / MQTT / Mock |
| CLI framework | `clap 4` (`derive`) |
| GUI framework | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, no WebView) |
| Serialization & data | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Auth & encoding | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Utilities | `anyhow` / `thiserror` / `chrono` / `uuid` / `rand` |
| Container image | `Dockerfile` (`rust:1-slim` builder for `pmrs` CLI + `debian:bookworm-slim` runtime) |
| Release build | Rust `edition = "2021"`, thin-LTO, `strip = "symbols"` |

**DDD Four-Layer Architecture & 8-Crate Parallel Workspace**

```text
pmrs-cli (bin: pmrs)       pmrs-gui (bin: pmrs-gui)
       │                          │
       │                          ▼
       │                       pmrs-ui (egui widgets, state, themes)
       ▼                          │
pmrs-application (Runner / import-export / perf)
       │
       ├──► pmrs-script         (lightweight pm.* scripts & assertions)
       ├──► pmrs-infra-http     (reqwest HTTP / SSE / local file storage)
       └──► pmrs-infra-realtime (WebSocket / MQTT / local Mock server)
                  │
                  ▼
            pmrs-domain         (Postman v2.1 model / DTO / variables / 13-lang codegen)
```

### Why Split by Crate — Cargo Workspace Multi-Crate Parallelism

Cargo resolves dependencies, schedules parallel compilation, and caches incremental artifacts at the **Crate (Package)** level—not per `.rs` file or per `[[bin]]` target. In a single crate, front-end type checking and macro expansion run largely single-threaded, and touching one line triggers a full rebuild. Splitting into a wide, flat **Cargo Workspace** DAG (the most common, highest-ROI Rust build optimization) lets downstream crates start compiling in parallel as soon as upstream `.rmeta` files are emitted. Paired with `default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]` and tiered profiles (`[profile.dev]` with `debug = "line-tables-only"` and pre-optimized deps, `[profile.release-fast]`, and `[profile.release]` with `thin LTO`), both inner-loop iteration and release builds stay fast.

```mermaid
flowchart BT
    subgraph L0["L0: DDD Pure Domain (1–2s .rmeta / zero net, GUI)"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: 4-Way Multi-Core Parallel Layer"]
        pmrs_script["pmrs-script<br/>scripting and assertions"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>split from 330 KB gui.rs / pure egui"]
    end

    subgraph L2["L2: Application Orchestration"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: Physically Isolated Delivery Shells (default-members)"]
        pmrs_cli["pmrs-cli (bin: pmrs)<br/>clap only / zero eframe"]
        pmrs_gui["pmrs-gui (bin: pmrs-gui)<br/>thin eframe / zero clap"]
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

| Layer / Crate | Isolated Heavy Deps / Decoupling Boundary | Direct Benefit |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 models, `ResponseRecord`, variables, 13-lang codegen (zero network/GUI deps) | Sinks `ResponseRecord` to break the reverse wait chain from scripting/tests onto `reqwest`; emits `.rmeta` in ~1–2s |
| `crates/pmrs-script` | Pre-request scripting & declarative test assertions (pure in-memory) | Decoupled from network and UI; 1 of 4 parallel branches |
| `crates/pmrs-infra-http` | `reqwest` (blocking/rustls/cookies/socks), SSE, local JSON storage, HMAC/SHA/MD5 signing | Isolates HTTP/TLS heavy deps; 1 of 4 parallel branches |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, local Mock server | Compiles alongside HTTP without blocking; 1 of 4 parallel branches |
| `crates/pmrs-ui` | Split from legacy 330 KB / 7,109-line `gui.rs`; pure `egui` panels/themes/state (no network deps) | Removes the monolithic front-end bottleneck; compiles in 4-way parallel with script/infra |
| `crates/pmrs-application` | Runner, Postman/OpenAPI/cURL/HAR import/export, perf benchmarks; isolates `serde_yaml`/`csv` | Keeps parser-heavy deps out of core/infra crates |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap` derive CLI + integration tests (**zero `eframe`/`egui` deps**) | Eliminates the single-crate trap: legacy `Dockerfile` running `--bin pmrs` still pulled and compiled all of `eframe`/`egui`/`glow`/`winit` |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Thin `eframe` window host + `mpsc` worker dispatch (**zero `clap` deps**) | Physically separates CLI and GUI delivery shells |

**Incremental & Cross-Target Build Wins:**

- **Docker / CLI skips the GUI tree 100%**: Because Cargo resolves deps per Package, building `pmrs-cli` or running `--bin pmrs` in Docker never downloads or compiles `eframe`/`egui`/`glow`/`winit`.
- **Focused UI iteration**: Editing `pmrs-ui` skips recompiling `reqwest`, `tungstenite`, and `clap`.
- **Fast targeted tests**: `cargo test -p pmrs-cli` or `cargo test -p pmrs-script` runs quickly without compiling any GUI crate.
- **4-way flat DAG parallelism**: Once `pmrs-domain` emits `.rmeta`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, and `pmrs-ui` compile simultaneously.

## GUI (pmrs-gui)

A desktop app built with **egui/eframe** (pure Rust, single exe, no WebView). Chinese UI with auto-loaded CJK fonts; left panel with collections / environment dropdown / history; right side multi-tab request builder (method / URL / headers / body / response); full body editor (form-data / urlencoded / raw / binary / GraphQL); save to collection; export v2.1; environment editor; tools (import / runner / codegen); response panel (body / headers / cookies / tests / timing); Postman console; request description; **8 themes**; unified design system.

## Supported Platforms

| Platform | Status | Notes |
|---|---|---|
| Windows x64 | ✅ built/verified | CLI (`pmrs-windows-x64.exe`) + GUI (`pmrs-gui-windows-x64.exe`) |
| macOS (universal: arm64 + x86_64) | ✅ CI build | Built by `release.yml` (or `scripts/build-macos.sh` on macOS) |
| Linux x64 | ✅ CI build | Built by `release.yml` (CLI + GUI archive, no OpenSSL) |

## Build

```bash
cargo build --release
# target/release/pmrs(.exe)      — CLI
# target/release/pmrs-gui(.exe)  — GUI
```

Cross-platform: Rust + reqwest(rustls), no OpenSSL dependency; compiles on Windows / macOS / Linux.

## Prebuilt / Cross-Platform Artifacts

- **Releases**: <https://github.com/shuying-code/postman-rs/releases>
- **Unified release workflow**: `.github/workflows/release.yml` (`Release Build`) supports manual dispatch and `vXX.XX.XX` tags, auto-increments tags, builds Windows (`windows-latest`) / macOS universal (`macos-latest`) / Linux x64 (`ubuntu-latest`) artifacts plus the GHCR CLI image, generates `SHA256SUMS.txt`, and publishes to Releases.

| Platform | Artifact |
|---|---|
| Windows x64 | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal: arm64 + x86_64) | `pmrs-macos-universal.tar.gz` (CLI + GUI, must be built on macOS) |
| Linux x64 | `pmrs-linux-x64.tar.gz` (CLI + GUI) |

### Container image (GHCR)

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## Usage

```bash
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs collection new "My API"; pmrs collection list
pmrs env new "dev"; pmrs env set <env.json> baseUrl https://api.test
pmrs import examples/openapi.json --format openapi
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
pmrs history list
```

## Configuration

| Variable | Description |
|---|---|
| `PMRS_HOME` | Workspace root directory (default `~/.postman-rs`) |
| `PMRS_PROXY` | HTTP/SOCKS proxy (e.g. `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` | Custom CA certificate bundle (PEM) |
| `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` | Client certificate & key (PEM) for mTLS |
| `PMRS_INSECURE` | Set to `1` to skip TLS verification |
| `PMRS_CONNECT_TIMEOUT` | Connection timeout (seconds) |
| `PMRS_MAX_REDIRECTS` | Maximum redirects (default 10) |
| `PMRS_MAX_RESPONSE_MB` | Maximum decoded response size in MB (`1..256`, default `16`) |
| `PMRS_GUI_THEME` | GUI theme preset `0..7` (persisted in `gui_theme.txt`) |
| `PMRS_GUI_SIDEBAR` | Initial GUI sidebar tab `0..5` |
| `PMRS_GUI_DEMO` / `PMRS_GUI_BODYTYPE` / `PMRS_GUI_AUTHKIND` / `PMRS_GUI_REQTAB` | Optional demo/acceptance seeding flags |

## Workspace & Data Directories

Default `~/.postman-rs` (override with `PMRS_HOME`):

| Platform | Default path |
|---|---|
| Windows | `%USERPROFILE%\.postman-rs\` |
| macOS / Linux | `~/.postman-rs/` (`0700` dir / `0600` private files) |

Contains `collections/*.json`, `environments/*.json`, `exports/`, `cookies.json`, `gui_theme.txt`, and `history.jsonl`. Plain files, git-friendly, no database, no cloud.

## API / CLI & Backend Overview

16 CLI subcommands: `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`. Run `pmrs --help` for details.

Supported `codegen -l` languages: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

## Project Structure

The repository is organized as an **8-Crate parallel Cargo Workspace**:

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Domain: Postman v2.1 model, DTO, variables, 13-lang codegen
│   ├── pmrs-script/          Scripting: lightweight pm.* scripts & assertion engine
│   ├── pmrs-infra-http/      Infra (HTTP/Storage): reqwest HTTP, SSE, local file store
│   ├── pmrs-infra-realtime/  Infra (Realtime): WebSocket, MQTT, local Mock server
│   ├── pmrs-application/     Application: Runner, import/export, perf testing
│   ├── pmrs-ui/              UI library: themes, state, editor, viewer, realtime tabs
│   ├── pmrs-cli/             CLI binary (pmrs): 16 subcommands, output, integration tests
│   └── pmrs-gui/             GUI binary (pmrs-gui): eframe host & async mpsc worker
├── examples/                 Demo collection, environment, openapi.json, sample.curl
├── scripts/build-macos.sh    macOS universal build script
├── docs/                     Manuals, reverse-engineering docs, gap checklists & fix logs
├── .github/workflows/        Unified release workflow (release.yml) & issue templates
├── Dockerfile                Container image (pmrs CLI)
└── CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / LICENSE-MIT / LICENSE-APACHE
```

## Verification

```bash
cargo test          # unit + integration (starts a local HTTP server)
cargo build --release
```

Business code contains no forced login/token/paywall/subscription/stripe/license branch. Integration tests live at `crates/pmrs-cli/tests/integration.rs`.

## FAQ

**Q: Where are the built files?** GUI: `dist/pmrs-gui-windows-x64.exe`; CLI: `dist/pmrs-windows-x64.exe`; zips under `dist/`.

**Q: Why "can't install" on Windows?** It's a portable single-file program, not an MSI/EXE installer — just double-click `pmrs-gui-windows-x64.exe`. If SmartScreen blocks it, choose "More info → Run anyway".

**Q: How do I change the theme?** Use the top-right "Theme" dropdown (8 presets, remembered) or `PMRS_GUI_THEME=0..7`.

**Q: How to get the macOS build?** Mach-O binaries can't be cross-compiled on Windows; build on a Mac with `scripts/build-macos.sh` or via `.github/workflows/release.yml`.

## Feedback (Issues)

Use GitHub Issues: <https://github.com/shuying-code/postman-rs/issues/new/choose>. Please read the **[feedback guide](docs/FEEDBACK.md)** first. Maintainers usually triage issues once per week.

## Changelog Summary

- **8-Crate parallel Workspace (`v0.2.0`)**: split into `pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui`.
- **Unified release workflow**: single `.github/workflows/release.yml` (`Release Build`) with auto-incremented `vXX.XX.XX` tags, Windows / macOS universal / Linux x64 artifacts, `SHA256SUMS.txt`, and GHCR CLI image.
- **Chinese line comments**: annotated core source files for easier reading and maintenance.
- **P0–P3 enhancements**: expanded `pm.expect` matchers, GUI global variable inheritance, Postman console, request description persistence, 16 HTTP methods, ~30 more dynamic variables, and half-width key/value input fix.
- See [CHANGELOG.md](CHANGELOG.md) and [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md).

## Documentation

| File | Description |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) | Chinese user manual |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Reverse-engineering report |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) | Feature matrix & protocol details |
| [docs/03_补充二_登录·收费·会员限制与去除方案.md](docs/03_补充二_登录·收费·会员限制与去除方案.md) | Removal of login/paywall gating |
| [docs/04_补充三_Rust复刻架构与API映射.md](docs/04_补充三_Rust复刻架构与API映射.md) | Rust architecture & API mapping |
| [docs/05_验收报告.md](docs/05_验收报告.md) | Verification report |
| [docs/06_未复刻功能差距清单_两遍核对.md](docs/06_未复刻功能差距清单_两遍核对.md) | Gap checklist (round 1-2) |
| [docs/07_Postman功能复刻差距_第三轮两遍核对.md](docs/07_Postman功能复刻差距_第三轮两遍核对.md) | Gap checklist (round 3) |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) | Localization & body editor completion |
| [docs/09_P0-P3十批修复记录.md](docs/09_P0-P3十批修复记录.md) | P0-P3 10-batch fix log |
| [docs/10_Postman功能复刻差距_第四轮两遍核对.md](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Gap checklist (round 4) |
| [docs/11_P0修复记录与验收.md](docs/11_P0修复记录与验收.md) | P0 fix log & verification |
| [docs/12_P0-P3第五轮修复记录.md](docs/12_P0-P3第五轮修复记录.md) | Round 5 P0-P3 fix log |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | macOS packaging guide |
| [docs/14_键值输入框各占一半修复.md](docs/14_键值输入框各占一半修复.md) | Key/value input width fix |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback guide |
| [docs/README.md](docs/README.md) | Documentation index |
| [CHANGELOG.md](CHANGELOG.md) | Changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contributing guide |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |

## License

MIT OR Apache-2.0. This is an independent implementation; it contains no Postman trademark assets and only provides format interoperability.

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ Back to Top</a> ·
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More by @shuying-code</a>
  </p>
</div>
