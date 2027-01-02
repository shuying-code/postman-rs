<p align="center">🌐 <b>語言</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

一套以 Rust 撰寫的 **本地化、無帳號、無付費、無會員限制** 的 Postman 風格 API 用戶端。它重現了 Postman 最常用的 **本地** 能力，採用 **Postman Collection v2.1** 相容格式，跨平台單一二進位檔（Windows / macOS / Linux）。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> 本專案不連線 Postman 雲端，不含登入、訂閱、試用、Stripe、遙測。**所有功能對任何人無條件可用。**

---

## 選擇 postman-rs 的理由（為何「無限制」）

Postman 的付費與登入主要約束的是**雲端能力**（同步、團隊、雲端 Mock/Monitor、Vault、Governance、AI 等）。本工具只實作**不依賴雲端**的本地能力，因此天生不需要帳號、不需要付費、沒有配額。設計上移除了登入 / 訂閱 / 會員限制，所有本地功能無條件可用。

- **雙形態單檔**：提供 `pmrs`（CLI）與 `pmrs-gui`（純 Rust `egui/eframe` 桌面程式，無 WebView、免安裝）。
- **純本地檔案工作區**：JSON / JSONL 儲存，無資料庫、無雲端，可納入 Git。
- **8-Crate 並行 Workspace**：依 DDD 四層邊界拆分獨立 Crate，CLI 與 GUI 共用同一核心。

---

## 功能

- 任意 HTTP 方法；Header / Query / Body（raw / json / urlencoded / form-data / file / graphql）
- 變數 `{{name}}`；作用域 `cli vars > iteration data > environment > collection > globals`；動態變數
- 鑑權：Bearer / Basic / API Key（header 或 query）
- 集合 / 資料夾 / 請求樹；環境 / 全域變數；歷史記錄
- Collection Runner：多迭代、CSV/JSON 資料驅動、延遲、斷言統計、CI 退出碼
- 程式碼產生：13 種語言（curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift）
- 匯入：Postman v2.1/v2.0/v1、OpenAPI 3 / Swagger 2（JSON）、cURL、HAR；匯出：Postman Collection v2.1 / Environment
- 斷言：宣告式 + 常見 `pm.test(...)` 解析
- 協定：WebSocket（`pmrs ws`）、SSE、MQTT、GraphQL、本地 Mock（`pmrs mock`）、效能壓測（`pmrs perf`）
- 網路：代理、CA 憑證包、用戶端憑證、跳過校驗（`PMRS_INSECURE=1`）、逾時、重新導向、最大回應大小（`PMRS_MAX_RESPONSE_MB`）、持久 Cookie jar
- OAuth2：client_credentials / password / refresh_token / accessToken

## 技術棧與架構

| 層 | 技術 / 說明 |
|---|---|
| HTTP 用戶端 | `reqwest 0.12`（`rustls-tls`、`socks`、`cookies`，零 OpenSSL） |
| 即時協定 | `tungstenite 0.29`（WebSocket）+ 原生 SSE / MQTT / Mock |
| CLI / GUI | `clap 4` / `egui 0.29` + `eframe 0.29`（無 WebView） |
| 序列化與工具 | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` / `hmac` / `sha1` / `sha2` / `md-5` / `base64` |
| 發布建置 | Rust `edition = "2021"`、thin-LTO、`strip = "symbols"` |

```text
pmrs-cli (bin: pmrs)       pmrs-gui (bin: pmrs-gui)
       │                          ▼
       ▼                       pmrs-ui
pmrs-application ──► pmrs-script / pmrs-infra-http / pmrs-infra-realtime
                                  │
                                  ▼
                            pmrs-domain
```

### 為什麼按 Crate（套件）劃分 —— Cargo Workspace 多 Crate 並行

Cargo 以 **Crate（Package）** 為單位解析相依、排程並行編譯與增量快取，而非以單一 `.rs` 檔案或 `[[bin]]` 目標為單位。在單一 Crate 下，前端型別檢查基本單執行緒，改動一行就會重編整包。拆分為扁平寬 DAG 的 **Cargo Workspace**（最常見、ROI 最高的 Rust 建置最佳化）後，上游 Crate 一產出 `.rmeta`，下游 Crate 即可立即並行編譯。搭配 `default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]` 與分層 Profile（`[profile.dev]` 啟用 `debug = "line-tables-only"` 並預先最佳化相依、`[profile.release-fast]`、`[profile.release]` 使用 `thin LTO`），兼顧本地迭代與 CI 發布速度。

```mermaid
flowchart BT
    subgraph L0["L0: DDD 純領域層（1–2s .rmeta / 零網路與 GUI）"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: 4 路多核並行層"]
        pmrs_script["pmrs-script<br/>腳本與斷言引擎"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>拆自 330 KB gui.rs / 純 egui"]
    end

    subgraph L2["L2: 應用編排層"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: 實體隔離交付殼（default-members）"]
        pmrs_cli["pmrs-cli（bin: pmrs）<br/>僅 clap / 零 eframe"]
        pmrs_gui["pmrs-gui（bin: pmrs-gui）<br/>薄 eframe / 零 clap"]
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

| 層 / Crate | 隔離的重相依 / 解耦邊界 | 直接收益 |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 模型、`ResponseRecord`、變數、13 語言程式碼產生（零網路/GUI 相依） | 下沉 `ResponseRecord` 打破腳本/斷言對 `reqwest` 的反向等待鏈，約 1–2s 產出 `.rmeta` |
| `crates/pmrs-script` | pre-request 腳本與宣告式斷言引擎（純記憶體） | 與網路和 UI 解耦，4 路並行之一 |
| `crates/pmrs-infra-http` | `reqwest`（blocking/rustls/cookies/socks）、SSE、本地 JSON 儲存、HMAC/SHA/MD5 簽章 | 隔離 HTTP/TLS 重相依，4 路並行之一 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS、MQTT、本地 Mock 服務 | 與 HTTP 並行編譯不互擋，4 路並行之一 |
| `crates/pmrs-ui` | 自舊版 330 KB / 7,109 行 `gui.rs` 拆分；純 `egui` 面板/主題/狀態（無網路相依） | 移除單檔前端瓶頸，與腳本/網路層 4 路並行 |
| `crates/pmrs-application` | Runner、Postman/OpenAPI/cURL/HAR 匯入匯出、效能壓測；隔離 `serde_yaml`/`csv` | 將格式解析重相依限制於應用層 |
| `crates/pmrs-cli`（bin: `pmrs`） | `clap` derive CLI + 整合測試（**零 `eframe`/`egui` 相依**） | 消除單 Crate 陷阱：舊版 `Dockerfile` 執行 `--bin pmrs` 仍會下載編譯整套 `eframe`/`egui`/`glow`/`winit` |
| `crates/pmrs-gui`（bin: `pmrs-gui`） | 薄 `eframe` 視窗宿主 + `mpsc` 工作執行緒排程（**零 `clap` 相依**） | 實體隔離 CLI 與 GUI 交付殼 |

**增量與跨目標建置收益：**

- **Docker / CLI 100% 跳過 GUI 相依樹**：建置 `pmrs-cli` 或執行 `--bin pmrs` 不再下載或編譯 `eframe`/`egui`/`glow`/`winit`。
- **局部編輯高速增量**：修改 `pmrs-ui` 時完全跳過 `reqwest`、`tungstenite` 與 `clap`。
- **定向測試快速回饋**：`cargo test -p pmrs-cli` 或 `cargo test -p pmrs-script` 無需編譯 GUI 即可執行。
- **4 路扁平 DAG 並行**：`pmrs-domain` 產出 `.rmeta` 後，`pmrs-script`、`pmrs-infra-http`、`pmrs-infra-realtime` 與 `pmrs-ui` 同步並行編譯。

## 圖形介面（pmrs-gui）

以 **egui/eframe** 打造的桌面程式（純 Rust、單 exe、無需 WebView），中文介面並自動載入 CJK 字型；多分頁請求建立器、完整內容編輯器、環境編輯器、工具面板、回應面板、Postman 主控台、請求描述、**8 套主題**。

## 支援平台

| 平台 | 狀態 | 說明 |
|---|---|---|
| Windows x64 | ✅ 已建置驗證 | `pmrs-windows-x64.zip`、`pmrs-gui-windows-x64.zip` |
| macOS（Universal：arm64 + x86_64） | ✅ CI 建置 | `release.yml` 產出（或 `scripts/build-macos.sh`） |
| Linux x64 | ✅ CI 建置 | `release.yml` 產出（CLI + GUI，無 OpenSSL） |

## 建置

```bash
cargo build --release
# target/release/pmrs(.exe)      — 命令列
# target/release/pmrs-gui(.exe)  — 圖形介面
```

## 預編譯 / 跨平台產物

- **Releases**：<https://github.com/shuying-code/postman-rs/releases>
- **統一發布工作流**：`.github/workflows/release.yml`（`Release Build`）自動遞增 `vXX.XX.XX` 標籤，並行建置三平台產物與 GHCR CLI 映像，產生 `SHA256SUMS.txt`。

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## 使用

```bash
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs collection new "My API"; pmrs collection list
pmrs env new "dev"; pmrs env set <env.json> baseUrl https://api.test
pmrs import examples/openapi.json --format openapi
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
pmrs history list
```

## 設定

| 變數 | 作用 |
|---|---|
| `PMRS_HOME` | 工作區根目錄（預設 `~/.postman-rs`） |
| `PMRS_PROXY` | HTTP/SOCKS 代理 |
| `PMRS_CA_BUNDLE` | 自訂 CA 憑證（PEM） |
| `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` | 用戶端憑證與私鑰（mTLS） |
| `PMRS_INSECURE` | 設為 `1` 跳過 TLS 校驗 |
| `PMRS_CONNECT_TIMEOUT` | 連線逾時（秒） |
| `PMRS_MAX_REDIRECTS` | 最大重新導向次數（預設 10） |
| `PMRS_MAX_RESPONSE_MB` | 最大回應體大小（MB，`1..256`，預設 `16`） |
| `PMRS_GUI_THEME` | GUI 主題編號 `0..7` |
| `PMRS_GUI_SIDEBAR` | GUI 初始側欄頁 `0..5` |

## 工作區與資料目錄

預設 `~/.postman-rs`（Windows 為 `%USERPROFILE%\.postman-rs\`，可用 `PMRS_HOME` 覆寫），含 `collections/*.json`、`environments/*.json`、`exports/`、`cookies.json`、`gui_theme.txt`、`history.jsonl`。

## API / CLI 與後端概覽

16 組子命令：`send`、`request`、`run`、`import`、`export`、`codegen`、`collection`、`env`、`globals`、`history`、`ws`、`sse`、`mqtt`、`graphql`、`mock`、`perf`。

## 專案結構

已拆分為 **8-Crate 並行 Cargo Workspace**：`crates/pmrs-domain`、`crates/pmrs-script`、`crates/pmrs-infra-http`、`crates/pmrs-infra-realtime`、`crates/pmrs-application`、`crates/pmrs-ui`、`crates/pmrs-cli`、`crates/pmrs-gui`（+ `examples/`、`scripts/build-macos.sh`、`docs/`、`.github/workflows/release.yml`、`Dockerfile`）。

## 驗收

```bash
cargo test          # 單元 + 整合測試（crates/pmrs-cli/tests/integration.rs）
cargo build --release
```

## 常見問題（FAQ）

**Q：Windows 產物為何「安裝不了」？** 免安裝綠色單檔，直接雙擊 `pmrs-gui-windows-x64.exe` 即可。

**Q：怎麼換主題？** 頂欄「主題」下拉或 `PMRS_GUI_THEME=0..7`。

**Q：macOS 版本怎麼取得？** 在 Mac 執行 `scripts/build-macos.sh` 或使用 `.github/workflows/release.yml`。

## 問題回報（Issues）

<https://github.com/shuying-code/postman-rs/issues/new/choose>（提交前請閱讀 **[使用回饋指南](docs/FEEDBACK.md)**）。維護者通常**每週集中處理一次**。

## 更新摘要

- **8-Crate 並行 Workspace（v0.2.0）**、統一 **`.github/workflows/release.yml`**、原始碼逐行中文註解、P0–P3 功能增強與鍵值輸入框版面修復。詳見 [CHANGELOG.md](CHANGELOG.md)。

## 文件

| 檔案 | 內容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) | 簡體中文操作手冊 |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | macOS 打包說明 |
| [docs/14_键值输入框各占一半修复.md](docs/14_键值输入框各占一半修复.md) | 鍵值輸入框修復記錄 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/README.md](docs/README.md) | 文件索引 |
| [CHANGELOG.md](CHANGELOG.md) | 變更日誌 |

## 授權

MIT OR Apache-2.0。本專案為獨立實作，不包含 Postman 商標資產，僅做格式互通。
