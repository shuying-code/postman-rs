<p align="center">🌐 <b>Idioma</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

Cliente API estilo Postman **local, sin cuenta, gratuito y sin límites de suscripción**, escrito en Rust. Compatible con **Postman Collection v2.1**, binario único multiplataforma (Windows / macOS / Linux).

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Nunca se conecta a la nube de Postman: sin inicio de sesión, suscripción, prueba, Stripe ni telemetría.

---

## Por qué postman-rs (por qué «sin límites»)

Las restricciones de pago de Postman afectan principalmente a las funciones **en la nube**. Esta herramienta implementa únicamente capacidades **locales**, sin cuenta ni cuotas.

- **Binarios únicos**: `pmrs` (CLI) y `pmrs-gui` (Rust puro `egui/eframe` sin WebView).
- **Workspace paralelo de 8 crates**: arquitectura DDD de 4 capas.

---

## Funciones

Todos los métodos HTTP, variables `{{name}}` y dinámicas, Bearer/Basic/API Key/OAuth2, colecciones/entornos/globales/historial, Collection Runner, generación de código en 13 lenguajes, importación (Postman/OpenAPI/cURL/HAR), exportación v2.1, aserciones declarativas + `pm.test`, WebSocket/SSE/MQTT/GraphQL/Mock/perf, proxy, mTLS y Cookie jar.

## Stack técnico y arquitectura

`reqwest 0.12` (`rustls`), `tungstenite 0.29`, `clap 4`, `egui/eframe 0.29`, `serde` / `serde_json` / `serde_yaml` / `csv` / `regex`, Rust `edition = "2021"`, thin-LTO.

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

### Por qué dividir por Crate — paralelismo multi-Crate en Cargo Workspace

Cargo resuelve dependencias, planifica la compilación paralela y gestiona la caché incremental a nivel de **Crate (Package)**, no por archivo `.rs` ni por objetivo `[[bin]]`. En un único crate, las comprobaciones de front-end son mayormente secuenciales y un solo cambio recompila todo. Dividir en un DAG ancho y plano mediante **Cargo Workspace** (la optimización más común y de mayor ROI en Rust) permite compilar en paralelo los crates dependientes en cuanto los superiores emiten `.rmeta`. Junto con `default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]` y perfiles escalonados (`[profile.dev]` con `debug = "line-tables-only"` y dependencias preoptimizadas, `[profile.release-fast]` y `[profile.release]` con `thin LTO`), tanto la iteración diaria como las releases se mantienen rápidas.

```mermaid
flowchart BT
    subgraph L0["L0: Dominio puro DDD (1–2s .rmeta / sin red ni GUI)"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: Capa paralela multinúcleo de 4 vías"]
        pmrs_script["pmrs-script<br/>scripts y aserciones"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>extraído de 330 KB gui.rs / egui puro"]
    end

    subgraph L2["L2: Orquestación de aplicación"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: Capas de entrega aisladas (default-members)"]
        pmrs_cli["pmrs-cli (bin: pmrs)<br/>solo clap / cero eframe"]
        pmrs_gui["pmrs-gui (bin: pmrs-gui)<br/>eframe ligero / cero clap"]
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

| Capa / Crate | Dependencias pesadas aisladas / límite de desacoplamiento | Beneficio directo |
|---|---|---|
| `crates/pmrs-domain` | Modelos Collection v2.1, `ResponseRecord`, variables, codegen en 13 lenguajes (sin red/GUI) | Baja `ResponseRecord` para romper la espera inversa hacia `reqwest`; emite `.rmeta` en ~1–2 s |
| `crates/pmrs-script` | Scripts pre-request y aserciones declarativas (en memoria) | Desacoplado de red y UI; 1 de 4 ramas paralelas |
| `crates/pmrs-infra-http` | `reqwest` (blocking/rustls/cookies/socks), SSE, almacenamiento JSON local, firmas HMAC/SHA/MD5 | Aísla las dependencias pesadas HTTP/TLS; 1 de 4 ramas paralelas |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, servidor Mock local | Compila en paralelo con HTTP sin bloquear; 1 de 4 ramas paralelas |
| `crates/pmrs-ui` | Extraído del antiguo `gui.rs` de 330 KB / 7.109 líneas; paneles/temas/estado `egui` puros (sin red) | Elimina el cuello de botella monolítico; compilación paralela en 4 vías |
| `crates/pmrs-application` | Runner, import/export Postman/OpenAPI/cURL/HAR, perf; aísla `serde_yaml`/`csv` | Mantiene los parsers pesados fuera de las capas base |
| `crates/pmrs-cli` (bin: `pmrs`) | CLI `clap` derive + pruebas de integración (**cero deps `eframe`/`egui`**) | Elimina la trampa del crate único: el antiguo `Dockerfile` con `--bin pmrs` aún descargaba y compilaba toda la GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Host ligero `eframe` + despacho `mpsc` (**cero deps `clap`**) | Separa físicamente los ejecutables CLI y GUI |

**Ventajas incrementales y entre objetivos:**

- **Docker / CLI omite la GUI al 100%**: compilar `pmrs-cli` (`--bin pmrs`) no descarga ni compila `eframe`/`egui`/`glow`/`winit`.
- **Iteración rápida en UI**: editar `pmrs-ui` evita recompilar `reqwest`, `tungstenite` y `clap`.
- **Pruebas focalizadas**: `cargo test -p pmrs-cli` o `cargo test -p pmrs-script` se ejecuta rápido sin GUI.
- **Paralelismo en 4 vías**: tras el `.rmeta` de `pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime` y `pmrs-ui` compilan simultáneamente.

## GUI (pmrs-gui)

Aplicación de escritorio con `egui/eframe` (multipestaña, editor completo de Body, consola y **8 temas**).

## Plataformas compatibles

| Plataforma | Estado | Notas |
|---|---|---|
| Windows x64 | ✅ verificado | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal) | ✅ CI | `release.yml` (o `scripts/build-macos.sh`) |
| Linux x64 | ✅ CI | `release.yml` (CLI + GUI) |

## Compilación

```bash
cargo build --release
```

## Artefactos precompilados / multiplataforma

- **Releases**: <https://github.com/shuying-code/postman-rs/releases>
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) con tags `vXX.XX.XX` automáticos, 3 plataformas, `SHA256SUMS.txt` e imagen CLI en GHCR.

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

## Configuración

| Variable | Descripción |
|---|---|
| `PMRS_HOME` | Espacio de trabajo (por defecto `~/.postman-rs`) |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Proxy y TLS/mTLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Timeouts, redirecciones y tamaño máximo de respuesta (16 MiB) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | Tema GUI (`0..7`) y pestaña lateral inicial (`0..5`) |

## Espacio de trabajo y datos

Por defecto `~/.postman-rs` (`collections/`, `environments/`, `exports/`, `cookies.json`, `gui_theme.txt`, `history.jsonl`).

## API / CLI

16 subcomandos: `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`.

## Estructura del proyecto

**Cargo Workspace paralelo de 8 crates**: `crates/pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui` (`examples/`, `scripts/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Verificación

`cargo test` (`crates/pmrs-cli/tests/integration.rs`), `cargo build --release`.

## Preguntas frecuentes (FAQ)

**¿Por qué no se «instala» en Windows?** Es un ejecutable portátil de un solo archivo: haz doble clic en `pmrs-gui-windows-x64.exe`. **¿Cómo cambiar el tema?** Selector en la barra superior o `PMRS_GUI_THEME=0..7`.

## Comentarios (Issues)

<https://github.com/shuying-code/postman-rs/issues/new/choose> (**[guía](docs/FEEDBACK.md)**). Revisión **semanal**.

## Resumen de cambios

- **Workspace de 8 crates (v0.2.0)**, **`.github/workflows/release.yml`** unificado, comentarios en chino línea a línea y mejoras P0–P3. Ver [CHANGELOG.md](CHANGELOG.md).

## Documentación

| Archivo | Descripción |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual (ZH) |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | Empaquetado macOS |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de comentarios |
| [docs/README.md](docs/README.md) | Índice de documentación |
| [CHANGELOG.md](CHANGELOG.md) | Registro de cambios |

## Licencia

MIT OR Apache-2.0. Implementación independiente sin activos de marca de Postman.
