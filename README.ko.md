# iFreeSftp

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Русский](README.ru.md) | [Español](README.es.md) | [日本語](README.ja.md) | [Deutsch](README.de.md) | 한국어 | [Français](README.fr.md) | [Português (Brasil)](README.pt-BR.md)

Windows 및 Linux용 듀얼 패인·멀티 탭 SFTP 클라이언트 — 빠르고, 안전하며, 완전히 무료입니다. Rust + egui 네이티브 구현, 단일 파일 바이너리, 번들 런타임 없음.

![Version](https://img.shields.io/badge/version-0.9.4-4C8BF5) ![License](https://img.shields.io/badge/license-AGPL--3.0-4C8BF5) ![Platform](https://img.shields.io/badge/platform-Windows_%7C_Linux-4C8BF5)

웹사이트 <https://ifrees.top> · 릴리스 <https://github.com/iFreeshine/iFreeSftp/releases> · 등록 코드 받기 <https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115>

> **영구 무료**: 모든 기능은 모든 사용자에게 언제나 무료입니다. 서포터 배지는 순전히 자발적인 명예의 표시일 뿐이며, 등록은 어떤 기능도 잠금 해제하거나 제한하지 않습니다.
>
> **라이선스**: [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html)로 배포됩니다. 이 저장소는 **공개된 소스 스냅샷**입니다 — 등록·업데이트 등 비공개 모듈의 코드는 의도적으로 제외되어 있습니다. 이 소스로 빌드하면 별도의 작업 없이 바로 동작합니다(활성화 항목 없음, 아래 빌드 참조). 이 스냅샷은 소개와 포킹을 위해 공개된 것이며 **릴리스 애플리케이션과 일치함을 보장하지 않습니다**.

---

## 스크린샷

| | |
|---|---|
| ![듀얼 패인, 다크 테마](docs/screenshots/1.png) | ![듀얼 패인, 라이트 테마](docs/screenshots/2.png) |
| ![세션 가져오기](docs/screenshots/3.png) | ![체크섬](docs/screenshots/4.png) |

## 왜 iFreeSftp인가

- **초고속 멀티 폴더 전송** — 임계값을 넘는 디렉터리는 서버에서 tar로 하나의 스트림에 묶여 도착지에서 풀립니다. 10,000개 파일의 트리가 파일마다 왕복하는 대신 한 번의 왕복으로 이동합니다. 업로드, 다운로드, 같은 호스트의 원격→원격 전송 모두 동일하게 처리되며, 파일 단위 자동 폴백, 바이트 오프셋 재개, 전송 후 해시 검증(SHA-256/512/SM3, 로컬과 서버에서 계산)으로 손상을 조기에 잡아냅니다
- **파일 단위 충돌 결정** — 덮어쓰기 대화상자가 곧 체크리스트입니다. 덮어쓸 파일만 정확히 체크하고 나머지는 해제하며, 일괄 전체 선택도 지원합니다. 대상이 원본보다 새 항목은 기본적으로 해제 상태이므로, 파일 하나가 바뀌었다고 해서 전부 아니면 전부를 선택하도록 강요하지 않습니다
- **듀얼 패인, IDE 스타일 멀티 탭** — 두 폴더 창 모두 독립적인 탭(로컬 또는 원격)을 가지므로, 창을 오가지 않고도 여러 호스트에서 동시에 작업할 수 있습니다
- **내장 MCP 서버** — AI 어시스턴트를 서버에 연결합니다. Claude Desktop, Cursor 같은 MCP 클라이언트가 기존 호스트를 통해 원격 디렉터리를 탐색하고 파일을 이동하며, 경로 허용 목록, 2단계 삭제 확인, 전체 감사 로그가 내장되어 있습니다([docs/mcp.md](docs/mcp.md) 참조)
- **원클릭 호스트 가져오기** — WinSCP, FileZilla, PuTTY, OpenSSH 설정에서 갈아타나요? 호스트가 그대로 따라옵니다. 동의 우선의 로컬 스캔, 중복 감지 미리보기, 가져올 항목을 체크하는 방식이며, 연결 메타데이터만 이동하고 비밀번호는 절대 읽지 않습니다
- **기본적으로 안전** — 호스트 지문은 첫 연결 시 확인(SHA256)된 뒤 고정되고, 서버 키가 바뀌면 중간자 공격을 막기 위해 즉시 거부합니다. 비밀번호는 암호화되어 저장되며, 원격에서 전달된 모든 링크(공지, 업데이트, 구매)는 열리기 전에 엄격한 http(s) 전용 실행 가드를 통과합니다
- **원격 편집과 저장 후 업로드를 지원하는 내장 편집기** — 임시 사본을 내려받아 편집하고 저장하면 자동으로 업로드됩니다. mtime 충돌 감지가 그 사이 파일이 변경되면 경고합니다
- **실제 파일 매니저 수준의 사용성** — 드래그 & 드롭 전송, 고무줄 다중 선택, 동기 탐색 파일 비교, 파일별 진행률과 재시도를 갖춘 전송 대기열
- **서버 도구 내장** — 실시간 조회가 가능한 chmod 그리드, 서버 측 체크섬, 전체 세션 로그를 갖춘 호스트 명령 콘솔. 빠른 디렉터리 삭제를 위한 서버 측 `rm -rf`와 SFTP 재귀 폴백
- **세심한 연결 처리** — 연결/작업 타임아웃, 지연 후 재시도, keep-alive. 오류는 영원히 멈추는 대신 상태 표시줄과 로그 패널에 표시됩니다
- **단일 파일, 설치 불필요** — 포터블 파일 하나, 설치할 런타임 없음. 시스템 DLL만 임포트 테이블에 담은 Windows exe 또는 Linux tar.gz. 다크/라이트 테마, 영어와 중국어 UI를 실행 중 전환 가능

## 비교

Windows의 주류 SFTP 클라이언트와 비교하면 다음과 같습니다(각 벤더의 공개 문서를 기준으로 정리, 2026년 10월 — 정정은 issue로 환영):

| | iFreeSftp | WinSCP | FileZilla | MobaXterm |
|---|---|---|---|---|
| 라이선스 | AGPL-3.0, 무료 | GPL, 무료 | GPL, 무료 | 프리미엄(Home 에디션 제한, Pro 유료) |
| **양쪽** 모두의 듀얼 패인, 독립 탭 | ✓ | 세션만 탭, 패인 고정 | 패인 고정, 탭 없음 | 터미널 탭 + 사이드바 SFTP 브라우저 |
| 서버 측 직접 원격→원격 | △ 계획됨 — 같은 호스트 복사는 현재 하나의 묶음 스트림(tar)으로 내 컴퓨터를 경유 | 파일마다 내 PC를 통해 재전송 | ✗ 미지원 | ✗ 미지원 |
| 자동 재업로드가 되는 원격 편집 | ✓ | ✓ | △ 저장 시 확인 | △ SFTP 브라우저 경유 |
| 동기 탐색 두 폴더 비교 | ✓ | ✓ (synchronize) | ✗ | ✗ |
| 서버 측 체크섬(SHA-256/512, SM3) | ✓ (SM3은 서버 측 openssl로만) | ✓ | ✗ | ✗ |
| 포터블 단일 exe, 설치 불필요 | ✓ | ✓ | △ | ✓ |
| 내장 MCP 서버(AI 연동) | ✓ | ✗ 미내장 | ✗ | ✗ |

## 다운로드

최신 `iFreeSftp-vX.Y.Z-win-x64.zip`을 [GitHub Releases](https://github.com/iFreeshine/iFreeSftp/releases) 페이지 또는 [ifrees.top](https://ifrees.top)에서 내려받습니다:

```
ifreeSftp.exe           # single exe — that's all (no runtime, no DLLs to bundle)
```

아무 위치에나 압축을 풀고 `ifreeSftp.exe`를 실행합니다. 또는 아래와 같이 소스에서 빌드합니다.

> 위 링크에서만 내려받으십시오. 제3자가 재포장한 사본은 무결성이 보장되지 않습니다.

## 스크린샷

<!-- TODO: Rust UI screenshots pending — see MIGRATION.md §7. Do not reuse the C#/WinUI 3 screenshots. -->

## 소스에서 빌드

요구 사항: Windows와 [Rust](https://rustup.rs)(`rust-toolchain.toml`로 고정된 툴체인).

```powershell
.\build.ps1 build      # Debug build (compiles out of the box)
.\build.ps1 test       # cargo test
.\build.ps1 run        # Build and run
.\build.ps1 release    # Release source-verification build -> release\ifreeSftp-<ver>-win64.exe (runs version checks first; NOT a release artifact - release builds come from the private repo)
.\build.ps1 clean      # Clean
```

참고: 오프라인 등록 검증에는 비공개 클로즈드 소스 모듈이 필요하며 이 저장소에서는 **제공되지 않습니다**. 이 소스로 컴파일한 빌드에는 활성화 항목이 없을 뿐입니다. **릴리스 애플리케이션(Windows 64비트, Microsoft Store, Linux)은 비공개 개발 저장소에서 빌드되며 항상 등록 기능을 포함합니다** — 이 소개용 스냅샷이 그와 일치함을 보장하지 않습니다.

## 저장소 구조

```
ifreeSftp/                     # Rust workspace (src/ + build.rs + Cargo.toml + toolchain pins)
tools/
└── check-version.ps1          # Version consistency gate (Cargo.toml <-> README badge <-> CHANGELOG)
.github/workflows/build.yml    # CI: source build + test on push/PR
docs/screenshots/              # Screenshots
build.ps1                      # Build script
MIGRATION.md                   # Update & release rules for this repository (read before changing)
```

## 기능

| 모듈 | 주요 기능 |
|---|---|
| 메인 창 | **듀얼 패인 + 멀티 탭**: 양쪽 모두 독립 탭 보유(IDE 스타일 탭 스트립); 탭별 로컬 탐색 또는 원격 연결; 전송 대기열, 호스트 명령/로그 패널 |
| 연결 | russh(ring 백엔드) 연결, 비밀번호 또는 개인 키 인증(OpenSSH/PEM), keep-alive |
| 호스트 관리자 | 호스트 카드: 추가/편집/복제/삭제, 클릭으로 연결, 활성 호스트 강조 |
| 세션 가져오기 | WinSCP(INI/레지스트리), FileZilla 사이트 관리자, PuTTY, OpenSSH `~/.ssh/config`, iFreeSftp 자체 아카이브에서 원클릭 가져오기. 동의 우선 마법사, 미리보기와 중복 제거 포함. 비밀번호와 로그인 명령은 절대 가져오지 않으며 연결 메타데이터만 이동 |
| 연결 보안 | 첫 연결 시 호스트 지문(SHA256) 확인 후 기억; 서버 키 변경 시 즉시 거부(MITM 방어) |
| 타임아웃과 재시도 | 연결 타임아웃, 작업별 타임아웃(오류는 상태 표시줄과 로그 패널에 표시), 최대 재시도, 재시도 지연, keep-alive 간격 |
| 전송 | 드래그 & 드롭과 컨텍스트 메뉴 전송; 파일 수가 임계값을 넘으면 디렉터리 전송을 하나의 tar 스트림으로 묶음(파일 단위 폴백); 재개 가능한 전송; 대기/실패 탭이 있는 전송 대기열과 전체 재실행; 디렉터리 루프 및 128단계 깊이 보호 |
| 전송 후 검증 | 선택적 양측 해싱(SHA-256/512/SM3): 항상 로컬에서 계산하고, 가능하면 exec 채널로 서버 측 명령도 실행. 불일치 파일은 실패로 표시되며, 한쪽이라도 해시를 만들 수 없으면 해당 파일의 검증은 건너뜀(기능 매트릭스 참조) |
| 설정 | 카테고리(모양/연결/편집기/전송/등록), 즉시 적용, `%LOCALAPPDATA%\iFreeSftp\` 아래 JSON으로 저장 |
| 서포터 배지 | ifrees.top 배포판에서 등록 코드 활성화(오프라인 ECDsa P-256 검증), 금색 '서포터' 배지, 원격 공지(이 저장소 소스로 컴파일한 빌드에는 활성화가 포함되지 않음). 등록은 절대 기능을 바꾸지 않음 |
| 현지화 | 한국어/English/简体中文/繁體中文/Русский/Español/日本語/Deutsch/Français/Português (Brasil) 실행 중 전환, exe 옆 `locales\*.toml` 커뮤니티 언어 팩도 지원; 모든 문자열 다국어화 |
| 테마 | 다크 / 라이트 |
| 파일 편집 | 내장 편집기: 내용 기반 '편집' 메뉴(확장자 목록이 아닌 첫 8 KB 탐지), 줄 번호, 찾기, 되돌리기. 외부 편집기 지원 |
| 원격 편집 | 임시 사본 내려받기 + 저장 시 자동 업로드; 확인 대화상자가 있는 mtime 충돌 감지; 호스트별 임시 파일 정리 |
| 컨텍스트 메뉴 | 완전한 로컬 메뉴(반대쪽으로 전송, 편집, 이름 바꾸기, 삭제, 새 폴더/파일, 새로 고침). 원격 메뉴는 실시간 조회 chmod 그리드와 SHA-256/SHA-512/SM3 체크섬 추가 |
| 파일 비교 | 동기 탐색 활성화 시. 두 목록을 이름으로 대응 정렬하고 한쪽에만 있는 항목(주의)과 크기/mtime이 다른 행(치명적)을 강조 |
| 고무줄 선택 | 두 목록에서 드래그로 여러 항목 선택, Ctrl로 추가 |
| MCP 서버 | 릴리스 빌드에 내장된 MCP(Model Context Protocol) 서버: 세션, 탐색, 전송, 삭제를 다루는 18개 도구. 경로 허용 목록(`allow_roots`), 속도 제한, 확인 토큰이 있는 2단계 삭제, 감사 로그 — [docs/mcp.md](docs/mcp.md) 참조 |

## 아키텍처

서버 백엔드 없는 데스크톱 앱; 단일 워크스페이스 크레이트:

- **UI**: egui 0.37 / eframe — `src/ui/`(패인, 대화상자, 호스트 패널, 설정, 편집기 창, 가져오기 마법사)
- **SSH/SFTP**: russh 0.65(ring 백엔드) + russh-sftp 3.0. 전용 워커 스레드가 current-thread tokio 런타임을 구동하고, UI 스레드는 채널로 명령/이벤트를 주고받으며 프레임을 절대 막지 않습니다
- **전송**: tar 가속 디렉터리 모드, 재개, 전송 후 검증, 루프/깊이 가드가 있는 명시적 스택 디렉터리 순회를 갖춘 대기열 워커
- **등록**: ECDsa P-256 오프라인 검증은 이 저장소에 포함되지 않은 클로즈드 소스 모듈에 있습니다(위 기능 노트 참조)
- **런타임**: Rust `x86_64-pc-windows-gnu`, 자체 완결 CRT 링크 — 임포트 테이블에는 Windows 시스템 DLL만 포함

## 기능 매트릭스(공개 표현)

C# 에디션이나 단순한 기대와 동작이 다른 부분에서는 이 표가 기준입니다:

| 기능 | 상태 | 비고 |
|---|---|---|
| 파일별 mtime 보존 | **지원** | 업로드는 원격 mtime을 설정하고(SFTP SETSTAT), 다운로드는 로컬 mtime을 복원하며, tar 전송은 mtime을 기본으로 실어 나릅니다. 전송 설정의 토글('전송 후 수정 시간 유지') |
| tar 전송에서의 mtime 보존 | 지원 | tar 아카이브는 mtime/권한을 기본으로 실어 나르며 양방향 모두 해당 |
| 전송 충돌 결정 | 항목별 | 덮어쓰기 대화상자는 파일별 체크리스트 — 체크하면 덮어쓰고, 해제하면 건너뛰며, 일괄 전체 선택 지원. 대상이 더 새 항목은 기본 해제. 취소하면 대기 중 전체 일괄을 버림 |
| 전송 후 검증 구조 | 양측 | 로컬 측은 항상 계산(M-11, SM3 포함). 서버 측은 exec 채널에 의존 — 어느 한쪽이라도 해시를 만들 수 없으면 해당 파일의 검증은 건너뜀 |
| SM3 | **로컬 지원** | GB/T 32905-2016의 번들 스트리밍 구현(`src/sm3.rs`, 새 의존성 없음, 표준 부속서 A의 테스트 벡터에 고정). 서버 측 SM3는 가능할 때 `openssl dgst -sm3`로 동작 |
| Windows 서버에서의 서버 측 해싱 | 미지원 | 비 POSIX 셸. 체크섬 메뉴 비활성화 |
| `.ppk` 개인 키 | 미지원 | russh는 OpenSSH/PEM 키만 읽음 |
| 손상된 hosts.json | 타임스탬프 백업 | 읽을 수 없는 아카이브는 그대로 `hosts.json.corrupt-{timestamp}.bak`로 복사되고, 호스트 패널의 빨간 알림이 데이터의 행방을 알려주며, 파싱 가능한 나머지는 여전히 불러옴 |

## 등록 / 서포터 배지

설정 → 등록(릴리스 빌드): 오프라인 검증 등록 코드, 금색 '서포터' 배지, 원격 공지. **등록은 절대 기능을 바꾸지 않습니다** — 배지는 순수한 명예입니다. 검증은 완전히 오프라인으로 실행됩니다(ECDsa P-256). 이 저장소에서 컴파일한 빌드에는 활성화 항목이 없습니다.

## 스폰서

iFreeSftp가 시간을 아껴 준다면, 소액 후원이 개발을 이어가게 합니다 — 앱 안의 금색 **서포터** 배지도 함께 제공됩니다:

- 국제: [Ko-fi Commissions](https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115) — 등록 코드를 바로 주문
- 중국 대륙: [爱发电 · 등록 코드 상품](https://afdian.com/item/3a69f926c4ac11f1878052540025c377) (WeChat / Alipay; 전체 내용은 로그인이 필요할 수 있음)

후원 후 Ko-fi Commissions 또는 爱发电에서 배지에 넣고 싶은 이름으로 요청을 열면, 작성자가 서명된 등록 코드를 보내 줍니다(설정 → 등록 참조).

## 라이선스

[GNU AGPL-3.0](LICENSE) — Copyright © 2026 [ifrees.top](https://ifrees.top)
