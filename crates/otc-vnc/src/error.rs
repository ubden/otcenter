use std::io;

#[derive(Debug, thiserror::Error)]
pub enum VncError {
    #[error("cannot reach the panel: {0}")]
    Unreachable(io::Error),
    #[error("the port is open but nobody answered in time")]
    Timeout,
    #[error("the panel closed the connection")]
    Closed,
    #[error("the answer is not from a VNC server: {0}")]
    NotVnc(String),
    #[error("the panel asks for a password")]
    PasswordNeeded,
    #[error("the panel did not accept the password")]
    WrongPassword,
    #[error("the panel only offers security types this program cannot use: {0:?}")]
    Security(Vec<u32>),
    #[error("the panel refused: {0}")]
    Refused(String),
}

impl VncError {
    /// Short name for the interface.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreachable(_) => "unreachable",
            Self::Timeout => "timeout",
            Self::Closed => "closed",
            Self::NotVnc(_) => "not_vnc",
            Self::PasswordNeeded => "password_needed",
            Self::WrongPassword => "wrong_password",
            Self::Security(_) => "security",
            Self::Refused(_) => "refused",
        }
    }
}

impl From<io::Error> for VncError {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::TimedOut => Self::Timeout,
            io::ErrorKind::UnexpectedEof
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe => Self::Closed,
            _ => Self::Unreachable(e),
        }
    }
}
