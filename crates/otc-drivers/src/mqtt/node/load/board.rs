//! The board as the gates of a permit see it.

use otc_core::{DriverError, DriverResult, Endpoint};

use super::{
    super::{super::text::cleaned, Board, program, wire::Status},
    job::is_mac,
    outcome::Stopped,
};

/// What a board says about itself and its program. The gates of the permit are checked
/// against this, and the loader stops when it is no longer true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    pub chip: String,
    /// As major * 100 + minor, like in a program file. Not every board tells it.
    pub revision: Option<u16>,
    pub mac: String,
    /// SHA-256 of the program, see [`Job::elf`].
    pub elf: String,
    /// The program is no longer on trial.
    pub confirmed: bool,
}

impl Running {
    pub(super) fn of(status: Status) -> Option<Self> {
        Some(Self {
            chip: cleaned(&status.chip, 40)?,
            revision: status.rev,
            mac: status.mac.filter(|m| is_mac(m))?,
            elf: program(status.elf)?,
            confirmed: status.confirmed?,
        })
    }

    /// A new program may begin to tell the revision, so that is not compared.
    pub(super) fn is_same_board(&self, other: &Self) -> bool {
        self.chip == other.chip && self.mac.eq_ignore_ascii_case(&other.mac)
    }

    /// Whether everything is still as the gates saw it.
    pub(super) fn check(&self, seen: &Self) -> Result<(), Stopped> {
        if !self.is_same_board(seen) {
            Err(Stopped::OtherBoard)
        } else if !self.confirmed {
            Err(Stopped::OnTrial)
        } else if self.elf != seen.elf {
            Err(Stopped::ProgramChanged)
        } else {
            Ok(())
        }
    }
}

/// Asks what runs in a board, over the monitoring connection. Sends no command.
pub async fn running(ep: &Endpoint) -> DriverResult<Running> {
    let status = Board::open(ep).await?.status().await?;
    Running::of(status).ok_or_else(|| {
        DriverError::Unsupported(
            "the board does not report its chip, MAC address and SHA-256 of its program".into(),
        )
    })
}

/// Whether a board returns to its old program when the new one does not hold. Whoever
/// loads into one that cannot has to know that before.
pub fn can_return(chip: &str) -> bool {
    chip != "esp8266"
}
