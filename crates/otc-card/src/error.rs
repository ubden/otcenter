use std::io;

use crate::Refusal;

pub type CardResult<T> = Result<T, CardError>;

#[derive(Debug, thiserror::Error)]
pub enum CardError {
    #[error("administrator rights are needed to read a card")]
    Rights,
    #[error("there is no disk {0}")]
    NotFound(u32),
    #[error("this disk is never written: {0:?}")]
    Refused(Refusal),
    #[error("a program is using the card; close its files and folders")]
    InUse,
    #[error("another card is being copied or written on this computer")]
    Busy,
    #[error("this is not the card that was chosen; look at the list again")]
    Changed,
    #[error("the card is write protected; an SD card has a slider for this at its side")]
    WriteProtected,
    #[error("the card is too small: it has {card} bytes, the image needs {image}")]
    TooSmall { card: u64, image: u64 },
    #[error("the image file does not fit its record; nothing was written")]
    ImageDamaged,
    #[error("the image has areas that could not be read when it was made")]
    ImageIncomplete,
    #[error("the card returns something else than was written, first at byte {at}")]
    Differs { at: u64 },
    #[error("too many unreadable areas; the card is probably defective")]
    Defective,
    #[error("the file {0} already exists")]
    Exists(String),
    #[error("stopped")]
    Stopped,
    #[error("cards cannot be copied on this system yet")]
    Platform,
    /// The card or its reader.
    #[error("{what}: {source}")]
    Io {
        what: &'static str,
        source: io::Error,
    },
    /// The image or the folder it is in.
    #[error("{what}: {source}")]
    File {
        what: &'static str,
        source: io::Error,
    },
}

impl CardError {
    /// Stable word for programs that call this one.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Rights => "rights",
            Self::NotFound(_) => "not_found",
            Self::Refused(_) => "refused",
            Self::InUse => "in_use",
            Self::Busy => "busy",
            Self::Changed => "changed",
            Self::WriteProtected => "write_protected",
            Self::TooSmall { .. } => "too_small",
            Self::ImageDamaged => "image_damaged",
            Self::ImageIncomplete => "image_incomplete",
            Self::Differs { .. } => "differs",
            Self::Defective => "defective",
            Self::Exists(_) => "exists",
            Self::Stopped => "stopped",
            Self::Platform => "platform",
            Self::Io { .. } => "io",
            Self::File { .. } => "file",
        }
    }

    pub(crate) fn io(what: &'static str) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::Io { what, source }
    }

    pub(crate) fn file(what: &'static str) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::File { what, source }
    }
}
