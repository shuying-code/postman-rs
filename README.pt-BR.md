<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>Cliente de API estilo Postman · Local · Sem conta · Gratuito · Sem limites</b><br />
  CLI em Rust (<code>pmrs</code>) + GUI desktop nativa em <code>egui</code> (<code>pmrs-gui</code>), compatível com Postman Collection v2.1.</p>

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
    <a href="#highlights"><b>Destaques</b></a> ·
    <a href="#architecture"><b>Arquitetura</b></a> ·
    <a href="#gui-releases"><b>GUI e downloads</b></a> ·
    <a href="#quick-start"><b>Início rápido</b></a> ·
    <a href="#cli-config"><b>CLI e config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 Baixar versão mais recente</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Abrir Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manual do usuário</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sumário</kbd></summary>
  <ul>
  <li><a href="#highlights">Destaques</a></li>
  <li><a href="#architecture">Arquitetura</a></li>
  <li><a href="#gui-releases">GUI e downloads</a></li>
  <li><a href="#quick-start">Início rápido</a></li>
  <li><a href="#cli-config">CLI e config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contribuidores e tendências</a></li>
  </ul>
</details>

---

> [!TIP]
> **Zero nuvem · Zero conta · Zero assinatura · Zero telemetria**  
> Este projeto não se conecta à nuvem do Postman e não contém login, assinaturas, períodos de teste, Stripe ou telemetria. **Todos os recursos locais estão disponíveis incondicionalmente para qualquer pessoa.**

---

<a id="highlights"></a>
## ✨ Destaques

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Binários únicos duplos (CLI + GUI sem WebView)</h3>
      <p>Oferece a CLI headless <code>pmrs</code> e o app desktop em Rust puro <code>egui/eframe</code> <code>pmrs-gui</code> (portátil, sem janela de console, carregamento automático de fontes CJK do sistema e 8 temas).</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Compatível com Postman v2.1 · Arquivos locais</h3>
      <p>Importa Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL e HAR, e exporta v2.1. O workspace fica em <code>~/.postman-rs</code> em JSON/JSONL pronto para Git.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 Variáveis · Asserções · Testes de carga Runner</h3>
      <p>Resolução recursiva em 5 níveis para <code>{{variáveis}}</code>, variáveis dinâmicas, asserções declarativas e <code>pm.test</code> / <code>pm.expect</code> comuns, Runner orientado a dados CSV/JSON e códigos de saída CI.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 Multiprotocolo · Geração de código (13 linguagens)</h3>
      <p>HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, servidor Mock local e testes de carga integrados. Geração com um clique para cURL, Rust, Python, JS, Go, Java, Swift e mais.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Arquitetura

**Arquitetura DDD em 4 camadas e Cargo Workspace paralelo com 8 crates**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · zero eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · zero clap)"]
    UI["pmrs-ui (painéis egui puros / 8 temas)"]
    APP["pmrs-application (Runner / import-export / carga)"]
    SCR["pmrs-script (scripts pm.* / asserções declarativas)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / armazenamento)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / variáveis / codegen 13 ling.)"]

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

### Visão geral da stack

| Camada / Categoria | Tecnologia / Notas |
|---|---|
| Cliente HTTP | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, sem OpenSSL) |
| Protocolos em tempo real | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + SSE / MQTT / Mock nativos |
| Frameworks CLI / GUI | `clap 4` (`derive`); `egui 0.29` / `eframe 0.29` (`glow` + fontes CJK do sistema, sem WebView) |
| Serialização e dados | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Autenticação e codificação | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Imagem de contêiner | `Dockerfile` (`rust:1-slim` compila a CLI `pmrs`, **ignora 100% a árvore de dependências da GUI**) |

<details>
<summary><b>🧩 Expandir para ver ganhos de compilação dos 8 crates e estrutura de diretórios</b></summary>

| Camada / Crate | Responsabilidade e dependências isoladas | Benefício direto |
|---|---|---|
| `crates/pmrs-domain` | Modelo Collection v2.1, `ResponseRecord`, variáveis, codegen em 13 linguagens | Zero deps de rede/GUI; gera `.rmeta` em ~1–2 s |
| `crates/pmrs-script` | Scripts pre-request e motor de asserções declarativas (em memória) | Desacoplado de rede e UI; 1 de 4 ramos paralelos |
| `crates/pmrs-infra-http` | `reqwest`, SSE, armazenamento JSON local, utilitários de assinatura | Isola dependências pesadas de HTTP/TLS |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, Mock local | Compila em paralelo com a camada HTTP |
| `crates/pmrs-ui` | Extraído do antigo `gui.rs` (330 KB); painéis/temas/estado `egui` puros | Mudanças de UI ignoram recompilar rede e `clap` |
| `crates/pmrs-application` | Runner, import/export, testes de carga; isola `serde_yaml` / `csv` | Concentra dependências de parsing de formatos |
| `crates/pmrs-cli` (bin: `pmrs`) | CLI `clap` + testes de integração (**zero `eframe`/`egui`**) | Build Docker ignora toda a árvore GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Host leve `eframe` + despacho assíncrono `mpsc` (**zero `clap`**) | Isola fisicamente os executáveis CLI/GUI |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Camada de domínio: model / dto / variables / codegen
│   ├── pmrs-script/          Scripts e asserções: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / armazenamento local
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / import-export / testes de carga
│   ├── pmrs-ui/              Biblioteca UI egui e temas
│   ├── pmrs-cli/             Ponto de entrada CLI (pmrs) e testes de integração
│   └── pmrs-gui/             Ponto de entrada GUI (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    Script de build universal para macOS
├── docs/                     Manual, análise, matriz de recursos, arquitetura e correções
├── .github/workflows/        Workflow unificado de release (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ Interface gráfica e builds multiplataforma

- **GUI com abas (`pmrs-gui`, interface em chinês)**: barra lateral esquerda com Coleções / Ambientes / Globais / Histórico / Ferramentas / Console; à direita, construtor de requisições multi-aba (16 métodos HTTP, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, autenticação, descrições Markdown e herança de coleção/pasta). A área de resposta suporta destaque de sintaxe JSON, formatação, Cookies, asserções e tempos.
- **8 temas de cores**: 0 Postman Claro, 1 Postman Escuro, 2 Azul Meia-Noite, 3 Grafite, 4 Areia Quente, 5 Verde Floresta, 6 Rosa Sakura, 7 Alto Contraste (salvo em `~/.postman-rs/gui_theme.txt`, configurável via `PMRS_GUI_THEME=<0-7>`).

Baixe no [último Release](https://github.com/shuying-code/postman-rs/releases) (inclui `SHA256SUMS.txt`):

| Plataforma | Status | Artefato pré-compilado |
|---|---|---|
| Windows x64 | ✅ Compilado e verificado | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, portátil) |
| macOS (Universal: arm64 + x86_64) | ✅ Compilado em CI | `pmrs-macos-universal.tar.gz` (CLI + GUI, assinatura ad-hoc) |
| Linux x64 | ✅ Compilado em CI | `pmrs-linux-x64.tar.gz` (CLI + GUI, sem OpenSSL) |
| Docker (CLI) | ✅ Publicado no GHCR | `ghcr.io/shuying-code/postman-rs:latest` |

> Se o Gatekeeper bloquear a primeira execução no macOS: `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 Início rápido

### Comandos comuns da CLI

```bash
# 1) Enviar uma requisição
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) Importar coleção e ambiente de exemplo
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) Executar coleção (Runner, dados + asserções)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) Gerar código
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Executar CLI diretamente via Docker
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### Compilar a partir do código-fonte (Rust 1.80+)

```bash
cargo build --release
# Saídas: target/release/pmrs(.exe)     — CLI
#         target/release/pmrs-gui(.exe) — GUI

# Binário universal macOS
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# Testes unitários + testes de integração HTTP locais
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ Referência de CLI e configuração

<details>
<summary><b>Expandir para ver todos os 16 subcomandos CLI, variáveis de ambiente, workspace e diferenças da nuvem</b></summary>

### 16 grupos de subcomandos CLI

| Comando | Função | Opções comuns |
|---|---|---|
| `send <URL>` | Enviar uma requisição única | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | Executar requisição por nome em uma coleção | caminho da coleção + nome + `-e` |
| `run <collection>` | Collection Runner | `-i` iterações, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | Importar / exportar v2.1 | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | Gerar código cliente em 13 linguagens | `-l` linguagem, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | Gerenciamento local | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | Depuração em tempo real e multiprotocolo | WebSocket / Server-Sent Events / MQTT em texto puro / GraphQL |
| `mock <collection>` / `perf` | Mock local e testes de desempenho | `--port`, `--delay` / `--iterations`, `--concurrency` |

> `codegen -l` suporta: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### Variáveis de ambiente e workspace

| Variável | Função |
|---|---|
| `PMRS_HOME` | Raiz do workspace (padrão `~/.postman-rs`, permissões macOS/Linux `0700`/`0600`) |
| `PMRS_PROXY` | Proxy HTTP/SOCKS (ex. `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | CA personalizada, certificados cliente mTLS ou ignorar verificação TLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Timeout de conexão, máx. redirecionamentos (10), tamanho máx. de resposta (`1..256` MB, padrão 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | Tema da GUI, aba lateral inicial, alternador de dados demo |

```text
~/.postman-rs/
├── collections/*.json    # Coleções
├── environments/*.json   # Ambientes
├── exports/              # Diretório padrão de exportação da GUI
├── cookies.json          # Cookie jar persistente
├── gui_theme.txt         # Preferência de tema da GUI
└── history.jsonl         # Histórico de requisições
```

### Detalhes de recursos e exclusões intencionais

- Autenticação: Bearer / Basic / API Key (header ou query), OAuth2 (`client_credentials` / `password` / `refresh_token` / `accessToken`).
- Precedência de escopo: `cli vars > iteration data > environment > collection > globals`, além de diversas variáveis dinâmicas `{{$random*}}`.
- Intencionalmente não implementado: engine JS completa (Hermes `pm.*` integral), painéis Socket.IO / gRPC e recursos de nuvem pagos (sync, colaboração, Mock na nuvem, Vault, IA).

</details>

---

<a id="faq"></a>
## ❓ Perguntas frequentes

<details>
<summary><b>Por que a versão para Windows não "instala"?</b></summary>
É um **executável único portátil sem instalador**. Dê um duplo clique diretamente em `pmrs-gui-windows-x64.exe`. Se o SmartScreen bloquear, clique em "Mais informações → Executar assim mesmo".
</details>

<details>
<summary><b>Como alterar o tema ou o fundo?</b></summary>
No menu suspenso "Tema" no canto superior direito há 8 temas (salvo automaticamente), ou defina `PMRS_GUI_THEME=0..7`.
</details>

<details>
<summary><b>Como obter a versão para macOS?</b></summary>
Binários Mach-O do macOS não podem ser compilados cruzadamente direto no Windows. Execute `scripts/build-macos.sh` em um Mac ou baixe o artefato de CI em [Releases](https://github.com/shuying-code/postman-rs/releases).
</details>

---

<a id="docs"></a>
## 📚 Documentação e licença

<details>
<summary><b>Expandir para ver o índice completo da documentação (manuais / arquitetura / 14 registros)</b></summary>

| Documento | Conteúdo |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Manual completo do usuário (ZH / EN) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Relatório principal de engenharia reversa |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | Matriz de recursos, remoção de limites e arquitetura |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Relatório de aceitação e auditorias de lacunas |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | Melhorias e registros de correções |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | Empacotamento macOS, feedback e índice |

</details>

<a id="community"></a>
## 🤝 Contribuição e feedback

Relatos de bugs e sugestões são bem-vindos em [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) (normalmente triados semanalmente). Leia antes o [guia de feedback](docs/FEEDBACK.md).

- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de segurança](SECURITY.md) · ⚖️ [Código de conduta](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 Contribuidores e tendências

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
  <p>⭐ Se o <b>postman-rs</b> ajudou você, deixe uma Star para apoiar o desenvolvimento open source!</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Mais projetos open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Voltar ao topo</a>)</p>
