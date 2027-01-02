<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>ローカル完結・アカウント不要・完全無料・制限なしの Postman 風 API クライアント</b><br />
  Rust CLI (<code>pmrs</code>) + 純ネイティブ <code>egui</code> デスクトップ GUI (<code>pmrs-gui</code>)、Postman Collection v2.1 互換。</p>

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
    <a href="#highlights"><b>主な特徴</b></a> ·
    <a href="#architecture"><b>アーキテクチャ</b></a> ·
    <a href="#gui-releases"><b>GUI・ダウンロード</b></a> ·
    <a href="#quick-start"><b>クイックスタート</b></a> ·
    <a href="#cli-config"><b>CLI・設定</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>フィードバック</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 最新版をダウンロード</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Issue を作成</a> ·
    <a href="docs/用户操作手册.md">📖 ユーザーマニュアル</a> ·
    <a href="CHANGELOG.md">📜 更新履歴</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目次</kbd></summary>
  <ul>
  <li><a href="#highlights">主な特徴</a></li>
  <li><a href="#architecture">アーキテクチャ</a></li>
  <li><a href="#gui-releases">GUI・ダウンロード</a></li>
  <li><a href="#quick-start">クイックスタート</a></li>
  <li><a href="#cli-config">CLI・設定</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">フィードバック</a></li>
  <li><a href="#contributors-trends">コントリビューターとトレンド</a></li>
  </ul>
</details>

---

> [!TIP]
> **ゼロクラウド · ゼロアカウント · ゼロ課金 · ゼロテレメトリ**  
> 本プロジェクトは Postman クラウドへ一切接続せず、ログイン・サブスクリプション・試用・Stripe・テレメトリを含みません。**すべてのローカル機能を誰でも無条件に利用できます。**

---

<a id="highlights"></a>
## ✨ 主な特徴

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ 2形態の単一バイナリ（CLI + ゼロ WebView GUI）</h3>
      <p>ヘッドレス <code>pmrs</code> CLI と純 Rust 製 <code>egui/eframe</code> デスクトップアプリ <code>pmrs-gui</code>（インストール不要・コンソール非表示・システム CJK フォント自動読込・8種のテーマ）を提供。</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Postman v2.1 互換 · 純ローカルファイル</h3>
      <p>Postman v2.1/v2.0/v1、OpenAPI 3/Swagger 2、cURL、HAR のインポートと v2.1 エクスポートに対応。ワークスペースは <code>~/.postman-rs</code> に JSON/JSONL で保存され Git 管理が容易です。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 変数体系 · アサーション · Runner 負荷テスト</h3>
      <p><code>{{変数}}</code> の5段階スコープ再帰解決、豊富な動的変数、宣言的アサーションおよび一般的な <code>pm.test</code> / <code>pm.expect</code>、CSV/JSON データ駆動 Runner と CI 終了コードに対応。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 マルチプロトコル · 13言語コード生成</h3>
      <p>HTTP/OAuth2、WebSocket、SSE、MQTT、GraphQL、ローカル Mock、性能テストを内蔵。cURL / Rust / Python / JS / Go / Java / Swift など 13言語のコードをワンクリック生成。</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ アーキテクチャ設計

**4層 DDD アーキテクチャと 8-Crate 並列 Cargo Workspace**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · eframe なし)"]
    GUI["pmrs-gui (bin: pmrs-gui · clap なし)"]
    UI["pmrs-ui (純 egui パネル / 8 テーマ)"]
    APP["pmrs-application (Runner / 入出力 / 負荷テスト)"]
    SCR["pmrs-script (pm.* スクリプト / 宣言的アサーション)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / ストレージ)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / 変数 / 13言語コード生成)"]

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

### 技術スタック概要

| レイヤー / カテゴリ | 技術 / 説明 |
|---|---|
| HTTP クライアント | `reqwest 0.12`（`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`、OpenSSL 非依存） |
| リアルタイムプロトコル | `tungstenite 0.29`（`rustls-tls-webpki-roots`、WebSocket）+ ネイティブ SSE / MQTT / Mock |
| CLI / GUI フレームワーク | `clap 4`（`derive`）；`egui 0.29` / `eframe 0.29`（`glow` + システム CJK フォント、WebView なし） |
| シリアライズ・データ | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| 認証・エンコード | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| コンテナイメージ | `Dockerfile`（`rust:1-slim` で `pmrs` CLI をビルド、**GUI 依存ツリーを 100% スキップ**） |

<details>
<summary><b>🧩 8-Crate 分割のビルドメリットとディレクトリ構成を表示</b></summary>

| レイヤー / Crate | 責務と隔離された重い依存関係 | 直接的なメリット |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 モデル、`ResponseRecord`、変数、13言語コード生成 | ネットワーク/GUI 依存ゼロ、約1–2秒で `.rmeta` 生成 |
| `crates/pmrs-script` | pre-request スクリプトと宣言的アサーションエンジン（インメモリ） | ネットワーク・UI から分離、4並列の1つ |
| `crates/pmrs-infra-http` | `reqwest`、SSE、ローカル JSON ストレージ、署名ユーティリティ | 重い HTTP/TLS 依存を隔離 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS、MQTT、ローカル Mock | HTTP 層と並列コンパイル |
| `crates/pmrs-ui` | 旧330 KB `gui.rs` から分離した純 `egui` パネル/テーマ/状態 | UI 変更時にネットワークと `clap` の再ビルドを回避 |
| `crates/pmrs-application` | Runner、入出力、負荷テスト；`serde_yaml` / `csv` を隔離 | フォーマット解析の重い依存を集約 |
| `crates/pmrs-cli`（bin: `pmrs`） | `clap` CLI + 結合テスト（**`eframe`/`egui` ゼロ**） | Docker ビルドで GUI 依存ツリー全体をスキップ |
| `crates/pmrs-gui`（bin: `pmrs-gui`） | 薄い `eframe` ホスト + 非同期 `mpsc` 制御（**`clap` ゼロ**） | CLI/GUI 配布シェルを物理的に分離 |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          ドメイン層: model / dto / variables / codegen
│   ├── pmrs-script/          スクリプト・アサーション: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / ローカルワークスペース保存
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / 入出力 / 負荷テスト
│   ├── pmrs-ui/              egui UI ライブラリ・テーマ
│   ├── pmrs-cli/             CLI エントリポイント (pmrs) と結合テスト
│   └── pmrs-gui/             GUI エントリポイント (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    macOS ユニバーサルバイナリビルドスクリプト
├── docs/                     操作マニュアル、分析、機能マトリクス、設計対応、修正記録
├── .github/workflows/        統合リリースワークフロー (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ GUI と各プラットフォーム向け配布物

- **マルチタブ GUI（`pmrs-gui`、中国語UI）**：左サイドバーに「コレクション / 環境 / グローバル / 履歴 / ツール / コンソール」。右側にマルチタブのリクエストビルダー（16種の HTTP メソッド、`none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`、認証、Markdown 説明、コレクション/フォルダ継承）。レスポンス領域は JSON ハイライト、整形、Cookies、アサーション結果、計測時間に対応。
- **8種のカラーテーマ**：0 Postman ライト、1 Postman ダーク、2 ミッドナイトブルー、3 グラファイト、4 ウォームサンド、5 フォレストグリーン、6 サクラピンク、7 ハイコントラスト（`~/.postman-rs/gui_theme.txt` に保存、`PMRS_GUI_THEME=<0-7>` で上書き可）。

[最新 Release](https://github.com/shuying-code/postman-rs/releases) からダウンロード（`SHA256SUMS.txt` 同梱）：

| プラットフォーム | 状態 | ビルド済み配布物 |
|---|---|---|
| Windows x64 | ✅ ビルド検証済 | `pmrs-windows-x64.zip`（CLI）· `pmrs-gui-windows-x64.zip`（GUI、ポータブル） |
| macOS（Universal: arm64 + x86_64） | ✅ CI ビルド | `pmrs-macos-universal.tar.gz`（CLI + GUI、ad-hoc 署名） |
| Linux x64 | ✅ CI ビルド | `pmrs-linux-x64.tar.gz`（CLI + GUI、OpenSSL 非依存） |
| Docker（CLI） | ✅ GHCR 公開 | `ghcr.io/shuying-code/postman-rs:latest` |

> macOS 初回起動時に Gatekeeper にブロックされた場合：`xattr -d com.apple.quarantine ./pmrs-macos-universal`。

---

<a id="quick-start"></a>
## 🚀 クイックスタート

### よく使う CLI コマンド

```bash
# 1) リクエスト送信
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) サンプルのコレクションと環境をインポート
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) コレクション実行（Runner、データ駆動 + アサーション）
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) コード生成
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Docker コンテナで直接 CLI を実行
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### ソースからビルド（Rust 1.80+）

```bash
cargo build --release
# 成果物: target/release/pmrs(.exe)     —— CLI
#         target/release/pmrs-gui(.exe) —— GUI

# macOS ユニバーサルバイナリ
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# 単体テスト + ローカル HTTP 結合テスト
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ CLI・設定リファレンス

<details>
<summary><b>全16グループの CLI サブコマンド・環境変数・ワークスペース構成・クラウド機能差を表示</b></summary>

### 16グループの CLI サブコマンド

| コマンド | 用途 | 主なオプション |
|---|---|---|
| `send <URL>` | 単一リクエスト送信 | `-m`、`-H`、`-d`、`--body-type`、`-e`、`--save-history`、`--timeout` |
| `request` | コレクション内のリクエストを名前指定で実行 | コレクションパス + リクエスト名 + `-e` |
| `run <collection>` | Collection Runner | `-i` 反復、`-d` CSV/JSON、`--delay`、`--folder`、`--bail`、`--report` |
| `import <file>` / `export <file>` | v2.1 インポート / エクスポート | `--format postman\|openapi\|curl\|har\|auto`、`--no-save` / `-o` |
| `codegen` | 13言語クライアントコード生成 | `-l` 言語、`-c`/`-i`、`-u`/`-m` |
| `collection` / `env` / `globals` / `history` | ローカル資産管理 | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | リアルタイム・マルチプロトコルデバッグ | WebSocket / Server-Sent Events / 平文 MQTT / GraphQL |
| `mock <collection>` / `perf` | ローカル Mock と性能テスト | `--port`、`--delay` / `--iterations`、`--concurrency` |

> `codegen -l` 対応言語：`curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`。

### 環境変数とワークスペース

| 変数 | 説明 |
|---|---|
| `PMRS_HOME` | ワークスペースルート（既定 `~/.postman-rs`、macOS/Linux 権限 `0700`/`0600`） |
| `PMRS_PROXY` | HTTP/SOCKS プロキシ（例: `http://127.0.0.1:7890`、`socks5h://127.0.0.1:1080`） |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | カスタム CA、mTLS クライアント証明書、または TLS 検証スキップ |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | 接続タイムアウト、最大リダイレクト（既定 10）、最大レスポンスサイズ（`1..256` MB、既定 16） |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | GUI テーマ、初期サイドバータブ、デモデータ切替 |

```text
~/.postman-rs/
├── collections/*.json    # コレクション
├── environments/*.json   # 環境
├── exports/              # GUI 既定エクスポート先
├── cookies.json          # 永続 Cookie jar
├── gui_theme.txt         # GUI テーマ設定
└── history.jsonl         # リクエスト履歴
```

### 機能詳細と意図的に未実装の項目

- 認証：Bearer / Basic / API Key（header または query）、OAuth2（`client_credentials` / `password` / `refresh_token` / `accessToken`）。
- スコープ優先順位：`cli vars > iteration data > environment > collection > globals`。多数の `{{$random*}}` 動的変数を内蔵。
- 意図的に未実装：完全な JS スクリプトエンジン（Hermes `pm.*` 全体）、Socket.IO / gRPC ワークベンチ、クラウド同期・共同編集・クラウド Mock・Vault・AI などの有料クラウド機能。

</details>

---

<a id="faq"></a>
## ❓ よくある質問

<details>
<summary><b>Windows 版が「インストールできない」のはなぜですか？</b></summary>
本プロジェクトは**インストール不要のポータブル単一実行ファイル**であり、インストーラーはありません。`pmrs-gui-windows-x64.exe` をダブルクリックするだけで起動します。SmartScreen が表示された場合は「詳細情報 → 実行」をクリックしてください。
</details>

<details>
<summary><b>テーマや背景色を変更するには？</b></summary>
上部バー右側の「テーマ」ドロップダウンから8種の配色を選択できます（自動保存）。`PMRS_GUI_THEME=0..7` で強制指定も可能です。
</details>

<details>
<summary><b>macOS 版はどうすれば入手できますか？</b></summary>
macOS の Mach-O バイナリは Windows 上から直接クロスコンパイルできません。Mac 実機で `scripts/build-macos.sh` を実行するか、[Releases](https://github.com/shuying-code/postman-rs/releases) から CI 成果物をダウンロードしてください。
</details>

---

<a id="docs"></a>
## 📚 ドキュメント・ライセンス

<details>
<summary><b>完全なドキュメント一覧を展開（操作マニュアル / アーキテクチャ / 14本の開発記録）</b></summary>

| ドキュメント | 内容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 完全なユーザー操作マニュアル（中 / 英） |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | リバースエンジニアリング主報告書 |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | 機能マトリクス、制限除去、アーキテクチャ対応 |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | 検収報告と差分監査 |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | 機能強化と修正記録 |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | macOS パッケージング、フィードバック、目次 |

</details>

<a id="community"></a>
## 🤝 コントリビューション・フィードバック

不具合報告や要望は [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) へお寄せください（通常週1回まとめて対応）。投稿前に [フィードバックガイド](docs/FEEDBACK.md) をご一読ください。

- 📜 [更新履歴](CHANGELOG.md) · 🤝 [コントリビュートガイド](CONTRIBUTING.md) · 🔐 [セキュリティポリシー](SECURITY.md) · ⚖️ [行動規範](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 コントリビューターとトレンド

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
  <p>⭐ <b>postman-rs</b> が役に立ったら、ぜひ Star でオープンソース開発を応援してください！</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">他のオープンソースプロジェクト (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ トップに戻る</a>)</p>
