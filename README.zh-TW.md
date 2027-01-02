<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>本地化 · 免帳號 · 免付費 · 無會員限制的 Postman 風格 API 客戶端</b><br />
  Rust CLI (<code>pmrs</code>) + 純原生 <code>egui</code> 桌面 GUI (<code>pmrs-gui</code>)，相容 Postman Collection v2.1 格式。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>核心亮點</b></a> ·
    <a href="#architecture"><b>架構設計</b></a> ·
    <a href="#gui-releases"><b>GUI 與下載</b></a> ·
    <a href="#quick-start"><b>快速開始</b></a> ·
    <a href="#cli-config"><b>CLI 與設定</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>回饋</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 下載最新版</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/用户操作手册.md">📖 使用手冊</a> ·
    <a href="CHANGELOG.md">📜 更新日誌</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目錄導覽</kbd></summary>
  <ul>
  <li><a href="#highlights">核心亮點</a></li>
  <li><a href="#architecture">架構設計</a></li>
  <li><a href="#gui-releases">GUI 與下載</a></li>
  <li><a href="#quick-start">快速開始</a></li>
  <li><a href="#cli-config">CLI 與設定</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">回饋</a></li>
  <li><a href="#contributors-trends">貢獻者與趨勢</a></li>
  </ul>
</details>

---

> [!TIP]
> **零雲端 · 零帳號 · 零訂閱 · 零遙測**  
> 本專案不連線 Postman 雲端，不含登入、訂閱、試用、Stripe、遙測。**所有本地能力對任何人無條件開放使用。**

---

<a id="highlights"></a>
## ✨ 核心亮點

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ 雙形態單一執行檔（CLI + 零 WebView GUI）</h3>
      <p>提供無頭 <code>pmrs</code> CLI 與純 Rust <code>egui/eframe</code> 桌面端 <code>pmrs-gui</code>（免安裝、無主控台黑框、自動載入系統中文字型，8 套配色主題）。</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 相容 Postman v2.1 · 純本地檔案</h3>
      <p>支援匯入 Postman v2.1/v2.0/v1、OpenAPI 3/Swagger 2、cURL、HAR，並匯出 v2.1；工作區位於 <code>~/.postman-rs</code>，純 JSON/JSONL 可直接納入 Git。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 變數體系 · 斷言腳本 · Runner 壓測</h3>
      <p>支援 <code>{{變數}}</code> 五級作用域遞迴解析、豐富動態變數、宣告式斷言與常見 <code>pm.test</code> / <code>pm.expect</code>、CSV/JSON 資料驅動 Runner 與 CI 結束碼。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 多協定 · 13 語言程式碼產生</h3>
      <p>內建 HTTP/OAuth2、WebSocket、SSE、MQTT、GraphQL、本地 Mock 與效能壓測；一鍵產生 cURL / Rust / Python / JS / Go / Java / Swift 等 13 語言程式碼。</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ 架構設計

**DDD 四層架構與 8-Crate 平行 Cargo Workspace**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · 零 eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · 零 clap)"]
    UI["pmrs-ui (純 egui 面板 / 8 套主題)"]
    APP["pmrs-application (Runner / 匯入匯出 / 壓測)"]
    SCR["pmrs-script (pm.* 腳本 / 宣告式斷言)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / 儲存)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / 變數 / 13 語言程式碼產生)"]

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

### 技術堆疊總覽

| 層 / 類別 | 技術 / 說明 |
|---|---|
| HTTP 客戶端 | `reqwest 0.12`（`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`，零 OpenSSL 相依） |
| 即時協定 | `tungstenite 0.29`（`rustls-tls-webpki-roots`，WebSocket）+ 原生 SSE / MQTT / Mock |
| CLI / GUI 框架 | `clap 4`（`derive`）；`egui 0.29` / `eframe 0.29`（`glow` + 系統 CJK 字型，無 WebView） |
| 序列化與資料 | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| 認證與編碼 | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| 容器映像 | `Dockerfile`（`rust:1-slim` 建置 `pmrs` CLI，**100% 略過 GUI 相依樹**） |

<details>
<summary><b>🧩 展開檢視 8-Crate 編譯拆分收益與目錄結構</b></summary>

| 層 / Crate | 職責與隔離的重相依 / 解耦邊界 | 直接收益 |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 模型、`ResponseRecord`、變數、13 語言程式碼產生 | 零網路/GUI 相依，約 1–2s 產出 `.rmeta` |
| `crates/pmrs-script` | pre-request 腳本與宣告式斷言引擎（純記憶體） | 與網路和 UI 解耦，4 路平行之一 |
| `crates/pmrs-infra-http` | `reqwest`、SSE、本地 JSON 儲存、簽章工具 | 隔離 HTTP/TLS 重相依 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS、MQTT、本地 Mock | 與 HTTP 層平行編譯 |
| `crates/pmrs-ui` | 拆自舊版 330 KB `gui.rs`，純 `egui` 面板/主題/狀態 | 修改介面略過網路與 `clap` 重編 |
| `crates/pmrs-application` | Runner、匯入匯出、效能壓測；隔離 `serde_yaml` / `csv` | 收斂格式解析重相依 |
| `crates/pmrs-cli`（bin: `pmrs`） | `clap` CLI + 整合測試（**零 `eframe`/`egui`**） | Docker 建置略過整套 GUI 相依樹 |
| `crates/pmrs-gui`（bin: `pmrs-gui`） | 薄 `eframe` 宿主 + 非同步 `mpsc` 排程（**零 `clap`**） | 實體隔離 CLI/GUI 交付外殼 |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          領域層：model / dto / variables / codegen
│   ├── pmrs-script/          腳本與斷言：scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / 本地工作區儲存
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / 匯入匯出 / 壓測
│   ├── pmrs-ui/              egui UI 函式庫與主題
│   ├── pmrs-cli/             CLI 入口（pmrs）與整合測試
│   └── pmrs-gui/             GUI 入口（pmrs-gui）
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    macOS 通用二進位建置腳本
├── docs/                     操作手冊、分析、功能矩陣、架構對應與修復紀錄
├── .github/workflows/        統一發布工作流程 (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ 圖形介面與多端產物

- **全中文多分頁 GUI（`pmrs-gui`）**：左欄「集合 / 環境 / 全域 / 歷史 / 工具 / 主控台」；右側多分頁請求建構器（支援 16 種 HTTP 方法、`none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`、授權、描述 Markdown、集合/資料夾繼承語意）；回應區支援 JSON 語法突顯、美化、Cookies、斷言測試與計時。
- **8 套配色主題**：0 Postman 淺色、1 Postman 深色、2 午夜藍、3 石墨灰、4 暖沙、5 森林綠、6 櫻粉、7 高對比（記憶於 `~/.postman-rs/gui_theme.txt`，可用 `PMRS_GUI_THEME=<0-7>` 覆寫）。

前往 [最新 Release](https://github.com/shuying-code/postman-rs/releases) 下載（含 `SHA256SUMS.txt`）：

| 平台 | 狀態 | 預編譯產物 |
|---|---|---|
| Windows x64 | ✅ 已建置驗證 | `pmrs-windows-x64.zip`（CLI）· `pmrs-gui-windows-x64.zip`（GUI，免安裝雙擊即開） |
| macOS（Universal: arm64 + x86_64） | ✅ CI 建置 | `pmrs-macos-universal.tar.gz`（含 CLI + GUI，ad-hoc 簽章） |
| Linux x64 | ✅ CI 建置 | `pmrs-linux-x64.tar.gz`（含 CLI + GUI，無 OpenSSL 相依） |
| Docker（CLI） | ✅ GHCR 發布 | `ghcr.io/shuying-code/postman-rs:latest` |

> macOS 首次執行若被 Gatekeeper 攔截：`xattr -d com.apple.quarantine ./pmrs-macos-universal`。

---

<a id="quick-start"></a>
## 🚀 快速開始

### CLI 常用指令

```bash
# 1) 發送請求
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) 匯入範例集合與環境
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) 執行集合（Runner，資料驅動 + 斷言）
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) 產生程式碼
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Docker 容器直接執行 CLI
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### 原始碼建置（Rust 1.80+）

```bash
cargo build --release
# 產物: target/release/pmrs(.exe)     —— CLI
#       target/release/pmrs-gui(.exe) —— GUI

# macOS 通用二進位
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# 單元測試 + 本地 HTTP 整合測試
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ CLI 與設定參考

<details>
<summary><b>展開檢視全部 16 組 CLI 子指令、環境變數、工作區結構與雲端能力差異</b></summary>

### 16 組 CLI 子指令

| 指令 | 作用 | 常用參數 |
|---|---|---|
| `send <URL>` | 發送單條請求 | `-m`、`-H`、`-d`、`--body-type`、`-e`、`--save-history`、`--timeout` |
| `request` | 依名稱執行集合中的請求 | 集合路徑 + 請求名稱 + `-e` |
| `run <collection>` | Collection Runner | `-i` 迭代、`-d` CSV/JSON、`--delay`、`--folder`、`--bail`、`--report` |
| `import <file>` / `export <file>` | 匯入 / 匯出 v2.1 | `--format postman\|openapi\|curl\|har\|auto`、`--no-save` / `-o` |
| `codegen` | 產生 13 語言客戶端程式碼 | `-l` 語言、`-c`/`-i`、`-u`/`-m` |
| `collection` / `env` / `globals` / `history` | 本地資產管理 | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | 即時與多協定除錯 | WebSocket / Server-Sent Events / 明文 MQTT / GraphQL |
| `mock <collection>` / `perf` | 本地 Mock 與效能壓測 | `--port`、`--delay` / `--iterations`、`--concurrency` |

> `codegen -l` 支援：`curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`。

### 環境變數與工作區

| 變數 | 作用 |
|---|---|
| `PMRS_HOME` | 工作區根目錄（預設 `~/.postman-rs`，macOS/Linux 權限 `0700`/`0600`） |
| `PMRS_PROXY` | HTTP/SOCKS 代理（如 `http://127.0.0.1:7890`、`socks5h://127.0.0.1:1080`） |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | 自訂 CA、mTLS 客戶端憑證或略過 TLS 驗證 |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | 連線逾時、最大重新導向（預設 10）、最大回應本文（`1..256` MB，預設 16） |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | GUI 主題、初始側欄分頁、驗收種子開關 |

```text
~/.postman-rs/
├── collections/*.json    # 集合
├── environments/*.json   # 環境
├── exports/              # GUI 預設匯出目錄
├── cookies.json          # 持久 Cookie jar
├── gui_theme.txt         # GUI 主題偏好
└── history.jsonl         # 請求歷史
```

### 功能細則與刻意不實作項目

- 驗證：Bearer / Basic / API Key（header 或 query）、OAuth2（`client_credentials` / `password` / `refresh_token` / `accessToken`）。
- 作用域：`cli vars > iteration data > environment > collection > globals`，內建大量 `{{$random*}}` 動態變數。
- 刻意不實作：完整 JS 腳本引擎（Hermes `pm.*` 全量）、Socket.IO / gRPC 工作台、雲端同步/協作/Mock/Vault/AI 等付費雲端能力。

</details>

---

<a id="faq"></a>
## ❓ 常見問題

<details>
<summary><b>Windows 產物為什麼「無法安裝」？</b></summary>
本專案是**免安裝的綠色單檔程式**，沒有安裝精靈。直接雙擊 `pmrs-gui-windows-x64.exe` 即可執行；若被 SmartScreen 攔截，點「其他資訊 → 仍要執行」。
</details>

<details>
<summary><b>怎麼換主題 / 背景？</b></summary>
頂欄右側「主題」下拉選單可選 8 套配色，自動記憶；也可用 `PMRS_GUI_THEME=0..7` 強制指定。
</details>

<details>
<summary><b>macOS 版本怎麼取得？</b></summary>
macOS 的 Mach-O 二進位檔無法在 Windows 上直接交叉編譯，請在 Mac 實機執行 `scripts/build-macos.sh` 或直接從 [Releases](https://github.com/shuying-code/postman-rs/releases) 下載 CI 產物。
</details>

---

<a id="docs"></a>
## 📚 文件與授權

<details>
<summary><b>展開檢視完整文件索引（操作手冊 / 架構 / 14 篇研發紀錄）</b></summary>

| 文件 | 內容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 完整使用者操作手冊（中 / 英） |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | 逆向主報告 |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | 功能矩陣、限制去除與架構對應 |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | 驗收與差距核對 |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | 功能增強與修復紀錄 |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | macOS 打包、回饋與索引 |

</details>

<a id="community"></a>
## 🤝 參與貢獻與回饋

歡迎前往 [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) 回饋問題（維護者通常每週集中處理一次），提交前請閱讀 [使用回饋指南](docs/FEEDBACK.md)。

- 📜 [更新日誌](CHANGELOG.md) · 🤝 [貢獻指南](CONTRIBUTING.md) · 🔐 [安全性政策](SECURITY.md) · ⚖️ [行為準則](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 貢獻者與趨勢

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
  <p>⭐ 如果 <b>postman-rs</b> 對你有幫助，歡迎點一顆 Star 支持開源開發！</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多開源專案 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回頂部</a>)</p>
