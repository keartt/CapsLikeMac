use super::mapping::{Action, Mapping};
mod tray;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, LPARAM, LRESULT, WPARAM},
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

thread_local! {
    static STATE: RefCell<Mapping> = RefCell::new(Mapping::default());
}

pub fn run() {
    unsafe {
        let name: Vec<u16> = "Local\\WinCapsMac.1\0".encode_utf16().collect();
        let mutex = CreateMutexW(null_mut(), 0, name.as_ptr());
        if mutex.is_null() {
            error("Cannot create instance lock.");
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            return;
        }
        let Some(hwnd) = tray::create() else {
            error("트레이 아이콘이나 설정을 불러올 수 없습니다.");
            CloseHandle(mutex);
            return;
        };
        let hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard),
            GetModuleHandleW(null_mut()),
            0,
        );
        if hook.is_null() {
            error("Cannot install keyboard hook.");
        } else {
            let mut msg = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                DispatchMessageW(&msg);
            }
            UnhookWindowsHookEx(hook);
        }
        DestroyWindow(hwnd);
        CloseHandle(mutex);
    }
}

unsafe fn error(message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain([0]).collect();
    MessageBoxW(
        null_mut(),
        text.as_ptr(),
        windows_sys::core::w!("Win Caps Mac"),
        MB_ICONERROR,
    );
}

unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = &*(l as *const KBDLLHOOKSTRUCT);
        if event.flags & LLKHF_INJECTED == 0 {
            let down = event.flags & LLKHF_UP == 0;
            let action = STATE.with(|s| {
                s.borrow_mut()
                    .handle(event.vkCode as u16, down, tray::disabled(), |vk| {
                        GetAsyncKeyState(vk as i32) < 0
                    })
            });
            match action {
                Action::Pass => return CallNextHookEx(null_mut(), code, w, l),
                Action::Consume => {}
                Action::Tap(key @ (VK_HOME | VK_END)) => {
                    // Mask both Alt transitions without sending Ctrl+Home/End.
                    inject(&[
                        input(VK_LCONTROL, true),
                        input(VK_LMENU, false),
                        input(VK_LCONTROL, false),
                        input(key, true),
                        input(key, false),
                        input(VK_LCONTROL, true),
                        input(VK_LMENU, true),
                        input(VK_LCONTROL, false),
                    ]);
                }
                Action::Tap(key) | Action::Chord(VK_LMENU, key) => {
                    inject(&[input(key, true), input(key, false)])
                }
                Action::Chord(modifier, key) => {
                    // Physical Shift stays held for tab restore and snipping.
                    inject(&[
                        input(modifier, true),
                        input(VK_LMENU, false),
                        input(key, true),
                        input(key, false),
                        input(VK_LMENU, true),
                        input(modifier, false),
                    ]);
                }
            }
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}

unsafe fn input(key: u16, down: bool) -> INPUT {
    let mut event: INPUT = zeroed();
    event.r#type = INPUT_KEYBOARD;
    event.Anonymous.ki.wVk = key;
    event.Anonymous.ki.dwFlags = if down { 0 } else { KEYEVENTF_KEYUP }
        | if matches!(key, VK_HOME | VK_END | VK_LWIN) {
            KEYEVENTF_EXTENDEDKEY
        } else {
            0
        };
    event
}

unsafe fn inject(inputs: &[INPUT]) {
    SendInput(
        inputs.len() as u32,
        inputs.as_ptr(),
        size_of::<INPUT>() as i32,
    );
}
