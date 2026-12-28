# win-caps-mac

Windows 10/11 x64에서 창 없이 실행되는 Rust 키 매퍼입니다.
한국어 Microsoft IME를 선택한 상태에서 사용하세요.

| 입력 | 동작 |
| --- | --- |
| Alt + C | Ctrl + C (복사) |
| Alt + V | Ctrl + V (붙여넣기) |
| Alt + Z | Ctrl + Z (실행 취소) |
| Caps Lock 단독 | 키를 뗄 때 한/영 키(VK_HANGUL) 입력 |
| Shift + Caps Lock 또는 Caps Lock + Shift | 두 키가 겹치는 순간 Caps Lock 한 번 토글 |

다른 보조 키 없이 왼쪽 또는 오른쪽 Alt를 누르면 기존 앱의 Alt+C/V/Z 단축키를 대체합니다.
왼쪽과 오른쪽 Shift 모두 지원합니다. 같은 세션에서 중복 실행을 막습니다.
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
3. 자동 실행을 해제하려면 startup-disable.cmd를 실행합니다. 실행 중인 프로그램은 작업 관리자에서
   win-caps-mac.exe를 선택해 작업 끝내기로 종료합니다.

메모장에서 Caps Lock을 길게 눌렀다가 떼고 한/영 표시가 한 번 바뀌는지 확인하세요.
영문 모드에서 Shift와 Caps Lock을 두 순서로 각각 누르고 모두 뗀 뒤, 영문 대소문자만 바뀌는지 확인하세요.
