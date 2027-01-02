<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>Lokaler API-Client im Postman-Stil · Ohne Konto · Kostenlos · Ohne Limits</b><br />
  Rust-CLI (<code>pmrs</code>) + native Desktop-GUI in <code>egui</code> (<code>pmrs-gui</code>), kompatibel mit Postman Collection v2.1.</p>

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
    <a href="#architecture"><b>Architektur</b></a> ·
    <a href="#gui-releases"><b>GUI & Downloads</b></a> ·
    <a href="#quick-start"><b>Schnellstart</b></a> ·
    <a href="#cli-config"><b>CLI & Konfiguration</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 Neueste Version laden</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Issue melden</a> ·
    <a href="docs/用户操作手册.md">📖 Benutzerhandbuch</a> ·
    <a href="CHANGELOG.md">📜 Änderungsprotokoll</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Inhaltsverzeichnis</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#architecture">Architektur</a></li>
  <li><a href="#gui-releases">GUI & Downloads</a></li>
  <li><a href="#quick-start">Schnellstart</a></li>
  <li><a href="#cli-config">CLI & Konfiguration</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Mitwirkende & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Null Cloud · Null Konto · Null Abo · Null Telemetrie**  
> Dieses Projekt verbindet sich niemals mit der Postman-Cloud und enthält weder Login, Abos, Testphasen, Stripe noch Telemetrie. **Alle lokalen Funktionen stehen jedem bedingungslos zur Verfügung.**

---

<a id="highlights"></a>
## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Zwei Einzel-Binaries (CLI + GUI ohne WebView)</h3>
      <p>Liefert die Headless-CLI <code>pmrs</code> und die reine Rust-<code>egui/eframe</code>-Desktop-App <code>pmrs-gui</code> (portabel, kein Konsolenfenster, automatische System-CJK-Schriften und 8 Farbthemen).</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Postman v2.1-kompatibel · Reine lokale Dateien</h3>
      <p>Importiert Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL und HAR und exportiert v2.1. Der Workspace liegt in <code>~/.postman-rs</code> als Git-freundliches JSON/JSONL.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 Variablen · Assertions · Runner-Lasttests</h3>
      <p>5-stufige rekursive Auflösung für <code>{{Variablen}}</code>, umfangreiche dynamische Variablen, deklarative Assertions sowie gängige <code>pm.test</code> / <code>pm.expect</code>, CSV/JSON-Runner und CI-Exitcodes.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 Multiprotokoll · Codegen für 13 Sprachen</h3>
      <p>Integrierte Unterstützung für HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, lokalen Mock-Server und Lasttests. Ein-Klick-Codegenerierung für cURL, Rust, Python, JS, Go, Java, Swift u. v. m.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Architektur

**4-Schichten-DDD-Architektur & paralleler 8-Crate Cargo Workspace**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · ohne eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · ohne clap)"]
    UI["pmrs-ui (reine egui-Panels / 8 Themes)"]
    APP["pmrs-application (Runner / Import-Export / Lasttest)"]
    SCR["pmrs-script (pm.*-Skripte / deklarative Assertions)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / Speicher)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / Variablen / 13-Spr.-Codegen)"]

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

### Tech-Stack im Überblick

| Schicht / Kategorie | Technologie / Hinweise |
|---|---|
| HTTP-Client | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, ohne OpenSSL) |
| Echtzeit-Protokolle | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + natives SSE / MQTT / Mock |
| CLI / GUI-Frameworks | `clap 4` (`derive`); `egui 0.29` / `eframe 0.29` (`glow` + System-CJK-Schriften, kein WebView) |
| Serialisierung & Daten | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Auth & Codierung | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Container-Image | `Dockerfile` (`rust:1-slim` baut die `pmrs`-CLI, **überspringt den gesamten GUI-Abhängigkeitsbaum**) |

<details>
<summary><b>🧩 Vorteile der 8-Crate-Aufteilung und Verzeichnisstruktur anzeigen</b></summary>

| Schicht / Crate | Verantwortung & isolierte Abhängigkeiten | Direkter Nutzen |
|---|---|---|
| `crates/pmrs-domain` | Collection-v2.1-Modell, `ResponseRecord`, Variablen, 13-Sprachen-Codegen | Keine Netzwerk-/GUI-Abhängigkeiten; `.rmeta` in ~1–2 s |
| `crates/pmrs-script` | Pre-request-Skripte & deklarative Assertion-Engine (im Speicher) | Von Netzwerk und UI entkoppelt; 1 von 4 parallelen Zweigen |
| `crates/pmrs-infra-http` | `reqwest`, SSE, lokaler JSON-Speicher, Signatur-Helfer | Isoliert schwere HTTP/TLS-Abhängigkeiten |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, lokaler Mock | Kompiliert parallel zur HTTP-Schicht |
| `crates/pmrs-ui` | Aus dem alten 330-KB-`gui.rs` extrahiert; reine `egui`-Panels/Themes/State | UI-Änderungen sparen Netzwerk- und `clap`-Recompile |
| `crates/pmrs-application` | Runner, Import/Export, Lasttests; isoliert `serde_yaml` / `csv` | Bündelt Format-Parser-Abhängigkeiten |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap`-CLI + Integrationstests (**ohne `eframe`/`egui`**) | Docker-Build überspringt den kompletten GUI-Baum |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Schlanker `eframe`-Host + asynchrone `mpsc`-Steuerung (**ohne `clap`**) | Physische Trennung von CLI- und GUI-Auslieferung |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Domänenschicht: model / dto / variables / codegen
│   ├── pmrs-script/          Skripte & Assertions: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / lokaler Workspace-Speicher
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / Import-Export / Lasttests
│   ├── pmrs-ui/              egui-UI-Bibliothek & Themes
│   ├── pmrs-cli/             CLI-Einstiegspunkt (pmrs) & Integrationstests
│   └── pmrs-gui/             GUI-Einstiegspunkt (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    macOS Universal-Binary-Buildskript
├── docs/                     Handbuch, Analyse, Funktionsmatrix, Architektur & Fix-Logs
├── .github/workflows/        Einheitlicher Release-Workflow (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ GUI & Plattform-Artefakte

- **Desktop-GUI mit Tabs (`pmrs-gui`, chinesische Oberfläche)**: linke Seitenleiste mit Sammlungen / Umgebungen / Global / Verlauf / Werkzeuge / Konsole; rechts ein Multi-Tab-Request-Builder (16 HTTP-Methoden, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, Auth, Markdown-Beschreibungen und Vererbung von Sammlung/Ordner). Der Antwortbereich unterstützt JSON-Syntax-Highlighting, Formatierung, Cookies, Assertions und Timings.
- **8 Farbthemen**: 0 Postman Hell, 1 Postman Dunkel, 2 Mitternachtsblau, 3 Graphit, 4 Warmer Sand, 5 Waldgrün, 6 Sakura-Pink, 7 Hoher Kontrast (gespeichert in `~/.postman-rs/gui_theme.txt`, überschreibbar mit `PMRS_GUI_THEME=<0-7>`).

Download über das [neueste Release](https://github.com/shuying-code/postman-rs/releases) (inkl. `SHA256SUMS.txt`):

| Plattform | Status | Vorkompiliertes Artefakt |
|---|---|---|
| Windows x64 | ✅ Gebaut & geprüft | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, portabel) |
| macOS (Universal: arm64 + x86_64) | ✅ CI-Build | `pmrs-macos-universal.tar.gz` (CLI + GUI, ad-hoc signiert) |
| Linux x64 | ✅ CI-Build | `pmrs-linux-x64.tar.gz` (CLI + GUI, ohne OpenSSL) |
| Docker (CLI) | ✅ Auf GHCR veröffentlicht | `ghcr.io/shuying-code/postman-rs:latest` |

> Falls macOS Gatekeeper den ersten Start blockiert: `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 Schnellstart

### Häufige CLI-Befehle

```bash
# 1) Anfrage senden
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) Beispiel-Collection und -Umgebung importieren
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) Collection ausführen (Runner, datengetrieben + Assertions)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) Code generieren
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) CLI direkt im Docker-Container ausführen
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### Aus dem Quellcode bauen (Rust 1.80+)

```bash
cargo build --release
# Artefakte: target/release/pmrs(.exe)     — CLI
#            target/release/pmrs-gui(.exe) — GUI

# macOS Universal Binary
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# Unit-Tests + lokale HTTP-Integrationstests
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ CLI- & Konfigurationsreferenz

<details>
<summary><b>Alle 16 CLI-Unterbefehle, Umgebungsvariablen, Workspace-Struktur & Cloud-Unterschiede anzeigen</b></summary>

### 16 CLI-Unterbefehlsgruppen

| Befehl | Zweck | Häufige Optionen |
|---|---|---|
| `send <URL>` | Einzelne Anfrage senden | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | Benannte Anfrage einer Collection ausführen | Collection-Pfad + Anfragename + `-e` |
| `run <collection>` | Collection Runner | `-i` Iterationen, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | v2.1 importieren / exportieren | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | Client-Code in 13 Sprachen generieren | `-l` Sprache, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | Lokale Ressourcen verwalten | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | Echtzeit- & Multiprotokoll-Debugging | WebSocket / Server-Sent Events / Klartext-MQTT / GraphQL |
| `mock <collection>` / `perf` | Lokaler Mock & Lasttests | `--port`, `--delay` / `--iterations`, `--concurrency` |

> `codegen -l` unterstützt: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### Umgebungsvariablen & Workspace

| Variable | Zweck |
|---|---|
| `PMRS_HOME` | Workspace-Wurzel (Standard `~/.postman-rs`, macOS/Linux-Rechte `0700`/`0600`) |
| `PMRS_PROXY` | HTTP/SOCKS-Proxy (z. B. `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Eigene CA, mTLS-Clientzertifikate oder TLS-Prüfung überspringen |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Verbindungs-Timeout, max. Redirects (10), max. Antwortgröße (`1..256` MB, Standard 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | GUI-Theme, Start-Seitenleiste, Demo-Seed-Schalter |

```text
~/.postman-rs/
├── collections/*.json    # Sammlungen
├── environments/*.json   # Umgebungen
├── exports/              # Standard-Exportordner der GUI
├── cookies.json          # Persistenter Cookie-Jar
├── gui_theme.txt         # GUI-Theme-Einstellung
└── history.jsonl         # Anfrageverlauf
```

### Funktionsdetails & bewusste Nicht-Ziele

- Authentifizierung: Bearer / Basic / API Key (Header oder Query), OAuth2 (`client_credentials` / `password` / `refresh_token` / `accessToken`).
- Geltungsbereich: `cli vars > iteration data > environment > collection > globals`, plus viele dynamische `{{$random*}}`-Variablen.
- Bewusst nicht implementiert: vollständige JS-Engine (komplettes Hermes `pm.*`), Socket.IO-/gRPC-Workbenches sowie kostenpflichtige Cloud-Funktionen (Sync, Zusammenarbeit, Cloud-Mock, Vault, KI).

</details>

---

<a id="faq"></a>
## ❓ Häufige Fragen

<details>
<summary><b>Warum lässt sich die Windows-Version nicht „installieren“?</b></summary>
Es handelt sich um eine **portable Einzeldatei ohne Installationsassistenten**. Starte `pmrs-gui-windows-x64.exe` direkt per Doppelklick. Falls SmartScreen warnt, klicke auf „Weitere Informationen → Trotzdem ausführen“.
</details>

<details>
<summary><b>Wie ändere ich Theme oder Hintergrund?</b></summary>
Oben rechts im Theme-Dropdown stehen 8 Farbthemen zur Auswahl (automatisch gespeichert); alternativ lässt sich `PMRS_GUI_THEME=0..7` setzen.
</details>

<details>
<summary><b>Wie bekomme ich die macOS-Version?</b></summary>
macOS-Mach-O-Binaries lassen sich unter Windows nicht direkt cross-kompilieren. Führe `scripts/build-macos.sh` auf einem Mac aus oder lade das CI-Artefakt aus den [Releases](https://github.com/shuying-code/postman-rs/releases).
</details>

---

<a id="docs"></a>
## 📚 Dokumentation & Lizenz

<details>
<summary><b>Vollständigen Dokumentationsindex anzeigen (Handbuch / Architektur / 14 Entwicklungsprotokolle)</b></summary>

| Dokument | Inhalt |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Vollständiges Benutzerhandbuch (ZH / EN) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Hauptbericht zur Reverse-Engineering-Analyse |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | Funktionsmatrix, Entfernung von Limits & Architektur-Mapping |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Abnahmebericht & Paritätsprüfungen |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | Erweiterungen & Fehlerbehebungsprotokolle |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | macOS-Paketierung, Feedback & Index |

</details>

<a id="community"></a>
## 🤝 Mitwirken & Feedback

Fehlerberichte und Vorschläge sind über [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) willkommen (Bearbeitung in der Regel einmal wöchentlich). Bitte lies vorab den [Feedback-Leitfaden](docs/FEEDBACK.md).

- 📜 [Änderungsprotokoll](CHANGELOG.md) · 🤝 [Mitwirken](CONTRIBUTING.md) · 🔐 [Sicherheitsrichtlinie](SECURITY.md) · ⚖️ [Verhaltenskodex](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 Mitwirkende & Trends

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
  <p>⭐ Wenn dir <b>postman-rs</b> weiterhilft, unterstütze die Open-Source-Entwicklung gerne mit einem Star!</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Weitere Open-Source-Projekte (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Nach oben</a>)</p>
