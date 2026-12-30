//! Signing in at another Windows computer or a NAS, for as long as the work takes. There is no
//! drive letter, and Windows does not remember the connection. It belongs to the account the
//! server runs as, so it also works for a service without anybody at the screen.

use std::{
    collections::HashMap,
    io,
    sync::{Arc, Mutex},
};

use sha2::{Digest, Sha256};

/// A path as Windows writes it: `//nas/share` means the same as `\\nas\share`, and must not
/// lose its account because of that.
pub fn tidy(path: &str) -> String {
    let path = path.trim();
    match cfg!(windows) && path.starts_with(['\\', '/']) {
        true => path.replace('/', "\\"),
        false => path.into(),
    }
}

/// `\\server\share` out of `\\server\share\folder`; `None` for a path on this computer.
pub fn share_of(path: &str) -> Option<String> {
    let rest = path.strip_prefix(r"\\")?;
    let mut parts = rest.split(['\\', '/']);
    let (server, share) = (parts.next()?, parts.next()?);
    let is_name = |s: &str| !s.is_empty() && !matches!(s, "." | "?" | "..");
    (is_name(server) && is_name(share)).then(|| format!(r"\\{server}\{share}"))
}

/// How this process is signed in at one share.
struct Session {
    username: String,
    /// Not the password itself, which has no business in memory for longer than needed.
    password: [u8; 32],
    users: usize,
}

type Line = Arc<Mutex<Option<Session>>>;

/// All shares that were ever used. Each has a lock of its own: signing in at a server that is
/// switched off takes up to a minute, and the others must not wait for it.
static LINES: Mutex<Option<HashMap<String, Line>>> = Mutex::new(None);

fn line(share: &str) -> Line {
    let mut lines = LINES.lock().unwrap_or_else(|p| p.into_inner());
    let lines = lines.get_or_insert_default();
    lines.entry(share.to_lowercase()).or_default().clone()
}

/// A connection that ends when nobody holds it any more.
pub struct Login {
    share: String,
    line: Line,
}

impl Login {
    pub fn open(share: &str, username: &str, password: &str) -> io::Result<Self> {
        Self::open_by(share, username, password, system::connect)
    }

    fn open_by(
        share: &str,
        username: &str,
        password: &str,
        connect: impl FnOnce(&str, &str, &str) -> io::Result<()>,
    ) -> io::Result<Self> {
        let line = line(share);
        let secret: [u8; 32] = Sha256::digest(password).into();
        let mut session = line.lock().unwrap_or_else(|p| p.into_inner());
        match &mut *session {
            // Windows allows one account for each server.
            Some(s) if s.username != username => {
                return Err(io::Error::from_raw_os_error(OTHER_LOGIN));
            }
            // The open connection says nothing about a password that was not used for it.
            Some(s) if s.password != secret => {
                return Err(io::Error::from_raw_os_error(WRONG_PASSWORD));
            }
            Some(s) => s.users += 1,
            None => {
                connect(share, username, password)?;
                *session = Some(Session {
                    username: username.into(),
                    password: secret,
                    users: 1,
                });
            }
        }
        drop(session);
        Ok(Self {
            share: share.into(),
            line,
        })
    }
}

impl Drop for Login {
    fn drop(&mut self) {
        let mut session = self.line.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(s) = &mut *session {
            s.users -= 1;
            if s.users == 0 {
                *session = None;
                system::disconnect(&self.share);
            }
        }
    }
}

/// ERROR_SESSION_CREDENTIAL_CONFLICT
pub const OTHER_LOGIN: i32 = 1219;
/// ERROR_LOGON_FAILURE
const WRONG_PASSWORD: i32 = 1326;

#[cfg(windows)]
mod system {
    use std::{io, ptr::null_mut};

    use windows_sys::Win32::NetworkManagement::WNet::{
        CONNECT_TEMPORARY, NETRESOURCEW, RESOURCETYPE_DISK, WNetAddConnection2W,
        WNetCancelConnection2W,
    };

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    pub fn connect(share: &str, username: &str, password: &str) -> io::Result<()> {
        let (mut share, username, password) = (wide(share), wide(username), wide(password));
        let what = NETRESOURCEW {
            dwType: RESOURCETYPE_DISK,
            lpLocalName: null_mut(),
            lpRemoteName: share.as_mut_ptr(),
            ..Default::default()
        };
        // SAFETY: all texts end with a zero and outlive the call, which only reads them.
        let code = unsafe {
            WNetAddConnection2W(
                &what,
                password.as_ptr(),
                username.as_ptr(),
                CONNECT_TEMPORARY,
            )
        };
        match code {
            0 => Ok(()),
            code => Err(io::Error::from_raw_os_error(code as i32)),
        }
    }

    pub fn disconnect(share: &str) {
        // SAFETY: the text ends with a zero and outlives the call.
        let code = unsafe { WNetCancelConnection2W(wide(share).as_ptr(), 0, 0) };
        if code != 0 {
            tracing::warn!("the connection to {share} stays open: error {code}");
        }
    }
}

#[cfg(not(windows))]
mod system {
    use std::io;

    pub fn connect(_: &str, _: &str, _: &str) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
    pub fn disconnect(_: &str) {}
}

#[cfg(test)]
mod tests {
    use std::{sync::mpsc::channel, thread};

    use super::*;

    #[test]
    fn a_server_that_hangs_holds_up_nobody_else() {
        let (entered, hangs) = channel();
        let (answer, waits) = channel::<()>();
        let slow = thread::spawn(move || {
            Login::open_by(r"\\off.invalid\a", "u", "p", |_, _, _| {
                entered.send(()).unwrap();
                let _ = waits.recv();
                Err(io::Error::from_raw_os_error(53))
            })
            .is_err()
        });
        hangs.recv().unwrap();
        let open = |user: &str, password: &str| {
            let done = Login::open_by(r"\\on.invalid\a", user, password, |_, _, _| Ok(()));
            done.map_err(|e| e.raw_os_error())
        };
        let one = open("u", "p").unwrap();
        let two = open("u", "p").unwrap();
        assert_eq!(open("other", "p").err(), Some(Some(OTHER_LOGIN)));
        assert_eq!(open("u", "typo").err(), Some(Some(WRONG_PASSWORD)));
        drop((one, two));
        assert!(open("other", "p").is_ok());
        drop(answer);
        assert!(slow.join().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn slashes_do_not_hide_a_share() {
        assert_eq!(tidy(" //nas/yedek/a "), r"\\nas\yedek\a");
        assert_eq!(tidy(r"E:/yedek"), "E:/yedek");
        assert_eq!(
            share_of(&tidy("//nas/yedek")).as_deref(),
            Some(r"\\nas\yedek")
        );
    }

    #[test]
    fn the_share_is_the_first_two_names() {
        assert_eq!(share_of(r"\\nas\yedek").as_deref(), Some(r"\\nas\yedek"));
        assert_eq!(
            share_of(r"\\10.0.0.5\yedek\a\b").as_deref(),
            Some(r"\\10.0.0.5\yedek")
        );
        for other in [
            r"D:\yedek",
            r"\\nas",
            r"\\nas\",
            r"\\?\C:\x",
            r"\\.\PhysicalDrive0\x",
            "/mnt/nas",
            "",
        ] {
            assert_eq!(share_of(other), None, "{other}");
        }
    }
}
