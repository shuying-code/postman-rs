<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>Local-first · No Account · No Paywall · No Membership Limits — Postman-style API Client</b><br />
  Rust CLI (<code>pmrs</code>) + pure native <code>egui</code> desktop GUI (<code>pmrs-gui</code>), compatible with Postman Collection v2.1.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/postman-rs/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.80%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Format" src="https://img.shields.io/badge/Format-Postman%20v2.1-ff6c37?style=flat-square">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <img alt="License" src="https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-10b981?style=flat-square">
  </p>

  <p>
    <a href="#highlights"><b>Highlights</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#gui-releases"><b>GUI & Downloads</b></a> ·
    <a href="#quick-start"><b>Quick Start</b></a> ·
    <a href="#cli-config"><b>CLI & Config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 Download Latest</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Report Issue</a> ·
    <a href="docs/用户操作手册.en.md">📖 User Manual</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Table of Contents</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#gui-releases">GUI & Downloads</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#cli-config">CLI & Config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contributors & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Zero Cloud · Zero Account · Zero Subscription · Zero Telemetry**  
> This project never connects to Postman Cloud and contains no login, subscriptions, trials, Stripe, or telemetry. **All local capabilities are unconditionally available to everyone.**

---

<a id="highlights"></a>
## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Dual Single Binaries (CLI + Zero-WebView GUI)</h3>
      <p>Ships a headless <code>pmrs</code> CLI and a pure Rust <code>egui/eframe</code> desktop app <code>pmrs-gui</code> (portable, no console window, automatic system CJK font loading, 8 color themes).</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Postman v2.1 Compatible · Pure Local Files</h3>
      <p>Imports Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL, and HAR, and exports v2.1. Workspaces live under <code>~/.postman-rs</code> as plain JSON/JSONL ready for Git.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 Variables · Assertions · Runner Load Tests</h3>
      <p>Supports 5-level recursive <code>{{variable}}</code> resolution, rich dynamic variables, declarative assertions plus common <code>pm.test</code> / <code>pm.expect</code>, CSV/JSON data-driven Runner, and CI exit codes.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 Multi-Protocol · 13-Language Codegen</h3>
      <p>Built-in HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, local Mock server, and load testing. One-click code generation for 13 languages including cURL, Rust, Python, JS, Go, Java, and Swift.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Architecture

**4-Layer DDD Architecture & 8-Crate Parallel Cargo Workspace**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · zero eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · zero clap)"]
    UI["pmrs-ui (pure egui panels / 8 themes)"]
    APP["pmrs-application (Runner / import-export / load test)"]
    SCR["pmrs-script (pm.* scripts / declarative assertions)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / storage)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / variables / 13-lang codegen)"]

    GUI --> UI
    GUI --> APP
    GUI --> RT
    CLI --> APP
    CLI --> RT
    UI --> DOM
    APP --> SCR
    APP --> HTTP
    APP --> DOM
    SCR --> DOM
    HTTP --> DOM
    RT --> DOM
```

### Tech Stack Overview

| Layer / Category | Technology / Notes |
|---|---|
| HTTP Client | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, zero OpenSSL dependency) |
| Realtime Protocols | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + native SSE / MQTT / Mock |
| CLI / GUI Frameworks | `clap 4` (`derive`); `egui 0.29` / `eframe 0.29` (`glow` + system CJK fonts, no WebView) |
| Serialization & Data | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Auth & Encoding | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Container Image | `Dockerfile` (`rust:1-slim` builds `pmrs` CLI, **100% skips the GUI dependency tree**) |

<details>
<summary><b>🧩 Expand for 8-Crate Parallel Compilation Benefits & Directory Layout</b></summary>

| Layer / Crate | Responsibility & Isolated Heavy Dependencies | Direct Benefit |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 model, `ResponseRecord`, variables, 13-language codegen | Zero network/GUI deps; builds `.rmeta` in ~1–2s |
| `crates/pmrs-script` | Pre-request scripts and declarative assertion engine (in-memory) | Decoupled from network and UI; 1 of 4 parallel branches |
| `crates/pmrs-infra-http` | `reqwest`, SSE, local JSON storage, signing helpers | Isolates heavy HTTP/TLS dependencies |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, local Mock | Compiles in parallel with the HTTP layer |
| `crates/pmrs-ui` | Extracted from legacy 330 KB `gui.rs`; pure `egui` panels/themes/state | UI edits skip recompiling network and `clap` |
| `crates/pmrs-application` | Runner, import/export, load testing; isolates `serde_yaml` / `csv` | Contains format-parsing dependencies |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap` CLI + integration tests (**zero `eframe`/`egui`**) | Docker builds skip the entire GUI dependency tree |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Thin `eframe` host + async `mpsc` dispatch (**zero `clap`**) | Physically isolates CLI and GUI delivery shells |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Domain layer: model / dto / variables / codegen
│   ├── pmrs-script/          Scripts & assertions: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / local workspace storage
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / import-export / load testing
│   ├── pmrs-ui/              egui UI library & themes
│   ├── pmrs-cli/             CLI entrypoint (pmrs) & integration tests
│   └── pmrs-gui/             GUI entrypoint (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    macOS universal binary build script
├── docs/                     User manual, analysis, feature matrix, architecture mapping & fix logs
├── .github/workflows/        Unified release workflow (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ GUI & Cross-Platform Releases

- **Tabbed Desktop GUI (`pmrs-gui`, Chinese UI)**: Left sidebar with Collections / Environments / Globals / History / Tools / Console. Right side features a multi-tab request builder (16 HTTP methods, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, auth, Markdown descriptions, collection/folder inheritance). Response pane supports JSON syntax highlighting, prettifying, Cookies, test assertions, and timings.
- **8 Color Themes**: 0 Postman Light, 1 Postman Dark, 2 Midnight Blue, 3 Graphite, 4 Warm Sand, 5 Forest Green, 6 Sakura Pink, 7 High Contrast (persisted in `~/.postman-rs/gui_theme.txt`, overridable via `PMRS_GUI_THEME=<0-7>`).

Download from the [latest Release](https://github.com/shuying-code/postman-rs/releases) (includes `SHA256SUMS.txt`):

| Platform | Status | Prebuilt Artifact |
|---|---|---|
| Windows x64 | ✅ Built & verified | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, portable, double-click to run) |
| macOS (Universal: arm64 + x86_64) | ✅ CI built | `pmrs-macos-universal.tar.gz` (CLI + GUI, ad-hoc signed) |
| Linux x64 | ✅ CI built | `pmrs-linux-x64.tar.gz` (CLI + GUI, zero OpenSSL dependency) |
| Docker (CLI) | ✅ Published to GHCR | `ghcr.io/shuying-code/postman-rs:latest` |

> If macOS Gatekeeper blocks the first launch: `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 Quick Start

### Common CLI Commands

```bash
# 1) Send a request
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) Import sample collection and environment
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) Run a collection (Runner, data-driven + assertions)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) Generate code
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Run CLI directly via Docker
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### Build from Source (Rust 1.80+)

```bash
cargo build --release
# Outputs: target/release/pmrs(.exe)     — CLI
#          target/release/pmrs-gui(.exe) — GUI

# macOS universal binary
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# Unit tests + local HTTP integration tests
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ CLI & Configuration Reference

<details>
<summary><b>Expand for all 16 CLI subcommands, environment variables, workspace layout & scope boundaries</b></summary>

### 16 CLI Subcommands

| Command | Purpose | Common Flags |
|---|---|---|
| `send <URL>` | Send a single request | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | Run a named request from a collection | Collection path + request name + `-e` |
| `run <collection>` | Collection Runner | `-i` iterations, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | Import / export v2.1 | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | Generate client code in 13 languages | `-l` language, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | Local asset management | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | Realtime & multi-protocol debugging | WebSocket / Server-Sent Events / plain MQTT / GraphQL |
| `mock <collection>` / `perf` | Local Mock & performance testing | `--port`, `--delay` / `--iterations`, `--concurrency` |

> `codegen -l` supports: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### Environment Variables & Workspace

| Variable | Purpose |
|---|---|
| `PMRS_HOME` | Workspace root directory (default `~/.postman-rs`; macOS/Linux permissions `0700`/`0600`) |
| `PMRS_PROXY` | HTTP/SOCKS proxy (e.g., `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Custom CA, mTLS client certificates, or skip TLS verification |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Connect timeout, max redirects (default 10), max response body (`1..256` MB, default 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | GUI theme, initial sidebar tab, demo seed toggle |

```text
~/.postman-rs/
├── collections/*.json    # Collections
├── environments/*.json   # Environments
├── exports/              # Default GUI export directory
├── cookies.json          # Persistent Cookie jar
├── gui_theme.txt         # GUI theme preference
└── history.jsonl         # Request history
```

### Feature Details & Intentional Non-Goals

- Auth: Bearer / Basic / API Key (header or query), OAuth2 (`client_credentials` / `password` / `refresh_token` / `accessToken`).
- Scope precedence: `cli vars > iteration data > environment > collection > globals`, plus a wide set of `{{$random*}}` dynamic variables.
- Intentionally omitted: full JS runtime (complete Hermes `pm.*` engine), Socket.IO / gRPC workbenches, and paid cloud features (cloud sync, collaboration, cloud Mock, Vault, AI).

</details>

---

<a id="faq"></a>
## ❓ FAQ

<details>
<summary><b>Why doesn't the Windows build "install"?</b></summary>
This project ships as a **portable single-file executable** with no installer wizard. Double-click `pmrs-gui-windows-x64.exe` directly to launch. If SmartScreen prompts, click "More info → Run anyway".
</details>

<details>
<summary><b>How do I change the theme or background?</b></summary>
Use the Theme dropdown on the top-right bar to pick from 8 themes (automatically saved), or override with `PMRS_GUI_THEME=0..7`.
</details>

<details>
<summary><b>How do I get the macOS build?</b></summary>
macOS Mach-O binaries cannot be cross-compiled directly from Windows. Run `scripts/build-macos.sh` on a Mac, or download the CI artifact from [Releases](https://github.com/shuying-code/postman-rs/releases).
</details>

---

<a id="docs"></a>
## 📚 Documentation & License

<details>
<summary><b>Expand for the full documentation index (manuals / architecture / 14 engineering logs)</b></summary>

| Document | Contents |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Complete user manual (ZH / EN) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Main reverse-engineering report |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | Feature matrix, limit removal & architecture mapping |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Acceptance report & parity gap audits |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | Feature enhancements & fix logs |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | macOS packaging, feedback & docs index |

</details>

<a id="community"></a>
## 🤝 Contributing & Feedback

Feedback and bug reports are welcome via [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) (maintainers typically triage weekly). Please read the [Feedback Guide](docs/FEEDBACK.md) before submitting.

- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security Policy](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 Contributors & Trends

<a href="https://github.com/shuying-code/postman-rs/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/postman-rs" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/postman-rs&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/postman-rs&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/postman-rs&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/postman-rs&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ If <b>postman-rs</b> helps your workflow, consider starring the repository to support open-source development!</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More Open-Source Projects (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Back to top</a>)</p>
