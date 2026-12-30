//! Recognises vendor project files and turns the readable ones into text.
//!
//! The text exists only to compare versions. A device is always restored from the
//! original bytes. All input is untrusted: a file from a plant can be damaged or hostile.

pub mod esp;
pub mod ladder;
mod node_red;
mod read;
mod zigbee;

use otc_core::ArtifactClass;
use serde::Serialize;
use ts_rs::TS;

/// Raise this when the derived text of an unchanged file would look different, so that
/// a new OTCenter version is not mistaken for a changed program.
pub const READER_VERSION: u32 = 3;

/// What a file is, judged by its content first and its extension second.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Format {
    /// Stable id such as `l5x`; `unknown` when nothing matched.
    pub id: &'static str,
    /// Name shown to the user, such as "Logix Designer L5X".
    pub name: &'static str,
    /// Vendor id of the library, when the format belongs to one.
    pub vendor: Option<&'static str>,
    pub class: ArtifactClass,
    /// Whether [`read`] can derive text from it.
    pub readable: bool,
}

/// How the interface shows and compares a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Lang {
    /// Rungs in the notation of [`ladder`].
    Ladder,
    /// Structured text, SCL and similar.
    St,
    /// Instruction or statement list.
    Il,
    /// `name : type := value // comment` lines: tags, symbols, data blocks.
    Data,
    /// Settings, hardware lists, anything else.
    Plain,
}

/// One part of a program in comparable form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedText {
    /// Relative path with forward slashes that stays the same between versions,
    /// such as `programs/MainProgram/Conveyor.ladder`.
    pub path: String,
    pub lang: Lang,
    /// Ends with a line feed and never contains carriage returns.
    pub body: String,
}

/// The readable content of one file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reading {
    pub texts: Vec<DerivedText>,
    /// The file or parts of it are locked by the vendor's protection and were left alone.
    pub protected: bool,
    /// Software and version that wrote the file, when the file says so.
    pub tool: Option<String>,
}

pub fn detect(path: &str, bytes: &[u8]) -> Format {
    read::detect(path, bytes)
}

/// Id and name of every format that [`detect`] can report, except `unknown`.
pub fn names() -> impl Iterator<Item = (&'static str, &'static str)> {
    read::names()
}

/// The content of a file when it is text, in whatever encoding and under whatever name.
pub fn as_text(bytes: &[u8]) -> Option<std::borrow::Cow<'_, str>> {
    read::as_text(bytes)
}

/// `None` when the format is not readable. A damaged file of a readable format is an error text.
pub fn read(path: &str, bytes: &[u8]) -> Option<Result<Reading, String>> {
    read::read(path, bytes)
}
