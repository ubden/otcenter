//! What a release of OTCenter has to look like before anybody runs its setup.
//!
//! The server asks here before it shows or downloads a release. The helper, which has all
//! rights on the computer, asks again with the keys built into it and believes nothing that
//! the server says. This crate knows no network and nothing of Windows.

mod check;
mod keys;
mod manifest;
mod version;

pub use check::Check;
pub use keys::{KEYS, Key, built_in, read_keys};
pub use manifest::{LARGEST, LONGEST, Manifest, Notes, Setup};
pub use version::Version;

/// Why a release is not taken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("no key for releases is built into this program")]
    NoKey,
    #[error("the manifest is longer than 64 KB")]
    TooLong,
    #[error("the manifest is not signed by a key that this program knows")]
    Signature,
    #[error("the manifest is signed but makes no sense: {0}")]
    Content(String),
    #[error("the setup is not the one that the manifest promises: {0}")]
    File(&'static str),
}

impl Refused {
    /// Stable word for the API and for the answers of the helper.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoKey => "update_no_key",
            Self::TooLong | Self::Content(_) => "update_manifest",
            Self::Signature => "update_signature",
            Self::File(_) => "update_file",
        }
    }
}
