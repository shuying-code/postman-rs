<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

Rust で書かれた **ローカル・アカウント不要・無料・会員制限なし** の Postman 風 API クライアント。**Postman Collection v2.1** 互換、クロスプラットフォーム単一バイナリ（Windows / macOS / Linux）。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Postman クラウドには接続せず、ログイン・購読・試用・Stripe・テレメトリを含みません。

---

## postman-rs を選ぶ理由（なぜ「無制限」なのか）

Postman の有料制限は主に**クラウド機能**に対するものです。本ツールは**クラウド非依存のローカル**機能のみを実装しているため、アカウント・課金・クォータが不要です。

- **CLI + GUI 単一バイナリ**（`pmrs` / `pmrs-gui`、WebView 不要）。
- **8-Crate 並列 Workspace**：DDD 4 層境界で分割し、CLI と GUI でコアを共有。

---

## 機能

全 HTTP メソッド、変数 `{{name}}` と動的変数、Bearer/Basic/API Key/OAuth2、コレクション/環境/グローバル/履歴、Collection Runner、13 言語コード生成、インポート（Postman v1/v2.0/v2.1・OpenAPI 3・cURL・HAR）、エクスポート v2.1、宣言的アサーション＋`pm.test` 解析、WebSocket/SSE/MQTT/GraphQL/Mock/負荷テスト、プロキシ・mTLS・Cookie jar。

## 技術スタックとアーキテクチャ

| 層 | 技術 |
|---|---|
| HTTP / リアルタイム | `reqwest 0.12`（`rustls`、OpenSSL 不要）、`tungstenite 0.29` |
| CLI / GUI | `clap 4`、`egui 0.29` / `eframe 0.29` |
| ビルド | Rust `edition = "2021"`、thin-LTO、`strip = "symbols"` |

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

### なぜ Crate 単位で分割するのか — Cargo Workspace マルチ Crate 並列ビルド

Cargo は `.rs` ファイルや `[[bin]]` ターゲットではなく、**Crate（Package）** 単位で依存関係を解決し、並列コンパイルと増分キャッシュを制御します。単一 Crate ではフロントエンド検査がほぼシングルスレッドで走り、1 行の修正で全体が再ビルドされます。広くフラットな DAG の **Cargo Workspace**（最も一般的で ROI の高い手法）に分割することで、上流 Crate が `.rmeta` を出力した直後から下流 Crate が並列コンパイルを開始できます。`default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]` と階層 Profile（`[profile.dev]` の `debug = "line-tables-only"` と依存の事前最適化、`[profile.release-fast]`、`[profile.release]` の `thin LTO`）を組み合わせ、開発とリリースの両方を高速化しています。

```mermaid
flowchart BT
    subgraph L0["L0: DDD 純粋ドメイン層（1–2s .rmeta / ネット・GUI ゼロ）"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: 4 並列マルチコア層"]
        pmrs_script["pmrs-script<br/>スクリプト・アサーション"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>330 KB gui.rs 分割 / 純 egui"]
    end

    subgraph L2["L2: アプリケーションオーケストレーション"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: 物理分離された配布シェル（default-members）"]
        pmrs_cli["pmrs-cli（bin: pmrs）<br/>clap のみ / eframe ゼロ"]
        pmrs_gui["pmrs-gui（bin: pmrs-gui）<br/>薄い eframe / clap ゼロ"]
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

| 層 / Crate | 分離した重い依存・疎結合の境界 | 直接的な効果 |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 モデル、`ResponseRecord`、変数、13 言語コード生成（ネットワーク/GUI ゼロ） | `ResponseRecord` を下位層へ下げ、`reqwest` への逆待ちを解消。約 1–2 秒で `.rmeta` 生成 |
| `crates/pmrs-script` | pre-request スクリプト・宣言的アサーション（純メモリ） | ネットワーク・UI から完全分離、4 並列の 1 枝 |
| `crates/pmrs-infra-http` | `reqwest`（blocking/rustls/cookies/socks）、SSE、ローカル JSON 保存、HMAC/SHA/MD5 署名 | HTTP/TLS の重い依存を隔離、4 並列の 1 枝 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS、MQTT、ローカル Mock サーバー | HTTP と互いにブロックせず並列ビルド、4 並列の 1 枝 |
| `crates/pmrs-ui` | 旧 330 KB / 7,109 行の `gui.rs` から分割。純 `egui` パネル/テーマ/状態（ネットワークゼロ） | 巨大単一ファイルのボトルネックを解消し、4 並列ビルド |
| `crates/pmrs-application` | Runner、Postman/OpenAPI/cURL/HAR 入出力、負荷テスト（`serde_yaml`/`csv` を隔離） | パーサー依存を下位層へ漏らさない |
| `crates/pmrs-cli`（bin: `pmrs`） | `clap` derive CLI + 結合テスト（**`eframe`/`egui` 依存ゼロ**） | 単一 Crate の罠を解消：旧 `Dockerfile` の `--bin pmrs` は全 GUI 依存を取得・ビルドしていた |
| `crates/pmrs-gui`（bin: `pmrs-gui`） | 薄い `eframe` ホスト + `mpsc` ワーカー（**`clap` 依存ゼロ**） | CLI と GUI の配布シェルを物理分離 |

**増分・クロスビルド上の利点：**

- **Docker / CLI で GUI 依存ツリーを 100% スキップ**：`pmrs-cli`（`--bin pmrs`）は `eframe`/`egui`/`glow`/`winit` を一切取得・コンパイルしません。
- **UI 修正時の高速再ビルド**：`pmrs-ui` を編集しても `reqwest`・`tungstenite`・`clap` は再コンパイル不要です。
- **ターゲット限定テストの高速実行**：`cargo test -p pmrs-cli` や `cargo test -p pmrs-script` を GUI なしで高速実行できます。
- **4 並列 DAG**：`pmrs-domain` の `.rmeta` 出力後、`pmrs-script`・`pmrs-infra-http`・`pmrs-infra-realtime`・`pmrs-ui` が同時にコンパイルされます。

## GUI（pmrs-gui）

純 Rust + `egui/eframe` デスクトップアプリ（CJK フォント自動読み込み、マルチタブ、完全な Body エディタ、コンソール、**8 テーマ**）。

## 対応プラットフォーム

| プラットフォーム | 状態 | 備考 |
|---|---|---|
| Windows x64 | ✅ 検証済み | `pmrs-windows-x64.zip`、`pmrs-gui-windows-x64.zip` |
| macOS（universal） | ✅ CI ビルド | `release.yml`（または `scripts/build-macos.sh`） |
| Linux x64 | ✅ CI ビルド | `release.yml`（CLI + GUI） |

## ビルド

```bash
cargo build --release
# target/release/pmrs(.exe) / pmrs-gui(.exe)
```

## ビルド済み / クロスプラットフォーム成果物

- **Releases**：<https://github.com/shuying-code/postman-rs/releases>
- **統合ワークフロー**：`.github/workflows/release.yml`（`Release Build`）— `vXX.XX.XX` 自動採番、3 プラットフォーム成果物、`SHA256SUMS.txt`、GHCR CLI イメージ。

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## 使い方

```bash
pmrs send "https://httpbin.org/get" -m GET
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
```

## 設定

| 環境変数 | 説明 |
|---|---|
| `PMRS_HOME` | ワークスペース（既定 `~/.postman-rs`） |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | プロキシ・TLS/mTLS 設定 |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | タイムアウト・リダイレクト・最大応答サイズ（既定 16 MiB） |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | GUI テーマ（`0..7`）・初期サイドバー（`0..5`） |

## ワークスペースとデータディレクトリ

既定 `~/.postman-rs`（`collections/`、`environments/`、`exports/`、`cookies.json`、`gui_theme.txt`、`history.jsonl`）。

## API / CLI 概要

16 サブコマンド：`send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`。

## プロジェクト構造

**8-Crate 並列 Cargo Workspace**：`crates/pmrs-domain`、`pmrs-script`、`pmrs-infra-http`、`pmrs-infra-realtime`、`pmrs-application`、`pmrs-ui`、`pmrs-cli`、`pmrs-gui`（+ `examples/`、`scripts/`、`docs/`、`.github/workflows/release.yml`、`Dockerfile`）。

## 検証

`cargo test`（統合テスト `crates/pmrs-cli/tests/integration.rs`）、`cargo build --release`。

## FAQ

**Q：Windows でインストールできないのはなぜ？** インストール不要のポータブル単一実行ファイルです。`pmrs-gui-windows-x64.exe` をダブルクリックしてください。

**Q：テーマ変更方法は？** 右上のテーマ選択または `PMRS_GUI_THEME=0..7`。

## フィードバック（Issues）

<https://github.com/shuying-code/postman-rs/issues/new/choose>（**[ガイド](docs/FEEDBACK.md)** 参照）。通常**週 1 回**対応します。

## 更新サマリー

- **8-Crate 並列 Workspace（v0.2.0）**、統合 **`.github/workflows/release.yml`**、中国語行コメント整備、P0–P3 機能強化。詳細：[CHANGELOG.md](CHANGELOG.md)。

## ドキュメント

| ファイル | 内容 |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 英語ユーザーマニュアル |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中国語ユーザーマニュアル |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | macOS パッケージ手順 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/README.md](docs/README.md) | ドキュメント索引 |
| [CHANGELOG.md](CHANGELOG.md) | 変更履歴 |

## ライセンス

MIT OR Apache-2.0。独立実装であり、Postman の商標資産は含みません。
