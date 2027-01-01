use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub type DriverResult<T> = Result<T, DriverError>;

/// Why talking to a device failed. The kinds are stable because the UI
/// translates them and the scheduler decides on retries from them.
#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum DriverError {
    #[error("device did not answer in time")]
    Timeout,
    #[error("no usable connection: {0}")]
    Unreachable(String),
    /// Password, read protection or an upload lock. Never retried by other means.
    #[error("device is protected: {0}")]
    Protected(String),
    #[error("credentials are missing or were rejected")]
    Auth,
    #[error("not supported by this device: {0}")]
    Unsupported(String),
    /// The reply violates the protocol, for example because it was cut short.
    #[error("unexpected reply: {0}")]
    Protocol(String),
    /// A condition the operator must create first, such as STOP mode.
    #[error("precondition not met: {0}")]
    Precondition(String),
    /// A read-only driver was asked to send something outside its allow-list.
    #[error("blocked: command {0} is not on the read-only allow-list")]
    Blocked(String),
    #[error("i/o error: {0}")]
    Io(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ErrorKind {
    Timeout,
    Unreachable,
    Protected,
    Auth,
    Unsupported,
    Protocol,
    Precondition,
    Blocked,
    Io,
}

impl DriverError {
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::Timeout => ErrorKind::Timeout,
            Self::Unreachable(_) => ErrorKind::Unreachable,
            Self::Protected(_) => ErrorKind::Protected,
            Self::Auth => ErrorKind::Auth,
            Self::Unsupported(_) => ErrorKind::Unsupported,
            Self::Protocol(_) => ErrorKind::Protocol,
            Self::Precondition(_) => ErrorKind::Precondition,
            Self::Blocked(_) => ErrorKind::Blocked,
            Self::Io(_) => ErrorKind::Io,
        }
    }

    pub fn protocol(msg: impl Into<String>) -> Self {
        Self::Protocol(msg.into())
    }

    /// The same trouble, for a [`crate::Writer`] that has not written anything yet. The kinds
    /// that say so by themselves stay as they are; of every other one a person would have to
    /// think that the device holds half a program.
    pub fn untouched(self) -> Self {
        match self {
            Self::Timeout | Self::Protocol(_) | Self::Io(_) => {
                Self::Precondition(format!("nothing was written: {self}"))
            }
            e => e,
        }
    }

    /// Only transient network conditions are worth another attempt.
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Timeout | Self::Unreachable(_) | Self::Io(_))
    }
}

impl From<std::io::Error> for DriverError {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind as K;
        match e.kind() {
            K::TimedOut => Self::Timeout,
            K::ConnectionRefused
            | K::ConnectionReset
            | K::ConnectionAborted
            | K::HostUnreachable
            | K::NetworkUnreachable
            | K::AddrNotAvailable => Self::Unreachable(e.to_string()),
            K::UnexpectedEof => Self::Protocol("connection closed in the middle of a reply".into()),
            _ => Self::Io(e.to_string()),
        }
    }
}
