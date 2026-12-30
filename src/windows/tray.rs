use super::*;
use crate::mapping::BINDINGS;
use std::cell::Cell;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HWND},
        System::Registry::*,
        UI::Shell::*,
    },
};

const CALLBACK: u32 = WM_APP + 1;
const KEY: *const u16 = w!("Software\\WinCapsMac");
const VALUE: *const u16 = w!("Disabled");
thread_local! {
    static DISABLED: Cell<u32> = const { Cell::new(0) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

pub fn disabled() -> u32 {
    DISABLED.get()
}

pub unsafe fn create() -> Option<HWND> {
    let mut mask = 0u32;
    let mut size = size_of::<u32>() as u32;
    match RegGetValueW(
        HKEY_CURRENT_USER,
        KEY,
        VALUE,
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut mask as *mut u32).cast(),
        &mut size,
    ) {
        ERROR_SUCCESS => DISABLED.set(mask),
        ERROR_FILE_NOT_FOUND => (),
        _ => return None,
    }
    TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
    let class = WNDCLASSW {
        lpfnWndProc: Some(window),
        hInstance: GetModuleHandleW(null_mut()),
        lpszClassName: w!("WinCapsMac"),
        ..zeroed()
    };
    if RegisterClassW(&class) == 0 {
        return None;
    }
    let hwnd = CreateWindowExW(
        0,
        class.lpszClassName,
        w!("CapsLikeMac"),
        WS_POPUP,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        class.hInstance,
        null_mut(),
    );
    if hwnd.is_null() {
        return None;
    }
    if !icon(hwnd, NIM_ADD) {
        DestroyWindow(hwnd);
        return None;
    }
    Some(hwnd)
}

unsafe fn icon(hwnd: HWND, operation: u32) -> bool {
    // 16px Caps Lock glyph, white on a black keycap.
    let glyph: [u16; 16] = [
        0, 0, 0x0180, 0x03c0, 0x07e0, 0x0ff0, 0x1ff8, 0x3ffc, 0x07e0, 0x07e0, 0x07e0, 0, 0x07e0,
        0x07e0, 0, 0,
    ];
    let bits = glyph.map(u16::to_be);
    let custom = if operation == NIM_ADD {
        CreateIcon(
            GetModuleHandleW(null_mut()),
            16,
            16,
            1,
            1,
            [0u8; 32].as_ptr(),
            bits.as_ptr().cast(),
        )
    } else {
        null_mut()
    };
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: if custom.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            custom
        },
        ..zeroed()
    };
    for (slot, unit) in data
        .szTip
        .iter_mut()
        .zip("CapsLikeMac · 왼쪽 Alt 단축키".encode_utf16())
    {
        *slot = unit;
    }
    let ok = Shell_NotifyIconW(operation, &data) != 0;
    if !custom.is_null() {
        DestroyIcon(custom);
    }
    ok
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        CALLBACK if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) => menu(hwnd),
        WM_CLOSE => PostQuitMessage(0),
        WM_DESTROY => {
            icon(hwnd, NIM_DELETE);
        }
        _ if msg != 0 && msg == TASKBAR_CREATED.get() => {
            icon(hwnd, NIM_ADD);
        }
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    0
}

unsafe fn menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    for (i, &(_, _, label)) in BINDINGS.iter().enumerate() {
        if matches!(i, 1 | 8 | 13 | 18) {
            AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
        }
        let flags = if disabled() & (1 << i) == 0 {
            MF_CHECKED
        } else {
            MF_UNCHECKED
        };
        let text: Vec<u16> = label.encode_utf16().chain([0]).collect();
        AppendMenuW(menu, flags, i + 1, text.as_ptr());
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
    AppendMenuW(menu, MF_STRING, 100, w!("종료"));
    let mut point = zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        hwnd,
        null_mut(),
    );
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
    if id == 100 {
        PostQuitMessage(0);
    } else if (1..=BINDINGS.len() as i32).contains(&id) {
        let mask = disabled() ^ (1 << (id - 1));
        if RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            VALUE,
            REG_DWORD,
            (&mask as *const u32).cast(),
            size_of::<u32>() as u32,
        ) == ERROR_SUCCESS
        {
            DISABLED.set(mask);
        } else {
            error("설정을 저장할 수 없어 변경하지 않았습니다.");
        }
    }
}
