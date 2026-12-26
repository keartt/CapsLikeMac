use super::{Action, Mapping};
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
        CloseHandle(mutex);
    }
}

unsafe fn error(message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain([0]).collect();
    MessageBoxW(null_mut(), text.as_ptr(), windows_sys::core::w!("Win Caps Mac"), MB_ICONERROR);
}

unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = &*(l as *const KBDLLHOOKSTRUCT);
        if event.flags & LLKHF_INJECTED == 0 {
            let down = event.flags & LLKHF_UP == 0;
            match event.vkCode as u16 {
                VK_CAPITAL => {
                    let shift = GetAsyncKeyState(VK_SHIFT as i32) < 0;
                    send(STATE.with(|s| s.borrow_mut().caps(down, shift)));
                    return 1;
                }
                VK_LSHIFT | VK_RSHIFT | VK_SHIFT if down => {
                    send(STATE.with(|s| s.borrow_mut().shift_down()));
                }
                _ => {}
            }
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}

unsafe fn send(action: Option<Action>) {
    let key = match action {
        Some(Action::Hangul) => VK_HANGUL,
        Some(Action::Caps) => VK_CAPITAL,
        None => return,
    };
    let mut press: INPUT = zeroed();
    press.r#type = INPUT_KEYBOARD;
    press.Anonymous.ki.wVk = key;
    let mut release = press;
    release.Anonymous.ki.dwFlags = KEYEVENTF_KEYUP;
    let inputs = [press, release];
    SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32);
}
