<p align="center">🌐 <b>Язык</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

**Локальный API-клиент без аккаунтов, оплаты и ограничений подписки** в стиле Postman на Rust. Совместим с **Postman Collection v2.1**, кроссплатформенный (Windows / macOS / Linux).

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Не подключается к облаку Postman: без входа, подписок, триала, Stripe и телеметрии.

---

## Почему postman-rs (почему «без ограничений»)

Платные ограничения Postman относятся к **облачным функциям**. Этот инструмент реализует только **локальные** возможности без аккаунта и квот.

- **Два бинарника**: `pmrs` (CLI) и `pmrs-gui` (чистый Rust `egui/eframe` без WebView).
- **8-Crate параллельный Workspace**: архитектура DDD из 4 слоёв.

---

## Возможности

Все HTTP-методы, переменные `{{name}}` и динамические переменные, Bearer/Basic/API Key/OAuth2, коллекции/окружения/глобальные/история, Collection Runner, генерация кода для 13 языков, импорт (Postman/OpenAPI/cURL/HAR), экспорт v2.1, декларативные проверки + `pm.test`, WebSocket/SSE/MQTT/GraphQL/Mock/perf, прокси, mTLS, Cookie jar.

## Стек технологий и архитектура

`reqwest 0.12` (`rustls`), `tungstenite 0.29`, `clap 4`, `egui/eframe 0.29`, `serde` / `serde_json` / `serde_yaml` / `csv` / `regex`, Rust `edition = "2021"`, thin-LTO.

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

### Зачем делить на Crate — параллельная сборка Cargo Workspace (Multi-Crate)

Cargo разрешает зависимости, планирует параллельную компиляцию и кэширует инкрементальные артефакты на уровне **Crate (Package)**, а не отдельных `.rs`-файлов или `[[bin]]`-таргетов. В одном crate фронтенд-проверки идут в основном в один поток, и любая правка пересобирает всё. Разделение на широкий плоский DAG **Cargo Workspace** (самая распространённая оптимизация с максимальным ROI) позволяет зависимым crate начинать параллельную компиляцию сразу после выпуска `.rmeta` вышестоящими пакетами. В сочетании с `default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]` и многоуровневыми профилями (`[profile.dev]` с `debug = "line-tables-only"` и оптимизацией зависимостей, `[profile.release-fast]`, `[profile.release]` с `thin LTO`) ускоряются и разработка, и релизные сборки.

```mermaid
flowchart BT
    subgraph L0["L0: Чистый DDD-домен (1–2s .rmeta / без сети и GUI)"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: 4-поточный параллельный слой"]
        pmrs_script["pmrs-script<br/>скрипты и проверки"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>выделен из 330 KB gui.rs / чистый egui"]
    end

    subgraph L2["L2: Оркестрация приложения"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: Физически разделённые оболочки (default-members)"]
        pmrs_cli["pmrs-cli (bin: pmrs)<br/>только clap / без eframe"]
        pmrs_gui["pmrs-gui (bin: pmrs-gui)<br/>тонкий eframe / без clap"]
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

| Слой / Crate | Изолированные тяжёлые зависимости / граница развязки | Прямая выгода |
|---|---|---|
| `crates/pmrs-domain` | Модели Collection v2.1, `ResponseRecord`, переменные, codegen для 13 языков (без сети/GUI) | Вынос `ResponseRecord` разрывает обратное ожидание `reqwest` со стороны скриптов/тестов; `.rmeta` за ~1–2 с |
| `crates/pmrs-script` | Pre-request скрипты и декларативные проверки (чисто в памяти) | Полная развязка от сети и UI; 1 из 4 параллельных веток |
| `crates/pmrs-infra-http` | `reqwest` (blocking/rustls/cookies/socks), SSE, локальное JSON-хранилище, HMAC/SHA/MD5 | Изоляция тяжёлых HTTP/TLS-зависимостей; 1 из 4 веток |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, локальный Mock-сервер | Собирается параллельно с HTTP без блокировки; 1 из 4 веток |
| `crates/pmrs-ui` | Выделен из прежнего `gui.rs` (330 КБ / 7 109 строк); чистые панели/темы/состояние `egui` (без сети) | Устранён монолитный тормоз фронтенда; 4-сторонняя параллельная сборка |
| `crates/pmrs-application` | Runner, импорт/экспорт Postman/OpenAPI/cURL/HAR, бенчмарки; изоляция `serde_yaml`/`csv` | Тяжёлые парсеры не проникают в базовые слои |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap` derive CLI + интеграционные тесты (**ноль зависимостей `eframe`/`egui`**) | Устранена ловушка одного crate: старый `Dockerfile` с `--bin pmrs` всё равно качал и собирал весь GUI |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | Тонкий хост `eframe` + диспетчеризация `mpsc` (**ноль зависимостей `clap`**) | Физическое разделение CLI и GUI |

**Преимущества инкрементальной и кросс-целевой сборки:**

- **Docker / CLI на 100% пропускает дерево GUI**: сборка `pmrs-cli` (`--bin pmrs`) не скачивает и не компилирует `eframe`/`egui`/`glow`/`winit`.
- **Быстрые правки UI**: изменения в `pmrs-ui` не пересобирают `reqwest`, `tungstenite` и `clap`.
- **Точечные тесты**: `cargo test -p pmrs-cli` и `cargo test -p pmrs-script` выполняются быстро без GUI.
- **4-сторонняя параллельность DAG**: после `.rmeta` от `pmrs-domain` четыре crate (`pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-ui`) компилируются одновременно.

## GUI (pmrs-gui)

Настольное приложение на `egui/eframe` (вкладки, редактор тела запроса, консоль, **8 тем**).

## Поддерживаемые платформы

| Платформа | Статус | Примечание |
|---|---|---|
| Windows x64 | ✅ проверено | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal) | ✅ сборка CI | `release.yml` (или `scripts/build-macos.sh`) |
| Linux x64 | ✅ сборка CI | `release.yml` (CLI + GUI) |

## Сборка

```bash
cargo build --release
```

## Готовые / кроссплатформенные артефакты

- **Releases**: <https://github.com/shuying-code/postman-rs/releases>
- **Единый workflow**: `.github/workflows/release.yml` (`Release Build`) — автоинкремент `vXX.XX.XX`, сборка для 3 платформ, `SHA256SUMS.txt` и GHCR-образ CLI.

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## Использование

```bash
pmrs send "https://httpbin.org/get" -m GET
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
```

## Конфигурация

| Переменная | Описание |
|---|---|
| `PMRS_HOME` | Рабочая область (по умолчанию `~/.postman-rs`) |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | Прокси и TLS/mTLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | Таймаут, редиректы, макс. размер ответа (16 МиБ) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | Тема GUI (`0..7`) и вкладка сайдбара (`0..5`) |

## Рабочая область и данные

По умолчанию `~/.postman-rs` (`collections/`, `environments/`, `exports/`, `cookies.json`, `gui_theme.txt`, `history.jsonl`).

## API / CLI

16 подкоманд: `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`.

## Структура проекта

**8-Crate параллельный Cargo Workspace**: `crates/pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui` (+ `examples/`, `scripts/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Проверка

`cargo test` (`crates/pmrs-cli/tests/integration.rs`), `cargo build --release`.

## FAQ

**Q: Почему нельзя «установить» на Windows?** Это портативный однофайловый запуск — просто откройте `pmrs-gui-windows-x64.exe`. **Q: Как сменить тему?** Выпадающий список в шапке или `PMRS_GUI_THEME=0..7`.

## Обратная связь (Issues)

<https://github.com/shuying-code/postman-rs/issues/new/choose> (см. **[руководство](docs/FEEDBACK.md)**). Разбор **раз в неделю**.

## Сводка обновлений

- **8-Crate Workspace (v0.2.0)**, единый **`.github/workflows/release.yml`**, китайские построчные комментарии, улучшения P0–P3. См. [CHANGELOG.md](CHANGELOG.md).

## Документация

| Файл | Описание |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Руководство (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Руководство (ZH) |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | Сборка macOS |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Обратная связь |
| [docs/README.md](docs/README.md) | Индекс документации |
| [CHANGELOG.md](CHANGELOG.md) | Журнал изменений |

## Лицензия

MIT OR Apache-2.0. Независимая реализация без товарных знаков Postman.
