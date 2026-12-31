<p align="center">🌐 <b>Langue</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

Client API style Postman **local, sans compte, gratuit et sans limites d'abonnement**, écrit en Rust. Compatible **Postman Collection v2.1**, binaire unique multiplateforme (Windows / macOS / Linux).

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Ne se connecte jamais au cloud Postman : sans connexion, abonnement, essai, Stripe ni télémétrie.

---

## Pourquoi postman-rs (pourquoi « sans limites »)

Les restrictions payantes de Postman concernent surtout les fonctions **cloud**. Cet outil n'implémente que des capacités **locales**, sans compte ni quota.

- **Binaires uniques** : `pmrs` (CLI) et `pmrs-gui` (Rust pur `egui/eframe` sans WebView).
- **Workspace parallèle de 8 crates** : architecture DDD en 4 couches.

---

## Fonctionnalités

Toutes les méthodes HTTP, variables `{{name}}` et dynamiques, Bearer/Basic/API Key/OAuth2, collections/environnements/globales/historique, Collection Runner, génération de code (13 langages), import (Postman/OpenAPI/cURL/HAR), export v2.1, assertions déclaratives + `pm.test`, WebSocket/SSE/MQTT/GraphQL/Mock/perf, proxy, mTLS et Cookie jar.

## Pile technique et architecture

`reqwest 0.12` (`rustls`), `tungstenite 0.29`, `clap 4`, `egui/eframe 0.29`, `serde` / `serde_json` / `serde_yaml` / `csv` / `regex`, Rust `edition = "2021"`, thin-LTO.

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

## GUI (pmrs-gui)

Application de bureau `egui/eframe` (multi-onglets, éditeur Body complet, console et **8 thèmes**).

## Plateformes prises en charge

| Plateforme | État | Notes |
|---|---|---|
| Windows x64 | ✅ vérifié | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal) | ✅ CI | `release.yml` (ou `scripts/build-macos.sh`) |
| Linux x64 | ✅ CI | `release.yml` (CLI + GUI) |

## Compilation

```bash
cargo build --release
```

## Artefacts précompilés / multiplateformes

- **Releases** : <https://github.com/shuying-code/postman-rs/releases>
- **Workflow unifié** : `.github/workflows/release.yml` (`Release Build`) avec tags `vXX.XX.XX` auto-incrémentés, 3 plateformes, `SHA256SUMS.txt` et image CLI GHCR.

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## Utilisation

```bash
pmrs send "https://httpbin.org/get" -m GET
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
```

## Configuration

| Variable | Description |
|---|---|
| `PMRS_HOME` | Espace de travail (défaut `~/.postman-rs`) |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Proxy et TLS/mTLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Délais, redirections et taille max réponse (16 Mio) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | Thème GUI (`0..7`) et onglet latéral initial (`0..5`) |

## Espace de travail et données

Par défaut `~/.postman-rs` (`collections/`, `environments/`, `exports/`, `cookies.json`, `gui_theme.txt`, `history.jsonl`).

## API / CLI

16 sous-commandes : `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`.

## Structure du projet

**Cargo Workspace parallèle de 8 crates** : `crates/pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui` (`examples/`, `scripts/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Vérification

`cargo test` (`crates/pmrs-cli/tests/integration.rs`), `cargo build --release`.

## FAQ

**Pourquoi ne peut-on pas « l'installer » sur Windows ?** C'est un programme portable en un seul fichier : double-cliquez sur `pmrs-gui-windows-x64.exe`. **Comment changer de thème ?** Menu déroulant en haut ou `PMRS_GUI_THEME=0..7`.

## Retour d'information (Issues)

<https://github.com/shuying-code/postman-rs/issues/new/choose> (**[guide](docs/FEEDBACK.md)**). Traitement **hebdomadaire**.

## Résumé des mises à jour

- **Workspace de 8 crates (v0.2.0)**, **`.github/workflows/release.yml`** unifié, commentaires en chinois ligne par ligne et améliorations P0–P3. Voir [CHANGELOG.md](CHANGELOG.md).

## Documentation

| Fichier | Description |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manuel (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manuel (ZH) |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | Packaging macOS |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de feedback |
| [docs/README.md](docs/README.md) | Index de documentation |
| [CHANGELOG.md](CHANGELOG.md) | Journal des changements |

## Licence

MIT OR Apache-2.0. Implémentation indépendante sans actifs de marque Postman.
