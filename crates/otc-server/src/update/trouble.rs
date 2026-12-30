use std::io;

use otc_store::StoreError;
use otc_update::Refused;

use crate::error::ApiError;

/// Why looking for a new version or installing it did not work: a stable word that the page
/// translates, and a technical text for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub code: &'static str,
    pub text: String,
}

impl Trouble {
    /// No way to GitHub, or it broke off. Usual in a plant.
    pub const UNREACHABLE: &str = "update_unreachable";
    /// Also when the clock of this computer is wrong.
    pub const CERTIFICATE: &str = "update_certificate";
    /// Something answers, but not as GitHub does, such as the login page of a network.
    pub const ANSWER: &str = "update_answer";
    pub const LIMIT: &str = "update_limit";
    /// Tag, manifest and files of the release do not belong together.
    pub const RELEASE: &str = "update_release";
    pub const NO_ROOM: &str = "update_no_room";
    pub const DISK: &str = "update_disk";
    pub const STOPPED: &str = "update_stopped";
    /// Important work did not end in the time that an automatic installation has.
    pub const WAITED: &str = "update_waited";
    /// The server ended before the installation began.
    pub const INTERRUPTED: &str = "update_interrupted";
    /// The helper is working with a card.
    pub const CARD: &str = "update_card";
    pub const HELPER: &str = "update_helper";
    /// The helper has not answered for several nights.
    pub const HELPER_GONE: &str = "update_helper_gone";
    pub const HELPER_REFUSED: &str = "update_helper_refused";
    /// The setup has begun and never stopped this server.
    pub const NO_RESTART: &str = "update_no_restart";
    /// The server has started again and is still the earlier one.
    pub const NOT_INSTALLED: &str = "update_not_installed";
    pub const INTERNAL: &str = "internal";

    pub fn new(code: &'static str, text: impl Into<String>) -> Self {
        Self {
            code,
            text: text.into(),
        }
    }

    /// May be over by the next night. After anything else only a person may ask for the same
    /// version again.
    pub fn is_passing(&self) -> bool {
        matches!(
            self.code,
            Self::UNREACHABLE
                | Self::CERTIFICATE
                | Self::ANSWER
                | Self::LIMIT
                | Self::NO_ROOM
                | Self::DISK
                | Self::STOPPED
                | Self::WAITED
                | Self::INTERRUPTED
                | Self::CARD
                | Self::HELPER
                | Self::INTERNAL
        )
    }

    /// The disk of this computer, not the way to GitHub.
    pub fn disk(e: &io::Error) -> Self {
        let code = match e.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::NO_ROOM,
            _ => Self::DISK,
        };
        Self::new(code, e.to_string())
    }
}

impl From<Refused> for Trouble {
    fn from(refused: Refused) -> Self {
        Self::new(refused.code(), refused.to_string())
    }
}

impl From<ApiError> for Trouble {
    fn from(e: ApiError) -> Self {
        Self::new(Self::INTERNAL, format!("{} {}", e.code, e.detail))
    }
}

impl From<StoreError> for Trouble {
    fn from(e: StoreError) -> Self {
        Self::new(Self::INTERNAL, e.to_string())
    }
}
