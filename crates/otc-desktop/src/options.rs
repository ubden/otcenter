//! The command line. A shortcut needs none of it.

use std::{ffi::OsString, net::SocketAddr, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Only this computer: everything else is not encrypted here.
    pub server: SocketAddr,
    /// Data folder for a server that this program starts. The server knows the usual one.
    pub data: Option<PathBuf>,
}

/// Not encrypted, so nothing but this computer.
fn is_here(address: &SocketAddr) -> bool {
    address.ip().is_loopback() && address.port() != 0
}

impl Options {
    /// Without `--server` it is the address of the `installed` server, as it is today: a
    /// shortcut would not notice that somebody has given it another one.
    pub fn read(
        arguments: impl IntoIterator<Item = OsString>,
        installed: impl FnOnce() -> Option<SocketAddr>,
    ) -> Result<Self, String> {
        let (mut server, mut data) = (None, None);
        let mut arguments = arguments.into_iter();
        while let Some(name) = arguments.next() {
            let shown = name.to_string_lossy().into_owned();
            let value = arguments.next().ok_or(shown.clone())?;
            match &*shown {
                "--server" => {
                    let value = value.to_string_lossy();
                    let address = value.parse().ok().filter(is_here);
                    server = Some(address.ok_or(format!("{shown} {value}"))?);
                }
                "--data" => {
                    let folder = std::path::absolute(value).map_err(|e| format!("{shown}: {e}"))?;
                    data = Some(folder);
                }
                _ => return Err(shown),
            }
        }
        let server = server.or_else(|| installed().filter(is_here));
        Ok(Self {
            server: server.unwrap_or(([127, 0, 0, 1], 8470).into()),
            data,
        })
    }

    pub fn address(&self) -> String {
        format!("http://{}", self.server)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(words: &[&str]) -> Result<Options, String> {
        Options::read(words.iter().map(Into::into), || None)
    }

    #[test]
    fn the_installed_server_says_where_it_is() {
        let address = |words: &[&str], installed: &str| {
            let words = words.iter().map(Into::into);
            let options = Options::read(words, || installed.parse().ok());
            options.unwrap().address()
        };
        assert_eq!(address(&[], "127.0.0.1:9000"), "http://127.0.0.1:9000");
        assert_eq!(address(&["--data", "x"], "[::1]:1"), "http://[::1]:1");
        let given = ["--server", "127.0.0.1:8499"];
        assert_eq!(address(&given, "127.0.0.1:9000"), "http://127.0.0.1:8499");
        for bad in ["", "0.0.0.0:9000", "192.168.1.5:9000", "127.0.0.1:0"] {
            assert_eq!(address(&[], bad), "http://127.0.0.1:8470", "{bad}");
        }
    }

    #[test]
    fn only_a_server_on_this_computer() {
        assert_eq!(read(&[]).unwrap().address(), "http://127.0.0.1:8470");
        let other = read(&["--server", "[::1]:8499", "--data", "x"]).unwrap();
        assert_eq!(other.address(), "http://[::1]:8499");
        assert!(other.data.unwrap().is_absolute());
        for bad in [
            &["--server", "192.168.1.5:8470"][..],
            &["--server", "127.0.0.1:0"],
            &["--server", "evil.example"],
            &["--server"],
            &["--help"],
        ] {
            assert!(read(bad).is_err(), "{bad:?}");
        }
    }
}
