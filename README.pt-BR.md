<p align="center">🌐 <b>Idioma</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

Cliente API no estilo Postman **local, sem conta, gratuito e sem limites de assinatura**, escrito em Rust. Compatível com **Postman Collection v2.1**, binário único multiplataforma (Windows / macOS / Linux).

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Nunca se conecta à nuvem do Postman: sem login, assinatura, teste, Stripe ou telemetria.

---

## Por que postman-rs (por que «sem limites»)

As restrições pagas do Postman afetam principalmente recursos de **nuvem**. Esta ferramenta implementa apenas recursos **locais**, sem conta nem cota.

- **Binários únicos**: `pmrs` (CLI) e `pmrs-gui` (Rust puro `egui/eframe` sem WebView).
- **Workspace paralelo de 8 crates**: arquitetura DDD de 4 camadas.

---

## Recursos

Todos os métodos HTTP, variáveis `{{name}}` e dinâmicas, Bearer/Basic/API Key/OAuth2, coleções/ambientes/globais/histórico, Collection Runner, geração de código em 13 linguagens, importação (Postman/OpenAPI/cURL/HAR), exportação v2.1, asserções declarativas + `pm.test`, WebSocket/SSE/MQTT/GraphQL/Mock/perf, proxy, mTLS e Cookie jar.

## Stack técnica e arquitetura

`reqwest 0.12` (`rustls`), `tungstenite 0.29`, `clap 4`, `egui/eframe 0.29`, `serde` / `serde_json` / `serde_yaml` / `csv` / `regex`, Rust `edition = "2021"`, thin-LTO.

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

## GUI (pmrs-gui)

Aplicativo desktop `egui/eframe` (múltiplas abas, editor completo de Body, console e **8 temas**).

## Plataformas suportadas

| Plataforma | Status | Notas |
|---|---|---|
| Windows x64 | ✅ verificado | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal) | ✅ CI | `release.yml` (ou `scripts/build-macos.sh`) |
| Linux x64 | ✅ CI | `release.yml` (CLI + GUI) |

## Compilação

```bash
cargo build --release
```

## Artefatos pré-compilados / multiplataforma

- **Releases**: <https://github.com/shuying-code/postman-rs/releases>
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) com tags `vXX.XX.XX` automáticas, 3 plataformas, `SHA256SUMS.txt` e imagem CLI no GHCR.

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## Uso

```bash
pmrs send "https://httpbin.org/get" -m GET
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
```

## Configuração

| Variável | Descrição |
|---|---|
| `PMRS_HOME` | Área de trabalho (padrão `~/.postman-rs`) |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Proxy e TLS/mTLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Timeouts, redirecionamentos e tamanho máximo de resposta (16 MiB) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | Tema GUI (`0..7`) e aba lateral inicial (`0..5`) |

## Área de trabalho e dados

Padrão `~/.postman-rs` (`collections/`, `environments/`, `exports/`, `cookies.json`, `gui_theme.txt`, `history.jsonl`).

## API / CLI

16 subcomandos: `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`.

## Estrutura do projeto

**Cargo Workspace paralelo de 8 crates**: `crates/pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui` (`examples/`, `scripts/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Verificação

`cargo test` (`crates/pmrs-cli/tests/integration.rs`), `cargo build --release`.

## Perguntas frequentes (FAQ)

**Por que não dá para «instalar» no Windows?** É um executável portátil de arquivo único — basta clicar duas vezes em `pmrs-gui-windows-x64.exe`. **Como mudar o tema?** Menu no topo ou `PMRS_GUI_THEME=0..7`.

## Feedback (Issues)

<https://github.com/shuying-code/postman-rs/issues/new/choose> (**[guia](docs/FEEDBACK.md)**). Triagem **semanal**.

## Resumo de atualizações

- **Workspace de 8 crates (v0.2.0)**, **`.github/workflows/release.yml`** unificado, comentários em chinês linha a linha e melhorias P0–P3. Veja [CHANGELOG.md](CHANGELOG.md).

## Documentação

| Arquivo | Descrição |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual (ZH) |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | Empacotamento macOS |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/README.md](docs/README.md) | Índice de documentação |
| [CHANGELOG.md](CHANGELOG.md) | Histórico de alterações |

## Licença

MIT OR Apache-2.0. Implementação independente sem ativos de marca do Postman.
