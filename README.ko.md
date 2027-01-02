<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# postman-rs (`pmrs`)

Rust로 작성된 **로컬·무계정·무료·회원 제한 없는** Postman 스타일 API 클라이언트. **Postman Collection v2.1** 호환, 크로스 플랫폼 단일 바이너리(Windows / macOS / Linux).

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/postman-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.80%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green">
  <img alt="Postman format" src="https://img.shields.io/badge/format-Postman%20v2.1-ff6c37">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/postman-rs?display_name=tag">
</p>

> Postman 클라우드에 연결하지 않으며 로그인·구독·체험·Stripe·텔레메트리가 없습니다.

---

## postman-rs를 선택하는 이유(왜 "무제한"인가)

Postman의 유료 제한은 주로 **클라우드 기능**에 적용됩니다. 본 도구는 **로컬** 기능만 구현하므로 계정·결제·할당량이 필요 없습니다.

- **CLI + GUI 단일 바이너리**(`pmrs` / `pmrs-gui`, WebView 불필요).
- **8-Crate 병렬 Workspace**: DDD 4계층 경계로 분리.

---

## 기능

모든 HTTP 메서드, 변수 `{{name}}`·동적 변수, Bearer/Basic/API Key/OAuth2, 컬렉션/환경/전역/기록, Collection Runner, 13개 언어 코드 생성, 가져오기(Postman/OpenAPI/cURL/HAR), 내보내기 v2.1, 선언적 어설션+`pm.test` 파싱, WebSocket/SSE/MQTT/GraphQL/Mock/성능 테스트, 프록시·mTLS·Cookie jar.

## 기술 스택 및 아키텍처

`reqwest 0.12`(`rustls`), `tungstenite 0.29`, `clap 4`, `egui/eframe 0.29`, `serde` / `serde_json` / `serde_yaml` / `csv` / `regex`, Rust `edition = "2021"`, thin-LTO.

```text
pmrs-cli (pmrs) / pmrs-gui (pmrs-gui) → pmrs-ui → pmrs-application
  → pmrs-script / pmrs-infra-http / pmrs-infra-realtime → pmrs-domain
```

### 왜 Crate 단위로 나누는가 — Cargo Workspace 멀티 Crate 병렬 빌드

Cargo는 `.rs` 파일이나 `[[bin]]` 타깃이 아니라 **Crate(Package)** 단위로 의존성을 해석하고 병렬 컴파일과 증분 캐시를 관리합니다. 단일 Crate에서는 프런트엔드 검사가 대부분 단일 스레드로 동작하며 한 줄만 고쳐도 전체를 다시 빌드합니다. 넓고 평탄한 DAG의 **Cargo Workspace**(가장 일반적이고 ROI가 높은 최적화)로 분리하면 상위 Crate가 `.rmeta`를 출력하자마자 하위 Crate들이 병렬 컴파일을 시작합니다. 여기에 `default-members = ["crates/pmrs-cli", "crates/pmrs-gui"]`와 계층형 Profile(`[profile.dev]`의 `debug = "line-tables-only"` 및 의존성 사전 최적화, `[profile.release-fast]`, `[profile.release]`의 `thin LTO`)을 결합해 개발과 릴리스 모두 빠르게 유지합니다.

```mermaid
flowchart BT
    subgraph L0["L0: DDD 순수 도메인 계층 (1–2s .rmeta / 네트워크·GUI 제로)"]
        pmrs_domain["pmrs-domain<br/>Collection v2.1 / ResponseRecord / codegen"]
    end

    subgraph L1["L1: 4병렬 멀티코어 계층"]
        pmrs_script["pmrs-script<br/>스크립트 및 단언 엔진"]
        pmrs_infra_http["pmrs-infra-http<br/>reqwest / rustls"]
        pmrs_infra_realtime["pmrs-infra-realtime<br/>tungstenite / MQTT / Mock"]
        pmrs_ui["pmrs-ui<br/>330 KB gui.rs 분리 / 순수 egui"]
    end

    subgraph L2["L2: 애플리케이션 오케스트레이션"]
        pmrs_application["pmrs-application<br/>Runner / serde_yaml / csv"]
    end

    subgraph L3["L3: 물리적으로 분리된 배포 셸 (default-members)"]
        pmrs_cli["pmrs-cli (bin: pmrs)<br/>clap 전용 / eframe 제로"]
        pmrs_gui["pmrs-gui (bin: pmrs-gui)<br/>얇은 eframe / clap 제로"]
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

| 계층 / Crate | 분리한 무거운 의존성 / 디커플링 경계 | 직접 이점 |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 모델, `ResponseRecord`, 변수, 13개 언어 코드 생성(네트워크/GUI 없음) | `ResponseRecord`를 하위로 내려 스크립트/단언의 `reqwest` 역방향 대기 제거, ~1–2초 내 `.rmeta` 생성 |
| `crates/pmrs-script` | pre-request 스크립트 및 선언적 단언 엔진(순수 메모리) | 네트워크·UI와 완전 분리, 4병렬 중 1갈래 |
| `crates/pmrs-infra-http` | `reqwest`(blocking/rustls/cookies/socks), SSE, 로컬 JSON 저장, HMAC/SHA/MD5 서명 | 무거운 HTTP/TLS 의존성 격리, 4병렬 중 1갈래 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, 로컬 Mock 서버 | HTTP와 블로킹 없이 병렬 컴파일, 4병렬 중 1갈래 |
| `crates/pmrs-ui` | 기존 330 KB / 7,109줄 `gui.rs`에서 분리; 순수 `egui` 패널/테마/상태(네트워크 없음) | 단일 대형 파일 병목 제거 및 4병렬 컴파일 |
| `crates/pmrs-application` | Runner, Postman/OpenAPI/cURL/HAR 입출력, 성능 테스트(`serde_yaml`/`csv` 격리) | 파서 의존성이 하위 계층으로 번지는 것을 차단 |
| `crates/pmrs-cli`(bin: `pmrs`) | `clap` derive CLI + 통합 테스트(**`eframe`/`egui` 의존성 0**) | 단일 Crate 함정 제거: 기존 `Dockerfile`의 `--bin pmrs`도 모든 GUI 의존성을 받아 컴파일했음 |
| `crates/pmrs-gui`(bin: `pmrs-gui`) | 얇은 `eframe` 창 호스트 + `mpsc` 워커 스케줄링(**`clap` 의존성 0**) | CLI와 GUI 배포 셸의 물리적 분리 |

**증분 및 크로스 타깃 빌드 이점:**

- **Docker / CLI에서 GUI 의존성 트리 100% 생략**: `pmrs-cli`(`--bin pmrs`) 빌드 시 `eframe`/`egui`/`glow`/`winit`를 다운로드하거나 컴파일하지 않습니다.
- **UI 수정 시 빠른 증분 빌드**: `pmrs-ui` 수정 시 `reqwest`, `tungstenite`, `clap` 재컴파일을 건너뜁니다.
- **선택적 고속 테스트**: `cargo test -p pmrs-cli` 또는 `cargo test -p pmrs-script`는 GUI 없이 빠르게 실행됩니다.
- **4병렬 평탄 DAG**: `pmrs-domain` `.rmeta` 출력 직후 `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-ui`가 동시에 컴파일됩니다.

## GUI(pmrs-gui)

순수 Rust + `egui/eframe` 데스크톱 앱(멀티 탭, Body 편집기, 콘솔, **8개 테마**).

## 지원 플랫폼

| 플랫폼 | 상태 | 비고 |
|---|---|---|
| Windows x64 | ✅ 검증 완료 | `pmrs-windows-x64.zip`, `pmrs-gui-windows-x64.zip` |
| macOS (universal) | ✅ CI 빌드 | `release.yml` (또는 `scripts/build-macos.sh`) |
| Linux x64 | ✅ CI 빌드 | `release.yml` (CLI + GUI) |

## 빌드

```bash
cargo build --release
```

## 사전 빌드 / 크로스 플랫폼 산출물

- **Releases**: <https://github.com/shuying-code/postman-rs/releases>
- **통합 워크플로**: `.github/workflows/release.yml` (`Release Build`) — `vXX.XX.XX` 자동 증가, 3플랫폼 산출물, `SHA256SUMS.txt`, GHCR CLI 이미지.

```bash
docker pull ghcr.io/shuying-code/postman-rs:latest
docker run --rm ghcr.io/shuying-code/postman-rs:latest send "https://httpbin.org/get" -m GET
```

## 사용법

```bash
pmrs send "https://httpbin.org/get" -m GET
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust
```

## 설정

| 환경 변수 | 설명 |
|---|---|
| `PMRS_HOME` | 워크스페이스(기본 `~/.postman-rs`) |
| `PMRS_PROXY` / `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | 프록시·TLS/mTLS |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | 타임아웃·리다이렉트·최대 응답 크기(기본 16 MiB) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` | GUI 테마(`0..7`)·초기 사이드바(`0..5`) |

## 워크스페이스 및 데이터 디렉터리

기본 `~/.postman-rs`(`collections/`, `environments/`, `exports/`, `cookies.json`, `gui_theme.txt`, `history.jsonl`).

## API / CLI 개요

16개 서브커맨드: `send`, `request`, `run`, `import`, `export`, `codegen`, `collection`, `env`, `globals`, `history`, `ws`, `sse`, `mqtt`, `graphql`, `mock`, `perf`.

## 프로젝트 구조

**8-Crate 병렬 Cargo Workspace**: `crates/pmrs-domain`, `pmrs-script`, `pmrs-infra-http`, `pmrs-infra-realtime`, `pmrs-application`, `pmrs-ui`, `pmrs-cli`, `pmrs-gui` (+ `examples/`, `scripts/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## 검증

`cargo test` (`crates/pmrs-cli/tests/integration.rs`), `cargo build --release`.

## FAQ

**Q: Windows에서 설치가 안 되나요?** 무설치 포터블 단일 실행 파일입니다. `pmrs-gui-windows-x64.exe`를 더블 클릭하세요.

**Q: 테마 변경은?** 우상단 드롭다운 또는 `PMRS_GUI_THEME=0..7`.

## 피드백(Issues)

<https://github.com/shuying-code/postman-rs/issues/new/choose> (**[가이드](docs/FEEDBACK.md)** 참고). 보통 **주 1회** 처리합니다.

## 업데이트 요약

- **8-Crate 병렬 Workspace (v0.2.0)**, 통합 **`.github/workflows/release.yml`**, 중국어 라인 주석 정비, P0–P3 기능 강화. 상세: [CHANGELOG.md](CHANGELOG.md).

## 문서

| 파일 | 내용 |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 영문 매뉴얼 |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 중문 매뉴얼 |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) | macOS 패키징 안내 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/README.md](docs/README.md) | 문서 색인 |
| [CHANGELOG.md](CHANGELOG.md) | 변경 로그 |

## 라이선스

MIT OR Apache-2.0. 독립 구현이며 Postman 상표 자산은 포함하지 않습니다.
