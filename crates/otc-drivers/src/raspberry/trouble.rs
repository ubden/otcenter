//! Why there is no usable connection, told so that a person can act on it.

use otc_core::{Diagnostic, DriverError, Severity};

use super::text::{clean, finding};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// Nobody has confirmed the key of this computer yet.
    NewHost {
        seen: String,
    },
    ChangedHost {
        known: String,
        seen: String,
    },
    /// The sign-in was refused. The same credentials are not tried again by themselves.
    Refused(DriverError),
    Driver(DriverError),
}

impl Trouble {
    /// `None` for what the kind of the error already says.
    pub fn finding(&self) -> Option<Diagnostic> {
        Some(match self {
            Self::NewHost { seen } => finding(
                Severity::Warning,
                "ssh.host_key_unknown",
                format!(
                    "Bu bilgisayarın anahtarı henüz onaylanmadı, bu yüzden parola gönderilmedi. Görülen: {seen}. Cihazda \"ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub\" aynı değeri gösteriyorsa bağlantı ayarlarında onaylayın."
                ),
                format!(
                    "The key of this computer has not been confirmed yet, so no password was sent. Seen: {seen}. If \"ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub\" shows the same on the device, confirm it in the connection settings."
                ),
            ),
            Self::ChangedHost { known, seen } => finding(
                Severity::Fault,
                "ssh.host_key_changed",
                format!(
                    "Bu adreste başka bir anahtar yanıt veriyor, parola gönderilmedi. Beklenen: {known}, görülen: {seen}. Sistem yeniden kurulduysa yeni değeri cihazda denetleyip girin; kurulmadıysa araya giren biri olabilir."
                ),
                format!(
                    "Another key answers at this address, no password was sent. Expected: {known}, seen: {seen}. If the system was installed again, check the new value on the device and enter it; if not, somebody may be in between."
                ),
            ),
            Self::Refused(_) | Self::Driver(_) => return None,
        })
    }
}

impl From<DriverError> for Trouble {
    fn from(e: DriverError) -> Self {
        Self::Driver(e)
    }
}

impl From<Trouble> for DriverError {
    fn from(t: Trouble) -> Self {
        match t {
            Trouble::NewHost { seen } => Self::Precondition(format!(
                "the host key is not confirmed yet; seen: {seen}; compare it on the device and enter it as host_key"
            )),
            Trouble::ChangedHost { known, seen } => Self::Protected(format!(
                "the host key changed: expected {known}, seen {seen}"
            )),
            Trouble::Refused(e) | Trouble::Driver(e) => e,
        }
    }
}

pub fn of_ssh(e: russh::Error) -> DriverError {
    use russh::Error as E;
    match e {
        E::IO(e) => e.into(),
        E::HUP | E::Disconnect | E::SendError | E::RecvError => gone(),
        E::ConnectionTimeout | E::KeepaliveTimeout | E::InactivityTimeout | E::Elapsed(_) => {
            DriverError::Timeout
        }
        E::Version => DriverError::protocol("no SSH server answers at this address"),
        E::NoCommonAlgo { kind, .. } => DriverError::Unsupported(format!(
            "the SSH server offers nothing in common for {kind:?}; needed are curve25519-sha256, a host key of type ssh-ed25519 and chacha20-poly1305 or aes256-gcm"
        )),
        E::ChannelOpenFailure(_) => {
            DriverError::Protected("the computer allows no further channel".into())
        }
        other => DriverError::protocol(format!("SSH: {}", clean(&other.to_string(), 120))),
    }
}

pub fn gone() -> DriverError {
    DriverError::Unreachable("the computer closed the connection".into())
}
