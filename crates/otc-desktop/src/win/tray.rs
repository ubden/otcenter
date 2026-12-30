//! A Windows notification while the window is minimised. Its icon stays beside the clock
//! until the window is opened again.

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Shell::{
                NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_WARNING, NIM_ADD, NIM_DELETE,
                NIM_MODIFY, NIN_BALLOONUSERCLICK, NOTIFYICONDATAW, Shell_NotifyIconW,
            },
            WindowsAndMessaging::{LoadIconW, WM_APP, WM_LBUTTONUP, WM_RBUTTONUP},
        },
    },
    core::PCWSTR,
};

pub const MESSAGE: u32 = WM_APP + 3;
/// Number of the icon in the resources.
pub const ICON: PCWSTR = PCWSTR(1 as _);

fn data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

fn put(text: &str, field: &mut [u16]) {
    // The last one stays zero.
    let room = field.len() - 1;
    for (to, from) in field[..room].iter_mut().zip(text.encode_utf16()) {
        *to = from;
    }
}

pub fn show(window: HWND, title: &str, text: &str) {
    let mut data = data(window);
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_INFO;
    data.uCallbackMessage = MESSAGE;
    data.dwInfoFlags = NIIF_WARNING;
    put(title, &mut data.szInfoTitle);
    put(text, &mut data.szInfo);
    put(&format!("OTCenter: {title}"), &mut data.szTip);
    // SAFETY: the icon is a resource of this program, and the data lives longer than the calls.
    unsafe {
        let own = GetModuleHandleW(None).unwrap_or_default();
        data.hIcon = LoadIconW(Some(own.into()), ICON).unwrap_or_default();
        if !Shell_NotifyIconW(NIM_MODIFY, &data).as_bool() {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
        }
    }
}

pub fn remove(window: HWND) {
    // SAFETY: the data lives longer than the call. Nothing happens without an icon.
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &data(window)) };
}

/// Whether somebody has clicked on the notification or on the icon.
pub fn is_click(l: LPARAM) -> bool {
    [NIN_BALLOONUSERCLICK, WM_LBUTTONUP, WM_RBUTTONUP].contains(&(l.0 as u32))
}
