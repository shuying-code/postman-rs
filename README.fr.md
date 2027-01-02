<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>Client API de style Postman · Local · Sans compte · Sans paiement · Sans limites</b><br />
  CLI Rust (<code>pmrs</code>) + GUI de bureau native en <code>egui</code> (<code>pmrs-gui</code>), compatible avec Postman Collection v2.1.</p>

  <p>🌐 <b>Language</b> : <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>Points forts</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#gui-releases"><b>GUI & téléchargements</b></a> ·
    <a href="#quick-start"><b>Démarrage rapide</b></a> ·
    <a href="#cli-config"><b>CLI & config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Retours</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 Télécharger la dernière version</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Ouvrir une Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manuel utilisateur</a> ·
    <a href="CHANGELOG.md">📜 Journal des modifications</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sommaire</kbd></summary>
  <ul>
  <li><a href="#highlights">Points forts</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#gui-releases">GUI & téléchargements</a></li>
  <li><a href="#quick-start">Démarrage rapide</a></li>
  <li><a href="#cli-config">CLI & config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Retours</a></li>
  <li><a href="#contributors-trends">Contributeurs et tendances</a></li>
  </ul>
</details>

---

> [!TIP]
> **Zéro cloud · Zéro compte · Zéro abonnement · Zéro télémétrie**  
> Ce projet ne se connecte jamais au cloud Postman et ne contient ni connexion, ni abonnement, ni essai, ni Stripe, ni télémétrie. **Toutes les fonctionnalités locales sont accessibles à tous sans condition.**

---

<a id="highlights"></a>
## ✨ Points forts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Binaires uniques doubles (CLI + GUI sans WebView)</h3>
      <p>Fournit la CLI headless <code>pmrs</code> et l'application de bureau en pur Rust <code>egui/eframe</code> <code>pmrs-gui</code> (portable, sans fenêtre de console, chargement automatique des polices CJK système et 8 thèmes).</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Compatible Postman v2.1 · Fichiers purement locaux</h3>
      <p>Importe Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL et HAR, et exporte en v2.1. L'espace de travail réside dans <code>~/.postman-rs</code> au format JSON/JSONL prêt pour Git.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 Variables · Assertions · Tests de charge Runner</h3>
      <p>Résolution récursive sur 5 niveaux des <code>{{variables}}</code>, variables dynamiques variées, assertions déclaratives et <code>pm.test</code> / <code>pm.expect</code> courants, Runner CSV/JSON et codes de sortie CI.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 Multi-protocole · Génération de code (13 langages)</h3>
      <p>HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, serveur Mock local et tests de charge intégrés. Génération en un clic vers cURL, Rust, Python, JS, Go, Java, Swift et plus encore.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Architecture

**Architecture DDD en 4 couches & Cargo Workspace parallèle de 8 crates**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · zéro eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · zéro clap)"]
    UI["pmrs-ui (panneaux egui purs / 8 thèmes)"]
    APP["pmrs-application (Runner / import-export / charge)"]
    SCR["pmrs-script (scripts pm.* / assertions déclaratives)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / stockage)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / variables / codegen 13 lang.)"]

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

### Aperçu de la stack technique

| Couche / Catégorie | Technologie / Détails |
|---|---|
| Client HTTP | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, sans OpenSSL) |
| Protocoles temps réel | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + SSE / MQTT / Mock natifs |
| Frameworks CLI / GUI | `clap 4` (`derive`) ; `egui 0.29` / `eframe 0.29` (`glow` + polices CJK système, sans WebView) |
| Sérialisation et données | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Authentification et encodage | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Image conteneur | `Dockerfile` (`rust:1-slim` compile la CLI `pmrs`, **ignore totalement l'arbre de dépendances GUI**) |

<details>
<summary><b>🧩 Afficher les gains de compilation des 8 crates et l'arborescence</b></summary>

| Couche / Crate | Responsabilité et dépendances isolées | Gain direct |
|---|---|---|
| `crates/pmrs-domain` | Modèle Collection v2.1, `ResponseRecord`, variables, codegen 13 langages | Zéro dépendance réseau/GUI ; `.rmeta` en ~1–2 s |
| `crates/pmrs-script` | Scripts pre-request et moteur d'assertions déclaratives (en mémoire) | Découplé du réseau et de l'UI ; 1 des 4 branches parallèles |
| `crates/pmrs-infra-http` | `reqwest`, SSE, stockage JSON local, outils de signature | Isole les lourdes dépendances HTTP/TLS |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, Mock local | Compile en parallèle avec la couche HTTP |
| `crates/pmrs-ui` | Extrait de l'ancien `gui.rs` (330 Ko) ; panneaux/thèmes/état `egui` purs | Les changements UI évitent de recompiler le réseau et `clap` |
| `crates/pmrs-application` | Runner, import/export, tests de charge ; isole `serde_yaml` / `csv` | Regroupe les dépendances d'analyse de formats |
| `crates/pmrs-cli` (bin: `pmrs`) | CLI `clap` + tests d'intégration (**zéro `eframe`/`egui`**) | Le build Docker ignore tout l'arbre GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Hôte léger `eframe` + répartition asynchrone `mpsc` (**zéro `clap`**) | Isole physiquement les binaires CLI/GUI |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Couche domaine : model / dto / variables / codegen
│   ├── pmrs-script/          Scripts et assertions : scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / stockage local
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / import-export / tests de charge
│   ├── pmrs-ui/              Bibliothèque UI egui et thèmes
│   ├── pmrs-cli/             Point d'entrée CLI (pmrs) et tests d'intégration
│   └── pmrs-gui/             Point d'entrée GUI (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    Script de build binaire universel macOS
├── docs/                     Manuel, analyse, matrice fonctionnelle, architecture et correctifs
├── .github/workflows/        Workflow de publication unifié (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ Interface graphique et binaires multiplateformes

- **GUI à onglets (`pmrs-gui`, interface en chinois)** : barre latérale gauche (Collections / Environnements / Globales / Historique / Outils / Console) ; constructeur de requêtes multi-onglets à droite (16 méthodes HTTP, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, authentification, descriptions Markdown et héritage collection/dossier). La zone de réponse prend en charge la coloration JSON, le formatage, les Cookies, les assertions et les temps.
- **8 thèmes de couleur** : 0 Postman Clair, 1 Postman Sombre, 2 Bleu Minuit, 3 Graphite, 4 Sable Chaud, 5 Vert Forêt, 6 Rose Sakura, 7 Contraste élevé (sauvegardé dans `~/.postman-rs/gui_theme.txt`, surchargeable via `PMRS_GUI_THEME=<0-7>`).

Téléchargez depuis la [dernière Release](https://github.com/shuying-code/postman-rs/releases) (`SHA256SUMS.txt` inclus) :

| Plateforme | Statut | Artefact précompilé |
|---|---|---|
| Windows x64 | ✅ Compilé et vérifié | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, portable) |
| macOS (Universal: arm64 + x86_64) | ✅ Compilé en CI | `pmrs-macos-universal.tar.gz` (CLI + GUI, signature ad-hoc) |
| Linux x64 | ✅ Compilé en CI | `pmrs-linux-x64.tar.gz` (CLI + GUI, sans OpenSSL) |
| Docker (CLI) | ✅ Publié sur GHCR | `ghcr.io/shuying-code/postman-rs:latest` |

> Si Gatekeeper bloque le premier lancement sur macOS : `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 Démarrage rapide

### Commandes CLI courantes

```bash
# 1) Envoyer une requête
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) Importer la collection et l'environnement d'exemple
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) Exécuter une collection (Runner, données + assertions)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) Générer du code
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Exécuter la CLI directement via Docker
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### Compiler depuis les sources (Rust 1.80+)

```bash
cargo build --release
# Binaires : target/release/pmrs(.exe)     — CLI
#            target/release/pmrs-gui(.exe) — GUI

# Binaire universel macOS
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# Tests unitaires + tests d'intégration HTTP locaux
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ Référence CLI et configuration

<details>
<summary><b>Afficher les 16 sous-commandes CLI, variables d'environnement, structure locale et écarts cloud</b></summary>

### 16 groupes de sous-commandes CLI

| Commande | Rôle | Options courantes |
|---|---|---|
| `send <URL>` | Envoyer une requête unique | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | Exécuter une requête nommée d'une collection | chemin collection + nom + `-e` |
| `run <collection>` | Collection Runner | `-i` itérations, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | Importer / exporter v2.1 | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | Générer du code client en 13 langages | `-l` langage, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | Gestion des ressources locales | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | Débogage temps réel et multi-protocole | WebSocket / Server-Sent Events / MQTT en clair / GraphQL |
| `mock <collection>` / `perf` | Mock local et tests de performance | `--port`, `--delay` / `--iterations`, `--concurrency` |

> `codegen -l` prend en charge : `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### Variables d'environnement et espace de travail

| Variable | Rôle |
|---|---|
| `PMRS_HOME` | Répertoire racine (défaut `~/.postman-rs`, droits macOS/Linux `0700`/`0600`) |
| `PMRS_PROXY` | Proxy HTTP/SOCKS (ex. `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | CA personnalisée, certificats client mTLS ou désactivation de la vérification TLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Timeout de connexion, redirections max (10), taille max de réponse (`1..256` Mo, défaut 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | Thème GUI, onglet initial, données de démo |

```text
~/.postman-rs/
├── collections/*.json    # Collections
├── environments/*.json   # Environnements
├── exports/              # Répertoire d'export GUI par défaut
├── cookies.json          # Cookie jar persistant
├── gui_theme.txt         # Préférence de thème GUI
└── history.jsonl         # Historique des requêtes
```

### Détails fonctionnels et exclusions volontaires

- Authentification : Bearer / Basic / API Key (header ou query), OAuth2 (`client_credentials` / `password` / `refresh_token` / `accessToken`).
- Priorité des portées : `cli vars > iteration data > environment > collection > globals`, plus de nombreuses variables dynamiques `{{$random*}}`.
- Volontairement non implémenté : moteur JS complet (Hermes `pm.*` intégral), ateliers Socket.IO / gRPC et fonctionnalités cloud payantes (sync, collaboration, Mock cloud, Vault, IA).

</details>

---

<a id="faq"></a>
## ❓ Questions fréquentes

<details>
<summary><b>Pourquoi la version Windows ne s'« installe »-t-elle pas ?</b></summary>
Il s'agit d'un **exécutable unique portable sans installateur**. Double-cliquez directement sur `pmrs-gui-windows-x64.exe`. Si SmartScreen s'affiche, cliquez sur « Informations complémentaires → Exécuter quand même ».
</details>

<details>
<summary><b>Comment changer de thème ou d'arrière-plan ?</b></summary>
Le menu déroulant « Thème » en haut à droite propose 8 thèmes (mémorisés automatiquement), ou définissez `PMRS_GUI_THEME=0..7`.
</details>

<details>
<summary><b>Comment obtenir la version macOS ?</b></summary>
Les binaires Mach-O macOS ne peuvent pas être compilés en croisé depuis Windows. Exécutez `scripts/build-macos.sh` sur un Mac ou téléchargez l'artefact CI depuis [Releases](https://github.com/shuying-code/postman-rs/releases).
</details>

---

<a id="docs"></a>
## 📚 Documentation et licence

<details>
<summary><b>Afficher l'index complet de la documentation (manuels / architecture / 14 journaux)</b></summary>

| Document | Contenu |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Manuel utilisateur complet (ZH / EN) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Rapport principal de rétro-ingénierie |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | Matrice fonctionnelle, retrait des limites et architecture |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Rapport d'acceptation et audits d'écarts |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | Améliorations et journaux de correctifs |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | Empaquetage macOS, retours et index |

</details>

<a id="community"></a>
## 🤝 Contribution et retours

Vos retours et signalements sont les bienvenus sur [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) (traitement généralement hebdomadaire). Veuillez consulter le [guide de feedback](docs/FEEDBACK.md) avant de soumettre.

- 📜 [Journal des modifications](CHANGELOG.md) · 🤝 [Contribuer](CONTRIBUTING.md) · 🔐 [Politique de sécurité](SECURITY.md) · ⚖️ [Code de conduite](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 Contributeurs et tendances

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
  <p>⭐ Si <b>postman-rs</b> vous est utile, pensez à laisser une Star pour soutenir le projet open source !</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Autres projets open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Retour en haut</a>)</p>
