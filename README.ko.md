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
