# win-caps-mac

Windows 10/11 x64에서 창 없이 실행되는 Rust 키 매퍼입니다.
한국어 Microsoft IME를 선택한 상태에서 사용하세요.

작업 표시줄 알림 영역에서 ⇪ 아이콘을 왼쪽 또는 오른쪽 클릭해 각 항목을 켜고 끕니다.
처음에는 모두 켜져 있습니다. 변경한 설정은 즉시 적용되며 현재 사용자의
`HKCU\Software\WinCapsMac` 아래 `Disabled` 값에 저장됩니다.
꺼진 항목은 Windows에 그대로 전달됩니다.

| 입력 | 동작 |
| --- | --- |
| Caps Lock | 누르는 즉시 한/영 전환 (길게 눌러도 한 번) |
| Shift를 누른 채 Caps Lock | 대소문자 잠금 전환 |
| 왼쪽 Alt + C / V / Z | Ctrl + C / V / Z (복사, 붙여넣기, 실행 취소) |
| 왼쪽 Alt + A / X / S / F | Ctrl + A / X / S / F (전체 선택, 잘라내기, 저장, 찾기) |
| 왼쪽 Alt + W / T / N / R / O | Ctrl + W / T / N / R / O (탭 닫기, 새 탭, 새 창, 새로고침, 열기) |
| 왼쪽 Alt + Shift + T | Ctrl + Shift + T (닫은 탭 복구) |
| 왼쪽 Alt + ← / → | Home / End (줄 처음, 끝) |
| 왼쪽 Alt + Q | Alt + F4 (창 닫기) |
| 왼쪽 Alt + Shift + S | Win + Shift + S (영역 캡처) |
| 왼쪽 Alt + 상단 1~9 | Ctrl + 1~9 (탭 이동, 9는 마지막 탭) |

Caps Lock 한영 전환과 Shift 조합은 한 항목으로 묶여 있습니다.
Caps Lock을 먼저 누르면 즉시 한영이 전환되며 뒤늦게 Shift를 눌러도 대소문자가 바뀌지 않습니다.
단축키는 모든 앱에 적용됩니다. 브라우저 뒤로가기와 앞으로가기를 유지하려면 화살표 두 항목을 끄세요.
오른쪽 Alt와 숫자패드는 그대로 유지합니다. 같은 세션에서 중복 실행을 막습니다.
다른 프로그램이 합성한 입력은 그대로 통과시킵니다.
관리자 권한으로 실행 중인 앱에서는 입력 전송이 제한될 수 있습니다.

## Mac에서 빌드

Homebrew로 rustup과 mingw-w64를 설치한 뒤 프로젝트 폴더에서 실행합니다.

```sh
./build.sh
```

스크립트가 Rust stable과 Windows GNU 타깃을 설치하고 Mac에서 매핑 테스트를 실행한 뒤
dist 폴더에 EXE와 시작프로그램 스크립트를 모읍니다.
첫 빌드에서 생성되는 Cargo.lock은 Git에 함께 커밋하세요.

GitHub에 push하면 Actions의 Windows 작업이 Windows 기본 MSVC 도구로 테스트하고 빌드합니다.
성공한 작업의 Artifacts에서 win-caps-mac-x64를 다운로드하고 압축을 풀면 됩니다.

## Windows에서 사용

1. dist 안의 세 파일을 계속 사용할 폴더에 둡니다. EXE만 실행하면 이번에만 실행됩니다.
2. 로그인할 때마다 실행하려면 startup-enable.cmd를 더블클릭합니다. 현재 사용자 레지스트리
   HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run의 WinCapsMac 값에 경로를 저장하고 즉시 실행합니다.
   파일을 옮겼다면 새 위치에서 다시 등록하세요.
3. 자동 실행을 해제하려면 startup-disable.cmd를 실행합니다. 실행 중인 프로그램은 트레이 메뉴에서 `종료`를 선택하세요.

이전 버전에서 업데이트할 때는 작업 관리자에서 기존 프로세스를 종료한 뒤 같은 위치의 EXE를 교체하세요.

## Windows 동작 확인

- 메모장에서 Caps Lock을 누른 채 바로 글자를 입력하고, 키를 뗄 때 다시 전환되지 않는지 확인합니다.
- Shift를 먼저 누른 상태에서 Caps Lock을 눌러 대소문자 잠금만 바뀌는지 확인합니다.
- Alt + ←만 끄고 종료 후 다시 실행합니다. 브라우저에서 뒤로가기가 복원되고 Alt + →는 계속 End로 동작하는지 확인합니다.
- Alt + S를 꺼도 Alt + Shift + S로 영역 캡처가 열리는지 확인합니다.
