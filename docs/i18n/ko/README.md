<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/ko-dark.svg">
  <img src="../../images/readme/ko-light.svg" width="100%" alt="TabSpace — Windows 앱을 탭으로 한곳에">
</picture></p>

<p align="center"><strong>서로 다른 앱을 하나의 탭 표시줄에 모으고, 화면을 나눠 보거나 창을 한꺼번에 옮기세요.</strong><br>
무료 오픈 소스 · Windows 11 x64 · 관리자 권한이나 계정이 필요 없으며 원격 분석 데이터를 수집하지 않습니다.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/ko-exe.svg" alt="설치 파일 다운로드 (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/ko-zip.svg" alt="포터블 버전 다운로드 (.zip)"></a>
</p>

<p align="center"><strong>알파 버전 · 디지털 서명이 없는 파일</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">릴리스 노트 (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#시스템-요구-사항"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Rust로 작성"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
TabSpace가 마음에 드시나요? GitHub에서 별표를 눌러 개발을 응원해 주세요.</p>

---

<p align="center"><a href="#주요-기능">주요 기능</a> · <a href="#다운로드">다운로드</a> · <a href="QUICKSTART.md">빠른 시작</a> · <a href="USER_GUIDE.md">사용자 가이드</a> · <a href="KNOWN-ISSUES.md">알려진 문제</a> · <a href="#안내서-모음">안내서 모음</a></p>

<details>
<summary>🌐 21개 언어 중 선택</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · 한국어 · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="전체 데모 보기 — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>전체 데모 보기</strong></a> · <em>소리가 있는 소개 애니메이션입니다.</em></p>

창은 열 개나 열려 있는데 정작 필요한 창은 늘 뒤에 숨어 있나요? TabSpace로 **서로 다른 앱의 창도** 하나의 탭 표시줄에 모을 수 있습니다. 편집기와 터미널, 참고 문서를 함께 옮기고 크기를 조절하거나 다른 공간으로 보낼 수 있습니다. 창 이름으로 검색하거나 한 화면에서 전체를 둘러보세요.

- **창은 원래 앱에서 그대로 실행됩니다.** TabSpace는 창에 코드를 삽입하거나 다른 프로그램에 창을 편입하지 않으며 관리자 권한으로 실행되지 않습니다. TabSpace를 종료하면 창은 제자리로 돌아옵니다.
- **가볍습니다.** Rust로 작성된 2MB짜리 프로그램으로, 그룹 하나를 사용할 때 전용 메모리를 약 7MB 사용합니다. 대기 상태에서는 측정할 만한 작업이 없습니다. [측정 결과](#메모리-사용량과-반응-속도)
- **내 컴퓨터 안에서만 작동합니다.** 관리자 권한이나 계정이 필요 없고 네트워크 코드나 원격 분석 기능도 없습니다. 휴대용 버전은 설치할 필요도 없습니다.

> **알파 버전입니다.** 컴퓨터 한 대에서만 테스트했습니다. 먼저 종료 방법을 기억하세요. **`Ctrl+Alt+Shift+Q`**를 누르면 모든 창이 복원되고 TabSpace가 종료됩니다. [알려진 문제](KNOWN-ISSUES.md)도 읽어 보세요.

## 다운로드

Windows 11 64비트가 필요합니다. 관리자 권한이나 추가 구성 요소는 필요 없습니다.

[릴리스 페이지](https://github.com/V1rg1lee/TabSpace/releases)에서 다음 두 파일 중 하나를 받으세요. 둘 다 같은 프로그램이 들어 있습니다.

- **설치 프로그램** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe`는 현재 사용자 계정에만 설치합니다. 바로 가기와 옵션을 선택할 수 있고 업데이트할 때 설정이 유지되며 깔끔하게 제거할 수 있습니다.
- **휴대용 버전** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`의 압축을 개인 폴더에 풀고 `tabspace.exe`를 실행하세요.

아직 두 파일 모두 디지털 서명이 없어 Windows에서 알 수 없는 게시자라는 경고가 표시될 수 있습니다. [빠른 시작](QUICKSTART.md)에서 파일 확인을 비롯한 각 단계를 안내합니다. [버전 선택, 업데이트 및 제거](INSTALL.md)

**소스에서 빌드하기.** Git, Rust 1.88 이상, Visual Studio의 C++ 도구를 준비한 뒤 다음을 실행하세요.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

시계 옆에 아이콘이 나타납니다.

## 주요 기능

### 여러 앱의 창을 탭으로 묶기

`Ctrl+Alt+G`를 누르면 여러 창을 하나의 탭 표시줄에 모을 수 있습니다. 창을 표시줄에 놓으면 추가되고 탭을 밖으로 끌면 분리됩니다. 탭을 고정하거나 이름과 색을 지정하고 정렬할 수 있습니다. 탭 위에 포인터를 두면 미리 보기가 나타납니다. 여러 탭을 선택해 함께 옮길 수도 있습니다. 관리자 권한으로 실행 중인 앱은 제외됩니다. [탭](../../TABS.md)

![편집기와 기록 창이 있는 그룹의 탭 표시줄에 터미널을 놓는 모습. 들어갈 위치가 카드에 표시됩니다.](../../images/real-tabs.png)

### 분할 보기

한 그룹의 탭 두 개에서 여덟 개를 나란히, 위아래로 또는 창 영역 안의 창 영역으로 동시에 표시합니다. 구분선을 끌어 크기를 조절해도 그룹 전체를 함께 옮길 수 있습니다. [분할 보기](../../LAYOUTS.md)

![같은 탭 표시줄 아래에 나란히 열린 편집기와 터미널](../../images/real-split.png)

### Mission Control

`Ctrl+Alt+M`을 누르면 모든 공간, 그룹, 창을 실시간 미리 보기로 한 화면에 표시합니다. 글자를 입력해 검색하거나 그룹을 다른 공간으로 끌어 보세요. [사용 방법](USER_GUIDE.md#mission-control)

| 한 화면에 모두 보기 | 다른 공간으로 이동 |
|---|---|
| ![위에 공간이 있고 아래에 그룹과 창이 있는 Mission Control](../../images/real-mission.png) | ![창을 다른 공간으로 옮길 때 목적지를 알려 주는 카드](../../images/real-mission-drag.png) |

### 모니터마다 별도의 공간 사용

Windows에서 데스크톱을 바꾸면 모든 모니터가 함께 전환됩니다. 이 옵션을 켜면 **한 모니터에서만 공간을 바꾸고 다른 모니터는 그대로 둘 수 있습니다.** 아직 실험적 기능이며 기본적으로 꺼져 있습니다. [사용법과 제한 사항](../../SCREEN-SPACES.md)

![두 모니터 중 주 모니터만 ‘Research’ 공간으로 바뀌고 다른 모니터는 그대로인 모습](../../images/real-screens.png)

|  | Windows 데스크톱 | 모니터별 공간 |
|---|---|---|
| 만드는 프로그램 | Windows에서 만들며 TabSpace로 그룹을 옮길 수 있음 | TabSpace에서 Windows 데스크톱과 별도로 만듦 |
| 전환 범위 | 모든 모니터가 함께 전환됨 | 모니터 하나씩 전환하거나 연동하여 함께 전환 |
| 이동 방법 | 네 손가락 제스처, `Win+Ctrl+arrows`, 작업 보기 | Mission Control, 명령 팔레트, 직접 지정한 바로 가기 키 또는 제스처 |
| 작업 표시줄과 Windows의 Alt+Tab | 현재 데스크톱의 창만 표시 | 모든 창을 표시하며 창을 선택하면 해당 공간으로 이동 |

### 작업 프로필

프로젝트의 그룹과 위치, 레이아웃에 이름을 붙여 저장했다가 나중에 복원하세요. TabSpace가 이동할 항목을 먼저 보여 줍니다. 실행 중이 아닌 앱은 요청할 때만 시작하고 창을 닫지 않으며 복원을 실행 취소할 수도 있습니다. [작업 프로필](../../WORKSPACES.md)

![창을 옮기기 전에 복원 결과를 미리 보여 주는 화면](../../images/real-workspace.png)

### 키보드로 모든 기능 사용하기

`Ctrl+Alt+P`로 명령, 탭, 그룹, 공간 및 작업 프로필을 이름으로 검색하세요. `Ctrl+Alt+S`로 그룹과 창을 전환합니다. 모든 바로 가기 키를 바꿀 수 있고 스크립트에서는 [명령줄](../../CLI.md)을 사용할 수 있습니다. [명령](../../COMMANDS.md)

| 명령 팔레트 | 바로 가기 키 |
|---|---|
| ![저장한 작업 프로필을 이름으로 찾은 명령 팔레트](../../images/real-palette.png) | ![모든 바로 가기 키를 변경할 수 있는 설정 화면](../../images/shortcuts-light.png) |

### 필요할 때 켜는 기능

다음 기능은 처음에는 꺼져 있습니다. 각각 이전 상태로 되돌리는 단추가 있습니다.

- **`Alt+Tab`으로 그룹 전환** 및 **작업 표시줄에 그룹당 단추 하나 표시**. [안내](../../INTEGRATION.md)
- **핫 코너, 화면 가장자리 및 마우스 제스처**. [입력 설정](../../INPUTS.md), [터치패드](../../GESTURES.md)
- 새 창에 적용하는 **규칙**. 예를 들어 터미널을 *Development* 그룹에 추가할 수 있습니다. [규칙](../../WORKSPACES.md)
- 가상 머신에서도 사용할 수 있도록 설계된 **전체 화면 전용 공간**. 시뮬레이션만 했으며 **실제 가상 머신에서는 테스트하지 않았습니다.** [자세히 보기](../../VIRTUAL-MACHINES.md)

## 네 가지 기본 개념

|  |  |
|---|---|
| **탭** | 탭 표시줄에 표시되는 창 하나 |
| **그룹** | 탭 표시줄을 공유하며 함께 이동하는 여러 창 |
| **공간** | 그룹과 창이 있는 곳. Windows 데스크톱이나 [모니터별 공간](../../SCREEN-SPACES.md)이 해당됩니다. |
| **작업 프로필** | 나중에 복원할 수 있도록 현재 구성에 이름을 붙여 저장한 파일 |

## 문제가 생기면

TabSpace는 탭 하나를 표시할 때 그룹의 다른 창을 **화면 경계 바로 바깥**으로 옮깁니다. 창을 닫거나 최소화하거나 숨기지 않습니다. 다음과 같이 창을 다시 불러올 수 있습니다.

|  |  |
|---|---|
| TabSpace를 종료하거나 `Ctrl+Alt+Shift+Q`를 누른 경우 | 모든 창이 돌아옵니다. |
| TabSpace가 비정상적으로 종료된 경우 | 별도의 보호 프로세스가 몇 초 안에 창을 복원합니다. |
| 두 프로세스가 동시에 중지된 경우 | `restore-windows.cmd`를 두 번 클릭하거나 TabSpace를 다시 시작할 **때까지** 창이 보이지 않을 수 있습니다. |

컴퓨터 한 대에서 테스트용 창으로 확인한 결과입니다. 그 이상은 보장할 수 없으므로 평소처럼 작업 내용을 저장하세요. [단계별 복구 방법](RECOVERY.md)

## 메모리 사용량과 반응 속도

2026년 12월 28일에 컴퓨터 한 대에서 창 세 개를 한 그룹으로 묶어 두 프로그램을 번갈아 두 번씩 실행했습니다.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| 전용 메모리 | 6.7 / 6.8 MB | 39.1 / 39.4 MB |
| 탭 클릭 후 창이 활성화될 때까지 걸린 시간의 중앙값 | 9.5 / 9.0 ms | 25.7 / 26.0 ms |
| 탭 클릭 후 화면에 반영될 때까지 걸린 시간의 중앙값 | 45.7 / 45.7 ms | 177 / 175 ms |
| 분할 보기에서 창 영역의 제목 표시줄을 끌 때 영역 간 거리의 95백분위수 | 22 / 22 px | **14 / 14 px** |

이 수치는 이전 버전에서 측정했습니다. 0.6.1-alpha.5는 다른 모니터에서 [바로 이전 버전과만 비교했으며](../../BENCHMARKS.md#security-and-performance-work-061-alpha5) 메모리 사용량은 6.9MB, 화면에 반영되기까지 걸린 시간은 62.1ms였습니다. [WindowTabs](https://github.com/leafOfTree/WindowTabs)에는 TabSpace에 없는 기능이 있고 메모리 사용량에 .NET 런타임도 포함됩니다. 컴퓨터에 따라 결과가 달라집니다. [측정 방법과 전체 결과](../../BENCHMARKS.md)

## 안내서 모음

| 사용법 |  |
|---|---|
| 시작하기 | [빠른 시작](QUICKSTART.md) · [설치, 업데이트 및 제거](INSTALL.md) · [사용자 가이드](USER_GUIDE.md) · [복구](RECOVERY.md) · [알려진 문제](KNOWN-ISSUES.md) |
| 창 정리 | [탭](../../TABS.md) · [분할 보기](../../LAYOUTS.md) · [작업 프로필 및 규칙](../../WORKSPACES.md) · [모니터별 공간](../../SCREEN-SPACES.md) · [가상 머신](../../VIRTUAL-MACHINES.md) |
| 조작 | [명령](../../COMMANDS.md) · [바로 가기 키, 핫 코너 및 가장자리](../../INPUTS.md) · [터치패드](../../GESTURES.md) · [창 전환기, Alt+Tab 및 작업 표시줄](../../INTEGRATION.md) · [명령줄](../../CLI.md) |

| 프로젝트 정보 |  |
|---|---|
| 현재 상태 | [현황](../../STATUS.md) · [호환성](../../COMPATIBILITY.md) · [측정 결과](../../BENCHMARKS.md) · [알파 버전 준비 상태](../../READINESS.md) |
| 내부 구조 | [아키텍처](../../../ARCHITECTURE.md) · [작업 프로필 형식](../../PROFILES.md) |
| 향후 계획 및 이력 | [로드맵](../../../ROADMAP.md) · [변경 기록](../../../CHANGELOG.md) |

## 참여하기

[GitHub에서 별표를 누르면 더 많은 사람이 TabSpace를 발견하는 데 도움이 됩니다.](https://github.com/V1rg1lee/TabSpace)

[문제 신고 또는 아이디어 제안](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [기여, 빌드 및 테스트](../../../CONTRIBUTING.md) · [보안 문제 신고](../../../SECURITY.md)

**번역에 참여하세요.** 기준 인터페이스는 영어입니다. 언어마다 텍스트 파일 하나만 추가하면 되고 따로 컴파일할 필요가 없습니다. [번역 방법](../../../TRANSLATING.md)

## 라이선스

[MIT](../../../LICENSE) 라이선스에 따라 저작권 표시를 유지하면 자유롭게 사용, 수정 및 배포할 수 있습니다. 별도의 보증은 없습니다. 실행 파일에 포함된 타사 구성 요소는 [고지 사항](../../../THIRD-PARTY-NOTICES.txt)을 참조하세요.
