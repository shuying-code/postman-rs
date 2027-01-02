<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="postman-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>postman-rs (<code>pmrs</code>)</h1>

  <p><b>로컬 우선 · 계정 없음 · 무료 · 멤버십 제한 없는 Postman 스타일 API 클라이언트</b><br />
  Rust CLI (<code>pmrs</code>) + 순수 네이티브 <code>egui</code> 데스크톱 GUI (<code>pmrs-gui</code>), Postman Collection v2.1 호환.</p>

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
    <a href="#highlights"><b>핵심 기능</b></a> ·
    <a href="#architecture"><b>아키텍처</b></a> ·
    <a href="#gui-releases"><b>GUI 및 다운로드</b></a> ·
    <a href="#quick-start"><b>빠른 시작</b></a> ·
    <a href="#cli-config"><b>CLI 및 설정</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>피드백</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases/latest">📥 최신 버전 다운로드</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues/new/choose">🐛 이슈 등록</a> ·
    <a href="docs/用户操作手册.md">📖 사용자 매뉴얼</a> ·
    <a href="CHANGELOG.md">📜 변경 로그</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 목차</kbd></summary>
  <ul>
  <li><a href="#highlights">핵심 기능</a></li>
  <li><a href="#architecture">아키텍처</a></li>
  <li><a href="#gui-releases">GUI 및 다운로드</a></li>
  <li><a href="#quick-start">빠른 시작</a></li>
  <li><a href="#cli-config">CLI 및 설정</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">피드백</a></li>
  <li><a href="#contributors-trends">기여자 및 트렌드</a></li>
  </ul>
</details>

---

> [!TIP]
> **제로 클라우드 · 제로 계정 · 제로 구독 · 제로 텔레메트리**  
> 본 프로젝트는 Postman 클라우드에 연결하지 않으며 로그인, 구독, 체험판, Stripe, 텔레메트리가 전혀 없습니다. **모든 로컬 기능을 누구나 조건 없이 사용할 수 있습니다.**

---

<a id="highlights"></a>
## ✨ 핵심 기능

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ 이중 단일 바이너리 (CLI + 무 WebView GUI)</h3>
      <p>헤드리스 <code>pmrs</code> CLI와 순수 Rust <code>egui/eframe</code> 데스크톱 앱 <code>pmrs-gui</code>를 제공합니다(무설치, 콘솔 창 없음, 시스템 CJK 글꼴 자동 로드, 8개 컬러 테마).</p>
    </td>
    <td width="50%" valign="top">
      <h3>📦 Postman v2.1 호환 · 순수 로컬 파일</h3>
      <p>Postman v2.1/v2.0/v1, OpenAPI 3/Swagger 2, cURL, HAR 가져오기 및 v2.1 내보내기를 지원합니다. 워크스페이스는 <code>~/.postman-rs</code>의 순수 JSON/JSONL로 Git 관리가 간편합니다.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧪 변수 체계 · 단언 스크립트 · Runner 부하 테스트</h3>
      <p>5단계 <code>{{변수}}</code> 재귀 해석, 풍부한 동적 변수, 선언적 단언 및 주요 <code>pm.test</code> / <code>pm.expect</code>, CSV/JSON 데이터 기반 Runner와 CI 종료 코드를 지원합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌐 멀티 프로토콜 · 13개 언어 코드 생성</h3>
      <p>HTTP/OAuth2, WebSocket, SSE, MQTT, GraphQL, 로컬 Mock 및 성능 부하 테스트를 내장하고 cURL / Rust / Python / JS / Go / Java / Swift 등 13개 언어 코드를 원클릭 생성합니다.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ 아키텍처 설계

**4계층 DDD 아키텍처 및 8-Crate 병렬 Cargo Workspace**

```mermaid
flowchart TB
    CLI["pmrs-cli (bin: pmrs · eframe 없음)"]
    GUI["pmrs-gui (bin: pmrs-gui · clap 없음)"]
    UI["pmrs-ui (순수 egui 패널 / 8개 테마)"]
    APP["pmrs-application (Runner / 입출력 / 부하 테스트)"]
    SCR["pmrs-script (pm.* 스크립트 / 선언적 단언)"]
    HTTP["pmrs-infra-http (reqwest rustls / SSE / 저장소)"]
    RT["pmrs-infra-realtime (WebSocket / MQTT / Mock)"]
    DOM["pmrs-domain (Collection v2.1 / 변수 / 13개 언어 코드 생성)"]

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

### 기술 스택 요약

| 계층 / 분류 | 기술 / 설명 |
|---|---|
| HTTP 클라이언트 | `reqwest 0.12` (`blocking` / `json` / `multipart` / `rustls-tls` / `gzip` / `brotli` / `deflate` / `cookies` / `socks`, OpenSSL 비의존) |
| 실시간 프로토콜 | `tungstenite 0.29` (`rustls-tls-webpki-roots`, WebSocket) + 네이티브 SSE / MQTT / Mock |
| CLI / GUI 프레임워크 | `clap 4` (`derive`); `egui 0.29` / `eframe 0.29` (`glow` + 시스템 CJK 글꼴, WebView 없음) |
| 직렬화 및 데이터 | `serde` / `serde_json` / `serde_yaml` / `csv` / `regex` |
| 인증 및 인코딩 | `hmac` / `sha1` / `sha2` / `md-5` / `base64` / `cookie` / `url` |
| 컨테이너 이미지 | `Dockerfile` (`rust:1-slim`으로 `pmrs` CLI 빌드, **GUI 의존성 트리 100% 생략**) |

<details>
<summary><b>🧩 8-Crate 병렬 컴파일 이점 및 디렉터리 구조 펼치기</b></summary>

| 계층 / Crate | 책임 및 격리된 무거운 의존성 | 직접적 이점 |
|---|---|---|
| `crates/pmrs-domain` | Collection v2.1 모델, `ResponseRecord`, 변수, 13개 언어 코드 생성 | 네트워크/GUI 의존성 없음, 약 1–2초 내 `.rmeta` 생성 |
| `crates/pmrs-script` | pre-request 스크립트 및 선언적 단언 엔진(인메모리) | 네트워크 및 UI와 분리, 4병렬 브랜치 중 하나 |
| `crates/pmrs-infra-http` | `reqwest`, SSE, 로컬 JSON 저장소, 서명 유틸리티 | 무거운 HTTP/TLS 의존성 격리 |
| `crates/pmrs-infra-realtime` | `tungstenite` WebSocket TLS, MQTT, 로컬 Mock | HTTP 계층과 병렬 컴파일 |
| `crates/pmrs-ui` | 기존 330 KB `gui.rs`에서 분리한 순수 `egui` 패널/테마/상태 | UI 수정 시 네트워크 및 `clap` 재컴파일 생략 |
| `crates/pmrs-application` | Runner, 입출력, 부하 테스트; `serde_yaml` / `csv` 격리 | 포맷 파싱 의존성 집중 관리 |
| `crates/pmrs-cli` (bin: `pmrs`) | `clap` CLI + 통합 테스트 (**`eframe`/`egui` 없음**) | Docker 빌드 시 전체 GUI 의존성 트리 생략 |
| `crates/pmrs-gui` (bin: `pmrs-gui`) | 경량 `eframe` 호스트 + 비동기 `mpsc` 스케줄링 (**`clap` 없음**) | CLI/GUI 배포 셸 물리적 분리 |

```text
postman-rs/
├── crates/
│   ├── pmrs-domain/          도메인 계층: model / dto / variables / codegen
│   ├── pmrs-script/          스크립트 및 단언: scripting / tests_engine
│   ├── pmrs-infra-http/      HTTP / SSE / 로컬 워크스페이스 저장소
│   ├── pmrs-infra-realtime/  WebSocket / MQTT / Mock
│   ├── pmrs-application/     Runner / 입출력 / 부하 테스트
│   ├── pmrs-ui/              egui UI 라이브러리 및 테마
│   ├── pmrs-cli/             CLI 진입점 (pmrs) 및 통합 테스트
│   └── pmrs-gui/             GUI 진입점 (pmrs-gui)
├── examples/                 demo collection / environment / openapi.json / sample.curl
├── scripts/build-macos.sh    macOS 유니버설 바이너리 빌드 스크립트
├── docs/                     매뉴얼, 분석 보고서, 기능 매트릭스, 아키텍처 매핑 및 수정 기록
├── .github/workflows/        통합 릴리스 워크플로 (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE-MIT / LICENSE-APACHE
```

</details>

---

<a id="gui-releases"></a>
## 🖥️ GUI 및 플랫폼별 빌드

- **다중 탭 GUI (`pmrs-gui`, 중국어 UI)**: 왼쪽 사이드바(컬렉션 / 환경 / 전역 / 히스토리 / 도구 / 콘솔), 오른쪽 다중 탭 요청 빌더(16가지 HTTP 메서드, `none / form-data / x-www-form-urlencoded / raw / binary / GraphQL`, 인증, Markdown 설명, 컬렉션/폴더 상속). 응답 영역은 JSON 구문 강조, 정렬, Cookies, 테스트 단언 및 타이밍을 지원합니다.
- **8가지 컬러 테마**: 0 Postman 라이트, 1 Postman 다크, 2 미드나잇 블루, 3 그래파이트, 4 웜 샌드, 5 포레스트 그린, 6 사쿠라 핑크, 7 고대비(`~/.postman-rs/gui_theme.txt`에 저장, `PMRS_GUI_THEME=<0-7>`로 재정의 가능).

[최신 Release](https://github.com/shuying-code/postman-rs/releases)에서 다운로드 (`SHA256SUMS.txt` 포함):

| 플랫폼 | 상태 | 사전 빌드 아티팩트 |
|---|---|---|
| Windows x64 | ✅ 빌드 검증 완료 | `pmrs-windows-x64.zip` (CLI) · `pmrs-gui-windows-x64.zip` (GUI, 무설치 포터블) |
| macOS (Universal: arm64 + x86_64) | ✅ CI 빌드 | `pmrs-macos-universal.tar.gz` (CLI + GUI, ad-hoc 서명) |
| Linux x64 | ✅ CI 빌드 | `pmrs-linux-x64.tar.gz` (CLI + GUI, OpenSSL 비의존) |
| Docker (CLI) | ✅ GHCR 배포 | `ghcr.io/shuying-code/postman-rs:latest` |

> macOS 첫 실행 시 Gatekeeper가 차단하는 경우: `xattr -d com.apple.quarantine ./pmrs-macos-universal`.

---

<a id="quick-start"></a>
## 🚀 빠른 시작

### 자주 쓰는 CLI 명령어

```bash
# 1) 요청 전송
pmrs send "https://httpbin.org/get" -m GET -H "Accept: application/json"
pmrs send "{{baseUrl}}/users" -m POST -e examples/demo_environment.json \
  --body-type json -d '{"name":"z"}'

# 2) 예제 컬렉션 및 환경 가져오기
pmrs import examples/demo_collection.json --format postman
pmrs import examples/demo_environment.json --format postman
pmrs import examples/openapi.json --format openapi

# 3) 컬렉션 실행 (Runner, 데이터 기반 + 단언)
pmrs run examples/demo_collection.json -e examples/demo_environment.json -i 3
pmrs run collection.json -d data.csv --delay 200

# 4) 코드 생성
pmrs codegen --collection examples/demo_collection.json --item "Get Hello" --lang rust

# 5) Docker 컨테이너로 CLI 직접 실행
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/shuying-code/postman-rs:latest run examples/demo_collection.json -i 2
```

### 소스 빌드 (Rust 1.80+)

```bash
cargo build --release
# 결과물: target/release/pmrs(.exe)     —— CLI
#         target/release/pmrs-gui(.exe) —— GUI

# macOS 유니버설 바이너리
chmod +x scripts/build-macos.sh && ./scripts/build-macos.sh

# 단위 테스트 + 로컬 HTTP 통합 테스트
cargo test
```

---

<a id="cli-config"></a>
## ⚙️ CLI 및 설정 참고

<details>
<summary><b>16개 CLI 서브커맨드, 환경 변수, 워크스페이스 구조 및 클라우드 차이 펼치기</b></summary>

### 16개 CLI 서브커맨드

| 명령어 | 역할 | 주요 옵션 |
|---|---|---|
| `send <URL>` | 단일 요청 전송 | `-m`, `-H`, `-d`, `--body-type`, `-e`, `--save-history`, `--timeout` |
| `request` | 컬렉션의 요청을 이름으로 실행 | 컬렉션 경로 + 요청 이름 + `-e` |
| `run <collection>` | Collection Runner | `-i` 반복, `-d` CSV/JSON, `--delay`, `--folder`, `--bail`, `--report` |
| `import <file>` / `export <file>` | v2.1 가져오기 / 내보내기 | `--format postman\|openapi\|curl\|har\|auto`, `--no-save` / `-o` |
| `codegen` | 13개 언어 클라이언트 코드 생성 | `-l` 언어, `-c`/`-i`, `-u`/`-m` |
| `collection` / `env` / `globals` / `history` | 로컬 자산 관리 | `list/show/new/set/rm/rename/move/duplicate/export/clear` |
| `ws` / `sse` / `mqtt` / `graphql` | 실시간 및 멀티 프로토콜 디버깅 | WebSocket / Server-Sent Events / 평문 MQTT / GraphQL |
| `mock <collection>` / `perf` | 로컬 Mock 및 성능 부하 테스트 | `--port`, `--delay` / `--iterations`, `--concurrency` |

> `codegen -l` 지원 언어: `curl / http / rust / python / js / go / nodejs / java / csharp / php / ruby / powershell / swift`.

### 환경 변수 및 워크스페이스

| 변수 | 설명 |
|---|---|
| `PMRS_HOME` | 워크스페이스 루트(기본 `~/.postman-rs`, macOS/Linux 권한 `0700`/`0600`) |
| `PMRS_PROXY` | HTTP/SOCKS 프록시(예: `http://127.0.0.1:7890`, `socks5h://127.0.0.1:1080`) |
| `PMRS_CA_BUNDLE` / `PMRS_CLIENT_CERT` / `PMRS_CLIENT_KEY` / `PMRS_INSECURE` | 사용자 지정 CA, mTLS 클라이언트 인증서 또는 TLS 검증 건너뛰기 |
| `PMRS_CONNECT_TIMEOUT` / `PMRS_MAX_REDIRECTS` / `PMRS_MAX_RESPONSE_MB` | 연결 타임아웃, 최대 리다이렉트(기본 10), 최대 응답 크기(`1..256` MB, 기본 16) |
| `PMRS_GUI_THEME` / `PMRS_GUI_SIDEBAR` / `PMRS_GUI_DEMO` | GUI 테마, 초기 사이드바 탭, 데모 시드 토글 |

```text
~/.postman-rs/
├── collections/*.json    # 컬렉션
├── environments/*.json   # 환경
├── exports/              # GUI 기본 내보내기 폴더
├── cookies.json          # 영구 Cookie jar
├── gui_theme.txt         # GUI 테마 설정
└── history.jsonl         # 요청 히스토리
```

### 기능 세부사항 및 의도적으로 제외된 항목

- 인증: Bearer / Basic / API Key(header 또는 query), OAuth2(`client_credentials` / `password` / `refresh_token` / `accessToken`).
- 스코프 우선순위: `cli vars > iteration data > environment > collection > globals`, 다수의 `{{$random*}}` 동적 변수 내장.
- 의도적으로 미구현: 전체 JS 스크립트 엔진(Hermes `pm.*` 전체), Socket.IO / gRPC 워크벤치, 클라우드 동기화/협업/Mock/Vault/AI 등 유료 클라우드 기능.

</details>

---

<a id="faq"></a>
## ❓ 자주 묻는 질문

<details>
<summary><b>Windows 빌드는 왜 "설치"가 안 되나요?</b></summary>
본 프로젝트는 **설치가 필요 없는 포터블 단일 실행 파일**이며 설치 마법사가 없습니다. `pmrs-gui-windows-x64.exe`를 더블 클릭하면 바로 실행되며, SmartScreen이 나타나면 "추가 정보 → 실행"을 클릭하세요.
</details>

<details>
<summary><b>테마나 배경색은 어떻게 바꾸나요?</b></summary>
상단 바 오른쪽의 "테마" 드롭다운에서 8가지 색상을 고를 수 있으며 자동으로 저장됩니다. `PMRS_GUI_THEME=0..7`로 강제 지정할 수도 있습니다.
</details>

<details>
<summary><b>macOS 버전은 어떻게 얻나요?</b></summary>
macOS Mach-O 바이너리는 Windows에서 직접 크로스 컴파일할 수 없습니다. Mac에서 `scripts/build-macos.sh`를 실행하거나 [Releases](https://github.com/shuying-code/postman-rs/releases)에서 CI 아티팩트를 다운로드하세요.
</details>

---

<a id="docs"></a>
## 📚 문서 및 라이선스

<details>
<summary><b>전체 문서 목록 펼치기 (매뉴얼 / 아키텍처 / 14개 개발 기록)</b></summary>

| 문서 | 내용 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 전체 사용자 매뉴얼 (중 / 영) |
| [docs/01_Postman_12.34.4_逆向分析总报告.md](docs/01_Postman_12.34.4_逆向分析总报告.md) | 리버스 엔지니어링 메인 보고서 |
| [docs/02_补充一_功能矩阵与协议实现细节.md](docs/02_补充一_功能矩阵与协议实现细节.md) · [03](docs/03_补充二_登录·收费·会员限制与去除方案.md) · [04](docs/04_补充三_Rust复刻架构与API映射.md) | 기능 매트릭스, 제한 제거 및 아키텍처 매핑 |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06](docs/06_未复刻功能差距清单_两遍核对.md) · [07](docs/07_Postman功能复刻差距_第三轮两遍核对.md) · [10](docs/10_Postman功能复刻差距_第四轮两遍核对.md) | 검수 보고서 및 격차 점검 |
| [docs/08_界面中文化与请求体补全_2026-10-31.md](docs/08_界面中文化与请求体补全_2026-10-31.md) · [09](docs/09_P0-P3十批修复记录.md) · [11](docs/11_P0修复记录与验收.md) · [12](docs/12_P0-P3第五轮修复记录.md) · [14](docs/14_键值输入框各占一半修复.md) | 기능 개선 및 수정 기록 |
| [docs/13_macOS打包说明.md](docs/13_macOS打包说明.md) · [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/README.md](docs/README.md) | macOS 패키징, 피드백 및 색인 |

</details>

<a id="community"></a>
## 🤝 기여 및 피드백

버그나 제안은 [GitHub Issues](https://github.com/shuying-code/postman-rs/issues/new/choose)로 알려주세요(보통 주 1회 일괄 처리). 작성 전 [피드백 가이드](docs/FEEDBACK.md)를 확인해 주세요.

- 📜 [변경 로그](CHANGELOG.md) · 🤝 [기여 가이드](CONTRIBUTING.md) · 🔐 [보안 정책](SECURITY.md) · ⚖️ [행동 강령](CODE_OF_CONDUCT.md) · 📄 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)

---

<a id="contributors-trends"></a>

## 👥 기여자 및 트렌드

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
  <p>⭐ <b>postman-rs</b>가 도움이 되셨다면 Star로 오픈소스 개발을 응원해 주세요!</p>
  <p>
    <a href="https://github.com/shuying-code/postman-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/postman-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">더 많은 오픈소스 프로젝트 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 맨 위로 돌아가기</a>)</p>
