use super::{Action, Mapping, Shortcut};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, LPARAM, LRESULT, WPARAM},
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

thread_local! {
    static SHORTCUTS: RefCell<[Shortcut; 3]> = RefCell::new(Default::default());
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
                key @ (VK_C | VK_V | VK_Z) => {
                    let index = match key {
                        VK_C => 0,
                        VK_V => 1,
                        _ => 2,
                    };
                    let pressed = |vk: u16| GetAsyncKeyState(vk as i32) < 0;
                    let alt = match (pressed(VK_LMENU), pressed(VK_RMENU)) {
                        (true, false) => Some(VK_LMENU),
                        (false, true) => Some(VK_RMENU),
                        _ => None,
                    };
                    let plain_alt = alt.is_some()
                        && ![VK_CONTROL, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(pressed);
                    let consume = SHORTCUTS.with(|s| {
                        s.borrow_mut()[index].consume(down, plain_alt)
                    });
                    if consume {
                        if down && plain_alt {
                            send_shortcut(alt.unwrap(), key);
                        }
                        return 1;
                    }
                }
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
    inject(&[input(key, true), input(key, false)]);
}

unsafe fn send_shortcut(alt: u16, key: u16) {
    // Overlap modifiers so releasing Alt does not activate the menu bar.
    inject(&[
        input(VK_LCONTROL, true),
        input(alt, false),
        input(key, true),
        input(key, false),
        input(alt, true),
        input(VK_LCONTROL, false),
    ]);
}

unsafe fn input(key: u16, down: bool) -> INPUT {
    let mut event: INPUT = zeroed();
    event.r#type = INPUT_KEYBOARD;
    event.Anonymous.ki.wVk = key;
    event.Anonymous.ki.dwFlags = if down { 0 } else { KEYEVENTF_KEYUP }
        | if key == VK_RMENU { KEYEVENTF_EXTENDEDKEY } else { 0 };
    event
}

unsafe fn inject(inputs: &[INPUT]) {
    SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
}
