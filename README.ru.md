<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>Локальный API-клиент в стиле Postman · Без аккаунта · Без оплаты · Без ограничений</b><br />
  Rust CLI (<code>pmrs</code>) + нативный десктопный GUI на <code>egui</code> (<code>pmrs-gui</code>), совместимый с форматом Postman Collection v2.1.</p>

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
    <a href="#highlights"><b>Ключевые особенности</b></a> ·
    <a href="#architecture"><b>Архитектура</b></a> ·
    <a href="#gui-releases"><b>GUI и загрузки</b></a> ·
    <a href="#quick-start"><b>Быстрый старт</b></a> ·
    <a href="#cli-config"><b>CLI и конфигурация</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Обратная связь</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 Скачать последнюю версию</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 Сообщить об ошибке</a> ·
    <a href="docs/用户操作手册.md">📖 Руководство пользователя</a> ·
    <a href="CHANGELOG.md">📜 Журнал изменений</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Содержание</kbd></summary>
  <ul>
  <li><a href="#highlights">Ключевые особенности</a></li>
  <li><a href="#architecture">Архитектура</a></li>
  <li><a href="#gui-releases">GUI и загрузки</a></li>
  <li><a href="#quick-start">Быстрый старт</a></li>
  <li><a href="#cli-config">CLI и конфигурация</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Обратная связь</a></li>
  <li><a href="#contributors-trends">Участники и динамика</a></li>
  </ul>
</details>

---

> [!TIP]
> **Ноль облака · Ноль аккаунтов · Ноль подписок · Ноль телеметрии**  
> Проект не подключается к облаку Postman и не содержит входа в систему, подписок, пробных периодов, Stripe или телеметрии. **Все локальные возможности доступны каждому без ограничений.**

---

<a id="highlights"></a>
## ✨ Ключевые особенности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ Два одиночных бинарника (CLI + GUI без WebView)</h3>
      <p>Включает консольный <code>pmrs</code> CLI и десктопный <code>pmrs-gui</code> на чистом Rust (<code>egui/eframe</code>): портативный, без окна консоли, с автозагрузкой системных CJK-шрифтов и 8 темами оформления.</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Совместимость с Postman v2.1 · Локальные файлы</h3>
      <p>Импортирует Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL и HAR, экспортирует v2.1. Рабочая область хранится в <code>~/.postman-rs</code> в виде JSON/JSONL, готовых для Git.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 Переменные · Проверки · Runner и нагрузочные тесты</h3>
      <p>5-уровневое рекурсивное разрешение <code>{{переменных}}</code>, динамические переменные, декларативные проверки и популярные <code>pm.test</code> / <code>pm.expect</code>, Runner с CSV/JSON и кодами выхода CI.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 Мультипротокол · Генерация кода на 13 языках</h3>
      <p>Встроенная поддержка HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, локального Mock-сервера и нагрузочного тестирования. Генерация кода в один клик для cURL, Rust, Python, JS, Go, Java, Swift и других языков.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Архитектура

**4-уровневая архитектура DDD и параллельное Cargo Workspace из 8 крейтов**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · без eframe)"]
    GUI["pmrs-gui (bin: pmrs-gui · без clap)"]
    UI["pmrs-ui (чистые панели egui / 8 тем)"]
    APP["pmrs-application (Runner / импорт-экспорт / нагрузка)"]
    SCR["pmrs-script (скрипты pm.* / декларативные проверки)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / хранилище)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / переменные / кодогенерация)"]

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

### Стек технологий

| Слой / Категория | Технологии / Примечания |
|---|---|
| HTTP-клиент | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, без OpenSSL) |
| Протоколы реального времени | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + нативные SSE / MQTT / Mock |
| Фреймворки CLI / GUI | `clap 4` (`derive`); `egui 0.29` / `eframe 0.29` (`glow` + системные CJK-шрифты, без WebView) |
| Сериализация и данные | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| Аутентификация и кодирование | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| Контейнерный образ | `Dockerfile` (`rust:1-slim` собирает `pmrs` CLI, **полностью пропускает дерево зависимостей GUI**) |

<details>
<summary><b>🧩 Показать преимущества разделения на 8 крейтов и структуру каталогов</b></summary>

| Слой / Крейт | Ответственность и изолированные зависимости | Прямая выгода |
|---|---|---|
| `crates/pmrs-domain` | Модель Collection v2.1, `ResponseRecord`, переменные, кодогенерация на 13 языках | Нет зависимостей сети/GUI; `.rmeta` собирается за ~1–2 с |
| `crates/pmrs-script` | Pre-request скрипты и декларативный движок проверок (в памяти) | Отделён от сети и UI; одна из 4 параллельных веток |
| `crates/pmrs-infra-http` | `reqwest`, SSE, локальное JSON-хранилище, утилиты подписи | Изолирует тяжёлые зависимости HTTP/TLS |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, локальный Mock | Компилируется параллельно с HTTP-слоем |
| `crates/pmrs-ui` | Выделен из прежнего `gui.rs` (330 КБ); чистые панели/темы/состояние `egui` | Правки UI не пересобирают сеть и `clap` |
| `crates/pmrs-application` | Runner, импорт/экспорт, нагрузочное тестирование; изолирует `serde_yaml` / `csv` | Концентрация зависимостей парсинга форматов |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap` CLI + интеграционные тесты (**без `eframe`/`egui`**) | Docker-сборка пропускает всё дерево зависимостей GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Тонкая оболочка `eframe` + асинхронный `mpsc` (**без `clap`**) | Физическая изоляция поставок CLI и GUI |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          Доменный слой: model / dto / variables / codegen
│   ├── pmrs-script/          Скрипты и проверки: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / локальное хранилище рабочей области
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / импорт-экспорт / нагрузочное тестирование
│   ├── pmrs-ui/              Библиотека UI на egui и темы
│   ├── pmrs-cli/             Точка входа CLI (pmrs) и интеграционные тесты
│   └── pmrs-gui/             Точка входа GUI (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    Скрипт сборки универсального бинарника macOS
├── docs/                     Руководство, анализ, матрица функций, архитектура и журналы исправлений
├── .github/workflows/        Единый workflow релизов (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ GUI и сборки для разных платформ

- **Многовкладочный GUI (`pmrs-gui`, китайский интерфейс)**: левая панель — Коллекции / Окружения / Глобальные / История / Инструменты / Консоль; справа — конструктор запросов (16 HTTP-методов, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, авторизация, описания Markdown, наследование от коллекций и папок). Панель ответа поддерживает подсветку JSON, форматирование, Cookies, проверки и тайминги.
- **8 цветовых тем**: 0 Postman Светлая, 1 Postman Тёмная, 2 Полуночный синий, 3 Графит, 4 Тёплый песок, 5 Лесной зелёный, 6 Сакура, 7 Высокий контраст (сохраняется в `~/.postman-rs/gui_theme.txt`, переопределяется через `PMRS_GUI_THEME=<0-7>`).

Скачайте из [последнего Release](https://github.com/shuying-code/postman-rs/releases) (включает `SHA256SUMS.txt`):

| Платформа | Статус | Готовый артефакт |
|---|---|---|
| Windows x64 | ✅ Собрано и проверено | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, портативный запуск) |
| macOS (Universal: arm64 + x86_64) | ✅ Сборка CI | `pmrs-macos-universal.tar.gz` (CLI + GUI, ad-hoc подпись) |
| Linux x64 | ✅ Сборка CI | `pmrs-linux-x64.tar.gz` (CLI + GUI, без OpenSSL) |
| Docker (CLI) | ✅ Опубликовано в GHCR | `ghcr.io/shuying-code/postman-rs:latest` |

> Если при первом запуске на macOS срабатывает Gatekeeper: `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 Быстрый старт

### Основные команды CLI

```bash
# 1) Отправка запроса
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) Импорт примеров коллекции и окружения
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) Запуск коллекции (Runner, данные + проверки)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) Генерация кода
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Запуск CLI в контейнере Docker
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### Сборка из исходников (Rust 1.80+)

```bash
cargo build --release
# Артефакты: target/release/pmrs(.exe)     — CLI
#            target/release/pmrs-gui(.exe) — GUI

# Универсальный бинарник macOS
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# Модульные тесты + локальные HTTP-интеграционные тесты
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ Справочник CLI и конфигурации

<details>
<summary><b>Показать все 16 групп подкоманд CLI, переменные окружения, структуру рабочей области и отличия от облака</b></summary>

### 16 групп подкоманд CLI

| Команда | Назначение | Основные флаги |
|---|---|---|
| `send <URL>` | Отправка одиночного запроса | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | Запуск запроса из коллекции по имени | путь к коллекции + имя запроса + `-e` |
| `run <collection>` | Collection Runner | `-i` итерации, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | Импорт / экспорт v2.1 | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | Генерация кода клиента (13 языков) | `-l` язык, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | Управление локальными активами | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | Отладка реального времени и протоколов | WebSocket / Server-Sent Events / открытый MQTT / GraphQL |
| `mock <collection>` / `perf` | Локальный Mock и нагрузочное тестирование | `--port`, `--delay` / `--iterations`, `--concurrency` |

> Поддерживаемые языки `codegen -l`: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### Переменные окружения и рабочая область

| Переменная | Назначение |
|---|---|
| `PMRS_HOME` | Корневой каталог рабочей области (по умолчанию `~/.postman-rs`, права macOS/Linux `0700`/`0600`) |
| `PMRS_PROXY` | HTTP/SOCKS-прокси (например, `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Свой CA, клиентские сертификаты mTLS или отключение проверки TLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Таймаут подключения, лимит редиректов (по умолчанию 10), макс. размер ответа (`1..256` МБ, по умолчанию 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | Тема GUI, стартовая вкладка боковой панели, переключатель демо-данных |

```text
~/.postman-rs/
├── collections/*.json    # Коллекции
├── environments/*.json   # Окружения
├── exports/              # Каталог экспорта GUI по умолчанию
├── cookies.json          # Постоянное хранилище Cookie
├── gui_theme.txt         # Сохранённая тема GUI
└── history.jsonl         # История запросов
```

### Детали возможностей и намеренно опущенные функции

- Аутентификация: Bearer / Basic / API Key (header или query), OAuth2 (`client_credentials` / `password` / `refresh_token` / `accessToken`).
- Приоритет областей: `cli vars > iteration data > environment > collection > globals`, плюс набор динамических переменных `{{$random*}}`.
- Намеренно не реализовано: полный JS-движок (полный Hermes `pm.*`), рабочие пространства Socket.IO / gRPC, платные облачные функции (синхронизация, совместная работа, облачный Mock, Vault, ИИ).

</details>

---

<a id="faq"></a>
## ❓ Частые вопросы

<details>
<summary><b>Почему версия для Windows «не устанавливается»?</b></summary>
Это **портативный исполняемый файл без установщика**. Просто запустите `pmrs-gui-windows-x64.exe` двойным щелчком. Если появится предупреждение SmartScreen, нажмите «Подробнее → Выполнить в любом случае».
</details>

<details>
<summary><b>Как сменить тему или фон?</b></summary>
В правом верхнем углу выберите одну из 8 тем в выпадающем списке (выбор сохраняется автоматически), либо задайте `PMRS_GUI_THEME=0..7`.
</details>

<details>
<summary><b>Как получить сборку для macOS?</b></summary>
Бинарники Mach-O для macOS нельзя напрямую кросс-компилировать на Windows. Запустите `scripts/build-macos.sh` на Mac или скачайте артефакт CI из [Releases](https://github.com/shuying-code/postman-rs/releases).
</details>

---

<a id="docs"></a>
## 📚 Документация и лицензия

<details>
<summary><b>Показать полный индекс документации (руководства / архитектура / 14 отчётов разработки)</b></summary>

| Документ | Содержание |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Полное руководство пользователя (ZH / EN) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | Основной отчёт по реверс-инжинирингу |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | Матрица функций, снятие ограничений и карта архитектуры |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | Отчёт приёмки и аудит расхождений |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | Улучшения функций и журналы исправлений |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | Сборка для macOS, обратная связь и индекс |

</details>

<a id="community"></a>
## 🤝 Участие и обратная связь

Сообщать о проблемах можно в [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose) (мейнтейнер обычно разбирает их раз в неделю). Перед отправкой ознакомьтесь с [руководством по обратной связи](docs/FEEDBACK.md).

- 📜 [Журнал изменений](CHANGELOG.md) · 🤝 [Участие в разработке](CONTRIBUTING.md) · 🔐 [Политика безопасности](SECURITY.md) · ⚖️ [Кодекс поведения](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 Участники и динамика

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
  <p>⭐ Если <b>postman-rs</b> оказался полезным, поставьте Star в поддержку открытого исходного кода!</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Другие open-source проекты (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Наверх</a>)</p>
