//! Why a copy did not work, in the codes that the interface translates.

use std::{fmt, io};

use axum::http::StatusCode;
use otc_store::StoreError;

use crate::ApiError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub code: &'static str,
    /// Technical, in English.
    pub text: String,
}

pub const UNREACHABLE: &str = "copy_unreachable";
pub const LOGIN: &str = "copy_login";
pub const OTHER_LOGIN: &str = "copy_other_login";
pub const NO_FOLDER: &str = "copy_no_folder";
/// The target lies in the folder of the originals, or the other way round.
pub const INSIDE: &str = "copy_inside";
pub const DENIED: &str = "copy_denied";
pub const FULL: &str = "copy_full";
pub const LOCKED: &str = "copy_locked";
pub const WRONG_CONTENT: &str = "copy_wrong_content";
pub const DISK: &str = "copy_disk";
pub const STOPPED: &str = "copy_stopped";
/// Something here and not at the target.
pub const HERE: &str = "copy_here";
pub const SOURCE_MISSING: &str = "copy_source_missing";
pub const SOURCE_DAMAGED: &str = "copy_source_damaged";
/// The file may be sound, but it cannot be read now.
pub const SOURCE_HELD: &str = "copy_source_held";
/// This installation was restored somewhere else, and that one writes there now.
pub const OTHER_WRITER: &str = "copy_other_writer";
/// Without the recovery file nobody can come back from the copy.
pub const NO_KEY: &str = "copy_no_key";

impl Trouble {
    pub fn new(code: &'static str, text: impl fmt::Display) -> Self {
        Self {
            code,
            text: text.to_string(),
        }
    }

    pub fn stopped() -> Self {
        Self::new(STOPPED, "")
    }

    pub fn here(e: impl fmt::Display) -> Self {
        Self::new(HERE, e)
    }

    /// The file itself is at fault, so that the others can still be copied.
    pub fn is_about_source(&self) -> bool {
        matches!(self.code, SOURCE_MISSING | SOURCE_DAMAGED)
    }

    /// It may be about this one file only, so that the others are still worth a try.
    pub fn is_about_one_file(&self) -> bool {
        matches!(self.code, DENIED | LOCKED | DISK | HERE)
    }

    /// What went wrong when reading a file of this computer.
    pub fn source(path: &std::path::Path, e: &io::Error) -> Self {
        let text = format!("{}: {e}", path.display());
        match (e.kind(), e.raw_os_error()) {
            (io::ErrorKind::NotFound, _) => Self::new(SOURCE_MISSING, text),
            // Another program holds it, or this one may not read it: no reason to replace it.
            (io::ErrorKind::PermissionDenied, _) => Self::new(SOURCE_HELD, text),
            (_, Some(32 | 33)) if cfg!(windows) => Self::new(SOURCE_HELD, text),
            _ => Self::new(SOURCE_DAMAGED, text),
        }
    }
}

/// An error at the target.
impl From<io::Error> for Trouble {
    fn from(e: io::Error) -> Self {
        use io::ErrorKind as K;
        // EIO on Linux and on a Mac: the disk cannot read or write this place.
        if cfg!(unix) && e.raw_os_error() == Some(5) {
            return Self::new(DISK, e);
        }
        let code = match e.raw_os_error().filter(|_| cfg!(windows)) {
            Some(86 | 1326 | 1327 | 1328 | 1330 | 1331 | 1385 | 1907 | 1909 | 2202) => LOGIN,
            Some(super::share::OTHER_LOGIN) => OTHER_LOGIN,
            Some(5 | 19 | 65) => DENIED,
            Some(39 | 112 | 1295) => FULL,
            Some(32 | 33) => LOCKED,
            Some(23 | 27 | 483 | 1117 | 1392 | 1393) => DISK,
            // The path, the disk or the way to the other computer is gone.
            Some(
                2 | 3 | 15 | 21 | 51 | 53 | 54 | 55 | 58 | 59 | 64 | 67 | 121 | 433 | 1167 | 1203
                | 1222 | 1231 | 1232 | 1236 | 1256,
            ) => UNREACHABLE,
            _ => match e.kind() {
                K::PermissionDenied | K::ReadOnlyFilesystem => DENIED,
                K::StorageFull | K::QuotaExceeded | K::FileTooLarge => FULL,
                K::ResourceBusy => LOCKED,
                K::InvalidData => DISK,
                _ => UNREACHABLE,
            },
        };
        Self::new(code, e)
    }
}

/// An error of the own database or the own files.
impl From<StoreError> for Trouble {
    fn from(e: StoreError) -> Self {
        Self::here(e)
    }
}

impl From<Trouble> for ApiError {
    fn from(t: Trouble) -> Self {
        Self::new(StatusCode::CONFLICT, t.code, t.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_of_the_system_get_a_code() {
        let code = |e: io::Error| Trouble::from(e).code;
        assert_eq!(code(io::ErrorKind::StorageFull.into()), FULL);
        assert_eq!(code(io::ErrorKind::PermissionDenied.into()), DENIED);
        assert_eq!(code(io::ErrorKind::NotFound.into()), UNREACHABLE);
        #[cfg(unix)]
        assert_eq!(code(io::Error::from_raw_os_error(5)), DISK);
        #[cfg(windows)]
        for (number, expected) in [
            (1326, LOGIN),
            (1219, OTHER_LOGIN),
            (53, UNREACHABLE),
            (112, FULL),
            (32, LOCKED),
            (5, DENIED),
        ] {
            assert_eq!(code(io::Error::from_raw_os_error(number)), expected);
        }
    }
}
