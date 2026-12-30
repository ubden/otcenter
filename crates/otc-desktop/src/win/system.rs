//! What has to be asked of Windows.

use std::{
    env,
    ffi::{OsStr, OsString},
    fs, io,
    os::windows::ffi::OsStringExt,
    path::PathBuf,
};

use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_CANCELLED, ERROR_SERVICE_ALREADY_RUNNING, HWND, LPARAM, RECT,
        },
        Globalization::{GetUserDefaultLocaleName, GetUserPreferredUILanguages, MUI_LANGUAGE_NAME},
        Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO},
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
            Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
            SystemInformation::GetSystemDirectoryW,
            Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
        },
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            Shell::{
                SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
                ShellExecuteW,
            },
            WindowsAndMessaging::{
                MB_SETFOREGROUND, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE, MONITORINFOF_PRIMARY,
                MessageBoxW, SW_HIDE, SW_SHOWNORMAL,
            },
        },
    },
    core::{BOOL, HSTRING, PWSTR, w},
};

use crate::{
    place::{Area, Screen},
    words::{Lang, Refusal},
};

/// Turkish when Windows speaks it or the region is Turkey: many servers in Turkey have an
/// English Windows.
pub fn language() -> Lang {
    let mut names = [0; 512];
    let mut length = names.len() as u32;
    let mut count = 0;
    // SAFETY: the length belongs to the buffer.
    let known = unsafe {
        let names = PWSTR(names.as_mut_ptr());
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, Some(names), &mut length)
    };
    // The first one is the language that is shown.
    let shown = String::from_utf16_lossy(&names);
    let mut region = [0; 85];
    // SAFETY: the buffer has the largest length of a name.
    unsafe { GetUserDefaultLocaleName(&mut region) };
    let region = String::from_utf16_lossy(&region);
    let turkish = |name: &str| name.to_ascii_lowercase().starts_with("tr");
    match (known.is_ok() && turkish(&shown)) || turkish(&region) {
        true => Lang::Tr,
        false => Lang::En,
    }
}

pub fn is_dark() -> bool {
    let mut light = 1_u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: the value and its size live longer than the call.
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&mut size),
        )
    };
    found.is_ok() && light == 0
}

/// Folder of this person for the browser data, the place of the window and the words of the
/// server. Never the program folder, and not carried to other computers.
pub fn home() -> io::Result<PathBuf> {
    let local = env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    let home = PathBuf::from(local).join("OTCenter");
    fs::create_dir_all(&home)?;
    Ok(home)
}

pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn each(at: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let (mut dpi, mut same) = (96, 96);
        // SAFETY: Windows calls this during `EnumDisplayMonitors` below, with the list from there.
        unsafe {
            let list = &mut *(list.0 as *mut Vec<Screen>);
            let _ = GetDpiForMonitor(at, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
            if GetMonitorInfoW(at, &mut info).as_bool() {
                list.push(Screen {
                    whole: area(info.rcMonitor),
                    free: area(info.rcWork),
                    dpi,
                    primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
                });
            }
        }
        true.into()
    }
    let mut list: Vec<Screen> = Vec::new();
    // SAFETY: the list lives until the call returns.
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut list as isize)) };
    list
}

pub fn area(r: RECT) -> Area {
    Area {
        x: r.left,
        y: r.top,
        width: r.right - r.left,
        height: r.bottom - r.top,
    }
}

pub fn rect(a: Area) -> RECT {
    RECT {
        left: a.x,
        top: a.y,
        right: a.x + a.width,
        bottom: a.y + a.height,
    }
}

/// The caller has checked that this is an address of the web or for mail, see `rules::way`.
pub fn open_in_browser(address: &str) {
    // SAFETY: the strings live longer than the call.
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(address),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
}

pub fn ask(window: Option<HWND>, text: &str, look: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text = HSTRING::from(text);
    // SAFETY: the strings live longer than the call.
    unsafe { MessageBoxW(window, &text, w!("OTCenter"), look | MB_SETFOREGROUND) }
}

/// The program of Windows that starts services, with the rights a person gives it. Nothing
/// of OTCenter gets these rights. The folder is not taken from the environment: whoever starts
/// this program could name another one there.
fn starter() -> (PathBuf, String) {
    let mut folder = [0; 260];
    // SAFETY: the buffer is ours. The length is too large only if the folder does not fit.
    let length = unsafe { GetSystemDirectoryW(Some(&mut folder)) } as usize;
    let folder = OsString::from_wide(folder.get(..length).unwrap_or_default());
    let program = PathBuf::from(folder).join("sc.exe");
    (program, format!("start {}", otc_service::SERVER))
}

/// Shows the question of Windows, and waits for the answer.
pub fn start_service(window: Option<HWND>) -> Result<(), Refusal> {
    let (program, arguments) = starter();
    let failed = |e: windows::core::Error| match e.code() == ERROR_CANCELLED.to_hresult() {
        true => Refusal::Declined,
        false => Refusal::Failed(e.code().0 as u32 & 0xFFFF),
    };
    let program = HSTRING::from(program.as_os_str());
    let arguments = HSTRING::from(OsStr::new(&arguments));
    let mut run = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        hwnd: window.unwrap_or_default(),
        lpVerb: w!("runas"),
        lpFile: windows::core::PCWSTR(program.as_ptr()),
        lpParameters: windows::core::PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: the strings live longer than the call, and the handle is closed once.
    let code = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        ShellExecuteExW(&mut run).map_err(failed)?;
        let mut code = 0;
        WaitForSingleObject(run.hProcess, INFINITE);
        let known = GetExitCodeProcess(run.hProcess, &mut code);
        let _ = CloseHandle(run.hProcess);
        known.map_err(failed)?;
        code
    };
    match code == 0 || code == ERROR_SERVICE_ALREADY_RUNNING.0 {
        true => Ok(()),
        false => Err(Refusal::Failed(code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_program_of_windows_gets_more_rights() {
        let (program, arguments) = starter();
        assert!(program.is_absolute() && program.exists());
        let name = program.to_string_lossy().to_lowercase();
        assert!(name.ends_with(r"\system32\sc.exe"), "{name}");
        assert_eq!(arguments, "start OTCenter");
    }

    #[test]
    fn the_environment_does_not_name_that_program() {
        let dir = tempfile::tempdir().unwrap();
        let status = std::process::Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "win::system::tests::only_a_program_of_windows_gets_more_rights",
            ])
            .env("SystemRoot", dir.path())
            .env("windir", dir.path())
            .stdout(std::process::Stdio::null())
            .status();
        assert!(status.unwrap().success());
    }
}
