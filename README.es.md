<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>Cliente API estilo Postman · Local · Sin cuenta · Sin pagos · Sin límites de membresía</b><br />
  CLI en Rust (<code>pmrs</code>) + GUI de escritorio nativa en <code>egui</code> (<code>pmrs-gui</code>), compatible con el formato Postman Collection v2.1.</p>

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
    <a href="#highlights"><b>Características</b></a> ·
    <a href="#architecture"><b>Arquitectura</b></a> ·
    <a href="#gui-releases"><b>GUI y descargas</b></a> ·
    <a href="#quick-start"><b>Inicio rápido</b></a> ·
    <a href="#cli-config"><b>CLI y config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Comentarios</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 Descargar última versión</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Reportar problema</a> ·
    <a href="docs/用户操作手册.md">📖 Manual de usuario</a> ·
    <a href="CHANGELOG.md">📜 Registro de cambios</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Tabla de contenidos</kbd></summary>
  <ul>
  <li><a href="#highlights">Características</a></li>
  <li><a href="#architecture">Arquitectura</a></li>
  <li><a href="#gui-releases">GUI y descargas</a></li>
  <li><a href="#quick-start">Inicio rápido</a></li>
  <li><a href="#cli-config">CLI y config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Comentarios</a></li>
  <li><a href="#contributors-trends">Colaboradores y tendencias</a></li>
  </ul>
</details>

---

> [!TIP]
> **Cero nube · Cero cuenta · Cero suscripción · Cero telemetría**  
> Este proyecto no se conecta a Postman Cloud y no incluye inicio de sesión, suscripciones, pruebas, Stripe ni telemetría. **Todas las funciones locales están disponibles sin condiciones para cualquiera.**

---

<a id="highlights"></a>
## ✨ Características principales

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Binarios únicos duales (CLI + GUI sin WebView)</h3>
      <p>Ofrece la CLI sin interfaz <code>pmrs</code> y la app de escritorio en Rust puro <code>egui/eframe</code> <code>pmrs-gui</code> (portable, sin ventana de consola, carga automática de fuentes CJK del sistema y 8 temas de color).</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Compatible con Postman v2.1 · Archivos locales</h3>
      <p>Importa Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL y HAR, y exporta v2.1. El espacio de trabajo reside en <code>~/.postman-rs</code> en JSON/JSONL plano listo para Git.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 Variables · Aserciones · Pruebas de carga Runner</h3>
      <p>Resolución recursiva de 5 niveles para <code>{{variables}}</code>, ricas variables dinámicas, aserciones declarativas y <code>pm.test</code> / <code>pm.expect</code> comunes, Runner con datos CSV/JSON y códigos de salida CI.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 Multiproto · Generación de código en 13 lenguajes</h3>
      <p>Incluye HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, servidor Mock local y pruebas de carga. Generación con un clic para cURL, Rust, Python, JS, Go, Java, Swift y más.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Arquitectura

**Arquitectura DDD de 4 capas y Cargo Workspace paralelo de 8 crates**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · sin eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · sin clap)"]
    UI["pmrs-ui (paneles egui puros / 8 temas)"]
    APP["pmrs-application (Runner / import-export / carga)"]
    SCR["pmrs-script (scripts pm.* / aserciones declarativas)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / almacenamiento)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / variables / codegen 13 leng.)"]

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

### Resumen del stack tecnológico

| Capa / Categoría | Tecnología / Notas |
|---|---|
| Cliente HTTP | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, sin OpenSSL) |
| Protocolos en tiempo real | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + SSE / MQTT / Mock nativos |
| Frameworks CLI / GUI | `clap 4` (`derive`); `egui 0.29` / `eframe 0.29` (`glow` + fuentes CJK del sistema, sin WebView) |
| Serialización y datos | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Autenticación y codificación | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Imagen de contenedor | `Dockerfile` (`rust:1-slim` compila la CLI `pmrs`, **omite por completo el árbol de dependencias GUI**) |

<details>
<summary><b>🧩 Expandir para ver beneficios de compilación de 8 crates y estructura de directorios</b></summary>

| Capa / Crate | Responsabilidad y dependencias aisladas | Beneficio directo |
|---|---|---|
| `crates/pmrs-domain` | Modelo Collection v2.1, `ResponseRecord`, variables, codegen de 13 lenguajes | Cero deps de red/GUI; genera `.rmeta` en ~1–2 s |
| `crates/pmrs-script` | Scripts pre-request y motor de aserciones declarativas (en memoria) | Desacoplado de red y UI; 1 de 4 ramas paralelas |
| `crates/pmrs-infra-http` | `reqwest`, SSE, almacenamiento JSON local, utilidades de firma | Aísla dependencias pesadas HTTP/TLS |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, Mock local | Compila en paralelo con la capa HTTP |
| `crates/pmrs-ui` | Extraído del antiguo `gui.rs` (330 KB); paneles/temas/estado `egui` puros | Cambios de UI omiten recompilar red y `clap` |
| `crates/pmrs-application` | Runner, importación/exportación, pruebas de carga; aísla `serde_yaml` / `csv` | Concentra dependencias de parseo de formatos |
| `crates/pmrs-cli` (bin: `pmrs`) | CLI `clap` + pruebas de integración (**sin `eframe`/`egui`**) | La compilación Docker omite todo el árbol GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Host ligero `eframe` + despacho asíncrono `mpsc` (**sin `clap`**) | Aísla físicamente los ejecutables CLI/GUI |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Capa de dominio: model / dto / variables / codegen
│   ├── pmrs-script/          Scripts y aserciones: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / almacenamiento local
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / import-export / pruebas de carga
│   ├── pmrs-ui/              Librería UI egui y temas
│   ├── pmrs-cli/             Punto de entrada CLI (pmrs) y pruebas de integración
│   └── pmrs-gui/             Punto de entrada GUI (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    Script de compilación universal para macOS
├── docs/                     Manual, análisis, matriz de funciones, arquitectura y registros
├── .github/workflows/        Flujo de publicación unificado (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ GUI y artefactos multiplataforma

- **GUI con pestañas (`pmrs-gui`, interfaz en chino)**: barra lateral izquierda con Colecciones / Entornos / Globales / Historial / Herramientas / Consola; derecha con constructor multipestaña (16 métodos HTTP, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, autorización, descripciones Markdown y herencia de colección/carpeta). La respuesta soporta resaltado JSON, formateo, Cookies, aserciones y tiempos.
- **8 temas de color**: 0 Postman Claro, 1 Postman Oscuro, 2 Azul Medianoche, 3 Grafito, 4 Arena Cálida, 5 Verde Bosque, 6 Rosa Sakura, 7 Alto Contraste (guardado en `~/.postman-rs/gui_theme.txt`, configurable con `PMRS_GUI_THEME=<0-7>`).

Descarga desde el [último Release](https://github.com/shuying-code/postman-rs/releases) (incluye `SHA256SUMS.txt`):

| Plataforma | Estado | Artefacto precompilado |
|---|---|---|
| Windows x64 | ✅ Compilado y verificado | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, portable) |
| macOS (Universal: arm64 + x86_64) | ✅ Compilado en CI | `pmrs-macos-universal.tar.gz` (CLI + GUI, firma ad-hoc) |
| Linux x64 | ✅ Compilado en CI | `pmrs-linux-x64.tar.gz` (CLI + GUI, sin OpenSSL) |
| Docker (CLI) | ✅ Publicado en GHCR | `ghcr.io/shuying-code/postman-rs:latest` |

> Si Gatekeeper bloquea la primera ejecución en macOS: `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 Inicio rápido

### Comandos comunes de CLI

```bash
# 1) Enviar una petición
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) Importar colección y entorno de ejemplo
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) Ejecutar colección (Runner, datos + aserciones)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) Generar código
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Ejecutar CLI directamente en Docker
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### Compilar desde el código fuente (Rust 1.80+)

```bash
cargo build --release
# Artefactos: target/release/pmrs(.exe)     — CLI
#             target/release/pmrs-gui(.exe) — GUI

# Binario universal macOS
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# Pruebas unitarias + integración HTTP local
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ Referencia de CLI y configuración

<details>
<summary><b>Expandir para ver los 16 subcomandos CLI, variables de entorno, espacio de trabajo y diferencias cloud</b></summary>

### 16 grupos de subcomandos CLI

| Comando | Propósito | Opciones comunes |
|---|---|---|
| `send <URL>` | Enviar una petición única | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | Ejecutar una petición por nombre | ruta colección + nombre + `-e` |
| `run <collection>` | Collection Runner | `-i` iteraciones, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | Importar / exportar v2.1 | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | Generar código cliente en 13 lenguajes | `-l` lenguaje, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | Gestión de activos locales | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | Depuración multiprotocolo y tiempo real | WebSocket / Server-Sent Events / MQTT plano / GraphQL |
| `mock <collection>` / `perf` | Mock local y pruebas de rendimiento | `--port`, `--delay` / `--iterations`, `--concurrency` |

> `codegen -l` soporta: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### Variables de entorno y espacio de trabajo

| Variable | Propósito |
|---|---|
| `PMRS_HOME` | Directorio raíz (por defecto `~/.postman-rs`, permisos macOS/Linux `0700`/`0600`) |
| `PMRS_PROXY` | Proxy HTTP/SOCKS (ej. `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | CA personalizada, certificados cliente mTLS o desactivar verificación TLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Timeout de conexión, redirecciones máx. (10), tamaño máx. de respuesta (`1..256` MB, por defecto 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | Tema GUI, pestaña lateral inicial, datos demo |

```text
~/.postman-rs/
├── collections/*.json    # Colecciones
├── environments/*.json   # Entornos
├── exports/              # Directorio de exportación por defecto
├── cookies.json          # Cookie jar persistente
├── gui_theme.txt         # Preferencia de tema GUI
└── history.jsonl         # Historial de peticiones
```

### Detalles funcionales y exclusiones intencionales

- Autenticación: Bearer / Basic / API Key (header o query), OAuth2 (`client_credentials` / `password` / `refresh_token` / `accessToken`).
- Precedencia de ámbitos: `cli vars > iteration data > environment > collection > globals`, además de múltiples variables dinámicas `{{$random*}}`.
- Omitido intencionalmente: motor JS completo (Hermes `pm.*` íntegro), bancos de trabajo Socket.IO / gRPC y funciones de nube de pago (sincronización, colaboración, Mock cloud, Vault, IA).

</details>

---

<a id="faq"></a>
## ❓ Preguntas frecuentes

<details>
<summary><b>¿Por qué la versión de Windows no se puede «instalar»?</b></summary>
Es un **ejecutable único portable sin instalador**. Haz doble clic directamente en `pmrs-gui-windows-x64.exe`. Si SmartScreen lo bloquea, pulsa «Más información → Ejecutar de todas formas».
</details>

<details>
<summary><b>¿Cómo cambiar el tema o el fondo?</b></summary>
Usa el desplegable «Tema» en la esquina superior derecha para elegir entre 8 temas (se guarda automáticamente), o usa `PMRS_GUI_THEME=0..7`.
</details>

<details>
<summary><b>¿Cómo obtener la versión para macOS?</b></summary>
Los binarios Mach-O de macOS no se pueden compilar cruzadamente desde Windows. Ejecuta `scripts/build-macos.sh` en un Mac o descarga el artefacto de CI desde [Releases](https://github.com/shuying-code/postman-rs/releases).
</details>

---

<a id="docs"></a>
## 📚 Documentación y licencia

<details>
<summary><b>Expandir para ver el índice completo de documentación (manuales / arquitectura / 14 registros)</b></summary>

| Documento | Contenido |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Manual completo de usuario (ZH / EN) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Informe principal de ingeniería inversa |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | Matriz de funciones, eliminación de límites y arquitectura |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Informe de aceptación y auditorías de brecha |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | Mejoras y registros de correcciones |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | Empaquetado macOS, comentarios e índice |

</details>

<a id="community"></a>
## 🤝 Contribuir y comentarios

Los reportes y sugerencias son bienvenidos en [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) (el mantenedor suele revisarlos una vez por semana). Lee antes la [guía de comentarios](docs/FEEDBACK.md).

- 📜 [Registro de cambios](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de seguridad](SECURITY.md) · ⚖️ [Código de conducta](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 Colaboradores y tendencias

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
  <p>⭐ Si <b>postman-rs</b> te resulta útil, ¡dale una Star para apoyar el desarrollo de código abierto!</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Más proyectos de código abierto (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Volver arriba</a>)</p>
