//! Copies memory cards of PLCs, panels and boards bit by bit, and writes them back.
//!
//! This is a program of its own because raw access to a disk needs administrator rights.
//! It can only do three things: list, read a card into a file, write a file to a card.
//! Files can stand in for cards, so that all of it can be tried without a disk.
//! It never formats anything: a SIMATIC card formatted by Windows no longer works.

mod disk;
mod error;
mod fat;
mod image;
pub mod trial;
#[cfg(windows)]
mod windows;

pub use disk::{Access, Bus, Content, Disk, Holds, Refusal, Volume, refusal, token};
pub use error::{CardError, CardResult};
pub use fat::look;
pub use image::{Areas, Raw, Record, Stage, Step, copy_to_file, write_back};

#[cfg(windows)]
pub use windows::{access, list, open};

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
