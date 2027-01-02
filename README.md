<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>本地化 · 无账号 · 无付费 · 无会员限制的 Postman 风格 API 客户端</b><br />
  Rust CLI (<code>pmrs</code>) + 纯原生 <code>egui</code> 桌面 GUI (<code>pmrs-gui</code>)，兼容 Postman Collection v2.1 格式。</p>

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
    <a href="#-核心亮点"><b>核心亮点</b></a> ·
    <a href="#-架构设计"><b>架构设计</b></a> ·
    <a href="#-图形界面与多端产物"><b>GUI 与下载</b></a> ·
    <a href="#-快速开始"><b>快速开始</b></a> ·
    <a href="#-cli-与配置参考"><b>CLI 与配置</b></a> ·
    <a href="#-常见问题"><b>FAQ</b></a> ·
    <a href="#-参与贡献与反馈"><b>反馈</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 下载最新版</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/用户操作手册.md">📖 用户手册</a> ·
    <a href="CHANGELOG.md">📜 更新日志</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目录导航 / Table of Contents</kbd></summary>
  <ul>
  <li><a href="#-核心亮点">核心亮点</a></li>
  <li><a href="#-架构设计">架构设计</a></li>
  <li><a href="#-图形界面与多端产物">GUI 与下载</a></li>
  <li><a href="#-快速开始">快速开始</a></li>
  <li><a href="#-cli-与配置参考">CLI 与配置</a></li>
  <li><a href="#-常见问题">FAQ</a></li>
  <li><a href="#-参与贡献与反馈">反馈</a></li>
  <li><a href="#contributors-trends">贡献者与趋势</a></li>
  </ul>
</details>

---

> [!TIP]
> **零云端 · 零账号 · 零订阅 · 零遥测**  
> 本项目不连接 Postman 云端，不含登录、订阅、试用、Stripe、遥测。**所有本地能力对任何人无条件可用。**

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ 双形态单二进制（CLI + 零 WebView GUI）</h3>
      <p>提供无头 <code>pmrs</code> CLI 与纯 Rust <code>egui/eframe</code> 桌面端 <code>pmrs-gui</code>（免安装、无黑框、自动加载系统中文字体，8 套配色主题）。</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 兼容 Postman v2.1 · 纯本地文件</h3>
      <p>支持导入 Postman v2.1/v2.0/v1、OpenAPI 3/Swagger 2、cURL、HAR，并导出 v2.1；工作区位于 <code>~/.postman-rs</code>，纯 JSON/JSONL 可直接纳入 Git。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 变量体系 · 断言脚本 · Runner 压测</h3>
      <p>支持 <code>{{变量}}</code> 五级作用域递归解析、丰富动态变量、声明式断言与常见 <code>pm.test</code> / <code>pm.expect</code>、CSV/JSON 数据驱动 Runner 与 CI 退出码。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 多协议 · 13 语言代码生成</h3>
      <p>内置 HTTP/OAuth2、WebSocket、SSE、MQTT、GraphQL、本地 Mock 与性能压测；一键生成 cURL / Rust / Python / JS / Go / Java / Swift 等 13 语言代码。</p>
    </td>
  </tr>
</table>

---

## 🏗️ 架构设计

**DDD 四层架构与 8-Crate 并行 Cargo Workspace**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · 零 eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · 零 clap)"]
    UI["pmrs-ui (纯 egui 面板 / 8 套主题)"]
    APP["pmrs-application (Runner / 导入导出 / 压测)"]
    SCR["pmrs-script (pm.* 脚本 / 声明式断言)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / 存储)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / 变量 / 13 语言代码生成)"]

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

### 技术栈总览

| 层 / 类别 | 技术 / 说明 |
|---|---|
| HTTP 客户端 | `reqwest 0.12`（`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`，零 OpenSSL 依赖） |
| 实时协议 | `tungstenite 0.29`（`rustls-tls-webpki-roots`，WebSocket）+ 原生 SSE / MQTT / Mock |
| CLI / GUI 框架 | `clap 4`（`derive`）；`egui 0.29` / `eframe 0.29`（`glow` + 系统 CJK 字体，无 WebView） |
| 序列化与数据 | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| 认证与编码 | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| 容器镜像 | `Dockerfile`（`rust:1-slim` 构建 `pmrs` CLI，**100% 跳过 GUI 依赖树**） |

<details>
<summary><b>🧩 展开查看 8-Crate 编译拆分收益与目录结构</b></summary>

| 层 / Crate | 职责与隔离的重依赖 / 解耦边界 | 直接收益 |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 模型、`ResponseRecord`、变量、13 语言代码生成 | 零网络/GUI 依赖，约 1–2s 产出 `.rmeta` |
| `crates/pmrs-script` | pre-request 脚本与声明式断言引擎（纯内存） | 与网络和 UI 解耦，4 路并行之一 |
| `crates/pmrs-infra-http` | `reqwest`、SSE、本地 JSON 存储、签名工具 | 隔离 HTTP/TLS 重依赖 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS、MQTT、本地 Mock | 与 HTTP 层并行编译 |
| `crates/pmrs-ui` | 拆自旧版 330 KB `gui.rs`，纯 `egui` 面板/主题/状态 | 改界面跳过网络与 `clap` 重编 |
| `crates/pmrs-application` | Runner、导入导出、性能压测；隔离 `serde_yaml` / `csv` | 收敛格式解析重依赖 |
| `crates/pmrs-cli`（bin: `pmrs`） | `clap` CLI + 集成测试（**零 `eframe`/`egui`**） | Docker 构建跳过整套 GUI 依赖树 |
| `crates/pmrs-gui`（bin: `pmrs-gui`） | 薄 `eframe` 宿主 + 异步 `mpsc` 调度（**零 `clap`**） | 物理隔离 CLI/GUI 交付壳 |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          领域层：model / dto / variables / codegen
│   ├── pmrs-script/          脚本与断言：scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / 本地工作区存储
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / 导入导出 / 压测
│   ├── pmrs-ui/              egui UI 库与主题
│   ├── pmrs-cli/             CLI 入口（pmrs）与集成测试
│   └── pmrs-gui/             GUI 入口（pmrs-gui）
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    macOS 通用二进制构建脚本
├── docs/                     操作手册、分析、功能矩阵、架构映射与修复记录
├── .github/workflows/        统一发布工作流 (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

## 🖥️ 图形界面与多端产物

- **全中文多标签 GUI（`pmrs-gui`）**：左栏「集合 / 环境 / 全局 / 历史 / 工具 / 控制台」；右侧多标签请求构建器（支持 16 种 HTTP 方法、`none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`、授权、描述 Markdown、集合/文件夹继承语义）；响应区支持 JSON 语法高亮、美化、Cookies、断言测试与计时。
- **8 套配色主题**：0 Postman 浅色、1 Postman 深色、2 午夜蓝、3 石墨灰、4 暖沙、5 森林绿、6 樱粉、7 高对比（记忆于 `~/.postman-rs/gui_theme.txt`，可用 `PMRS_GUI_THEME=<0-7>` 覆盖）。

前往 [最新 Release](https://github.com/shuying-code/postman-rs/releases) 下载（含 `SHA256SUMS.txt`）：

| 平台 | 状态 | 预编译产物 |
|---|---|---|
| Windows x64 | ✅ 已构建验证 | `pmrs-windows-x64.zip`（CLI）· `pmrs-gui-windows-x64.zip`（GUI，免安装双击即开） |
| macOS（Universal: arm64 + x86_64） | ✅ CI 构建 | `pmrs-macos-universal.tar.gz`（含 CLI + GUI，ad-hoc 签名） |
| Linux x64 | ✅ CI 构建 | `pmrs-linux-x64.tar.gz`（含 CLI + GUI，无 OpenSSL 依赖） |
| Docker（CLI） | ✅ GHCR 发布 | `ghcr.io/shuying-code/postman-rs:latest` |

> macOS 首次运行若被 Gatekeeper 拦截：`xattr -d com.apple.quarantine ./pmrs-macos-universal`。

---

## 🚀 快速开始

### CLI 常用命令

```bash
# 1) 发送请求
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) 导入示例集合与环境
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) 运行集合（Runner，数据驱动 + 断言）
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) 生成代码
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Docker 容器直接运行 CLI
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### 源码构建（Rust 1.80+）

```bash
cargo build --release
# 产物: target/release/pmrs(.exe)     —— CLI
#       target/release/pmrs-gui(.exe) —— GUI

# macOS 通用二进制
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# 单元测试 + 本地 HTTP 集成测试
cargo test
```

---

## ⚙️ CLI 与配置参考

<details>
<summary><b>展开查看全部 16 组 CLI 子命令、环境变量、工作区结构与云端能力差异</b></summary>

### 16 组 CLI 子命令

| 命令 | 作用 | 常用参数 |
|---|---|---|
| `send <URL>` | 发送单条请求 | `-m`、`-H`、`-d`、`--body-type`、`-e`、`--save-history`、`--timeout` |
| `request` | 按名称运行集合中的请求 | 集合路径 + 请求名 + `-e` |
| `run <collection>` | Collection Runner | `-i` 迭代、`-d` CSV/JSON、`--delay`、`--folder`、`--bail`、`--report` |
| `import <file>` / `export <file>` | 导入 / 导出 v2.1 | `--format postman\|openapi\|curl\|har\|auto`、`--no-save` / `-o` |
| `codegen` | 生成 13 语言客户端代码 | `-l` 语言、`-c`/`-i`、`-u`/`-m` |
| `collection` / `env` / `globals` / `history` | 本地资产管理 | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | 实时与多协议调试 | WebSocket / Server-Sent Events / 明文 MQTT / GraphQL |
| `mock <collection>` / `perf` | 本地 Mock 与性能压测 | `--port`、`--delay` / `--iterations`、`--concurrency` |

> `codegen -l` 支持：`curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`。

### 环境变量与工作区

| 变量 | 作用 |
|---|---|
| `PMRS_HOME` | 工作区根目录（默认 `~/.postman-rs`，macOS/Linux 权限 `0700`/`0600`） |
| `PMRS_PROXY` | HTTP/SOCKS 代理（如 `http://127.0.0.1:7890`、`socks5h://127.0.0.1:1080`） |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | 自定义 CA、mTLS 客户端证书或跳过 TLS 校验 |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | 连接超时、最大重定向（默认 10）、最大响应体（`1..256` MB，默认 16） |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | GUI 主题、初始侧栏页、验收种子开关 |

```text
~/.postman-rs/
├── collections/*.json    # 集合
├── environments/*.json   # 环境
├── exports/              # GUI 默认导出目录
├── cookies.json          # 持久 Cookie jar
├── gui_theme.txt         # GUI 主题偏好
└── history.jsonl         # 请求历史
```

### 功能细则与有意不实现项

- 鉴权：Bearer / Basic / API Key（header 或 query）、OAuth2（`client_credentials` / `password` / `refresh_token` / `accessToken`）。
- 作用域：`cli vars > iteration data > environment > collection > globals`，内置大量 `{{$random*}}` 动态变量。
- 有意不实现：完整 JS 脚本引擎（Hermes `pm.*` 全量）、Socket.IO / gRPC 工作台、云端同步/协作/Mock/Vault/AI 等付费云端能力。

</details>

---

## ❓ 常见问题

<details>
<summary><b>Windows 产物为什么“安装不了”？</b></summary>
本项目是**免安装的绿色单文件程序**，没有安装向导。直接双击 `pmrs-gui-windows-x64.exe` 即可运行；若被 SmartScreen 拦截，点“更多信息 → 仍要运行”。
</details>

<details>
<summary><b>怎么换主题 / 背景？</b></summary>
顶栏右侧「主题」下拉可选 8 套配色，自动记忆；也可用 `PMRS_GUI_THEME=0..7` 强制指定。
</details>

<details>
<summary><b>macOS 版本怎么获得？</b></summary>
macOS 的 Mach-O 二进制无法在 Windows 上直接交叉编译，请在 Mac 真机运行 `scripts/build-macos.sh` 或直接从 [Releases](https://github.com/shuying-code/postman-rs/releases) 下载 CI 产出。
</details>

---

## 📚 文档与许可

<details>
<summary><b>展开查看完整文档索引（操作手册 / 架构 / 14 篇研发记录）</b></summary>

| 文档 | 内容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 完整用户操作手册（中 / 英） |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | 逆向主报告 |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | 功能矩阵、限制去除与架构映射 |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | 验收与差距核对 |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | 功能增强与修复记录 |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | macOS 打包、反馈与索引 |

</details>

## 🤝 参与贡献与反馈

欢迎前往 [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) 反馈问题（维护者通常每周集中处理一次），提交前请阅读 [使用反馈指南](docs/FEEDBACK.md)。

- 📜 [更新日志](CHANGELOG.md) · 🤝 [贡献指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行为准则](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 贡献者与趋势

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
  <p>⭐ 如果 <b>postman-rs</b> 对你有帮助，欢迎点一颗 Star 支持开源开发！</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回顶部</a>)</p>
