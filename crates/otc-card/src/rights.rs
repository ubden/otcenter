//! Whose rights count. Behind the service this program could do anything on the computer, but
//! only a card needs that. Files are opened with the rights of whoever asked, so a path that
//! leads somewhere else gives nobody more than he has anyway.

use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    ptr::{null, null_mut},
};

use windows_sys::Win32::{
    Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation},
    Security::{RevertToSelf, TOKEN_IMPERSONATE, TOKEN_QUERY},
    System::{
        Pipes::ImpersonateNamedPipeClient,
        Threading::{GetCurrentThread, OpenThreadToken, SetThreadToken},
    },
};

fn checked(ok: i32) -> io::Result<()> {
    match ok {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn token_of_thread() -> io::Result<OwnedHandle> {
    let mut token = null_mut();
    // SAFETY: the handle of the own thread needs no closing; the other one is closed only by
    // the value that is returned.
    unsafe {
        checked(OpenThreadToken(
            GetCurrentThread(),
            TOKEN_IMPERSONATE | TOKEN_QUERY,
            1,
            &mut token,
        ))?;
        Ok(OwnedHandle::from_raw_handle(token))
    }
}

/// The rights of the program at the other end of a pipe.
pub struct Client(OwnedHandle);

impl Client {
    /// Something must have been read from the pipe before.
    pub fn of(pipe: RawHandle) -> io::Result<Self> {
        // SAFETY: the caller holds the pipe open.
        checked(unsafe { ImpersonateNamedPipeClient(pipe) })?;
        let token = token_of_thread();
        // SAFETY: needs nothing.
        if unsafe { RevertToSelf() } == 0 {
            // Nothing may go on with rights that belong to somebody else.
            std::process::abort();
        }
        Ok(Self(token?))
    }

    /// Hands the rights on to programs that are started from now on, under this number.
    pub fn hand_on(&self) -> io::Result<String> {
        let handle = self.0.as_raw_handle();
        // SAFETY: the handle is open.
        checked(unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) })?;
        Ok((handle as usize).to_string())
    }

    /// Does something on this thread with these rights.
    pub fn lend<T>(&self, work: impl FnOnce() -> T) -> io::Result<T> {
        // SAFETY: the token is open.
        checked(unsafe { SetThreadToken(null(), self.0.as_raw_handle()) })?;
        let _own = Own;
        Ok(work())
    }
}

/// Gives up borrowed rights at the end, however that comes.
struct Own;

impl Drop for Own {
    fn drop(&mut self) {
        // SAFETY: needs nothing.
        if unsafe { RevertToSelf() } == 0 {
            // Nothing may go on with rights that belong to somebody else.
            std::process::abort();
        }
    }
}

/// From here on this thread has the rights that were handed on under this number.
pub fn act_as(number: usize) -> io::Result<()> {
    // SAFETY: a number that is no such handle is refused by Windows.
    checked(unsafe { SetThreadToken(null(), number as RawHandle) })
}

/// Gives the borrowed rights back at the end, however that comes.
struct Again(OwnedHandle);

impl Drop for Again {
    fn drop(&mut self) {
        // SAFETY: the token is open.
        if unsafe { SetThreadToken(null(), self.0.as_raw_handle()) } == 0 {
            std::process::abort();
        }
    }
}

/// Does something with the rights of this program itself.
pub fn with_own<T>(work: impl FnOnce() -> T) -> T {
    let _again = token_of_thread().ok().map(|token| {
        // SAFETY: needs nothing. If it fails, the work has fewer rights and not more.
        unsafe { RevertToSelf() };
        Again(token)
    });
    work()
}
