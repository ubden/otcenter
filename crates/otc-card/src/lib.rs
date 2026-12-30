//! Copies memory cards of PLCs, panels and boards bit by bit, and writes them back.
//!
//! This is a program of its own because raw access to a disk needs administrator rights.
//! It can only do three things: list, read a card into a file, write a file to a card.
//! Files can stand in for cards, so that all of it can be tried without a disk.
//! It never formats anything: a SIMATIC card formatted by Windows no longer works.
//! As the service `OTCenterCard` it does the same for a server without these rights, and
//! starts the setup of a newer OTCenter for it.

mod disk;
mod error;
mod fat;
#[cfg(windows)]
mod helper;
mod image;
mod request;
#[cfg(windows)]
mod rights;
pub mod trial;
#[cfg(windows)]
mod update;
#[cfg(windows)]
mod windows;

pub use disk::{Access, Bus, Content, Disk, Holds, Refusal, Volume, refusal, token};
pub use error::{CardError, CardResult};
pub use fat::look;
pub use image::{Areas, Raw, Record, Stage, Step, copy_to_file, write_back};

pub use request::{Ask, Folders, Refused, Release, Request};

#[cfg(windows)]
pub use helper::{Helper, PIPE};
#[cfg(windows)]
pub use rights::act_as;
#[cfg(windows)]
pub use update::{Start, Updates};

#[cfg(windows)]
pub fn access() -> Access {
    match rights::with_own(otc_service::is_administrator) {
        true => Access::Ready,
        false => Access::Rights,
    }
}

#[cfg(windows)]
pub fn list() -> CardResult<Vec<Disk>> {
    rights::with_own(windows::list)
}

/// See [`refusal`], which has to be asked before.
#[cfg(windows)]
pub fn open(disk: &Disk, write: bool) -> CardResult<Box<dyn Raw>> {
    rights::with_own(|| windows::open(disk, write))
}

#[cfg(not(windows))]
pub fn access() -> Access {
    Access::Platform
}

#[cfg(not(windows))]
pub fn list() -> CardResult<Vec<Disk>> {
    Err(CardError::Platform)
}

#[cfg(not(windows))]
pub fn open(_disk: &Disk, _write: bool) -> CardResult<Box<dyn Raw>> {
    Err(CardError::Platform)
}
