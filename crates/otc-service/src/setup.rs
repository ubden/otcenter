//! Whether an installation or a removal is open (installer/otcenter.iss).

use std::{
    io,
    os::windows::io::{FromRawHandle, OwnedHandle},
};

use windows_sys::{
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
    },
    core::{PCWSTR, w},
};

const SETUP: PCWSTR = w!("Global\\OTCenterSetup");

pub fn is_setup_open() -> bool {
    is_there(SETUP)
}

fn is_there(mutex: PCWSTR) -> bool {
    // SAFETY: the name ends with a zero, and the handle is new and belongs to nobody else.
    unsafe {
        let handle = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, mutex);
        if handle.is_null() {
            // One of somebody else may not be opened, but it is there.
            return io::Error::last_os_error().raw_os_error() != Some(ERROR_FILE_NOT_FOUND as i32);
        }
        drop(OwnedHandle::from_raw_handle(handle));
    }
    true
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Threading::CreateMutexW;

    use super::*;

    #[test]
    fn a_setup_that_is_open_is_seen() {
        let name = w!("Local\\OTCenterSetupTest");
        assert!(!is_there(name));
        // SAFETY: the name ends with a zero, and the handle is closed at the end.
        let _setup =
            unsafe { OwnedHandle::from_raw_handle(CreateMutexW(std::ptr::null(), 0, name)) };
        assert!(is_there(name));
    }
}
