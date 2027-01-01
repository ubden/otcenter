use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How sure we are that something works. Nothing starts as `FieldVerified`;
/// only a completed field test form may set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Evidence {
    /// Community source, inference or an unread manual.
    Unverified,
    /// A vendor document or the source of a working implementation says so.
    Documented,
    /// Our own simulator accepts it. That repeats our reading of the document.
    Simulated,
    /// Someone confirmed it on the real device.
    FieldVerified,
}

/// How the program of a device reaches OTCenter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Access {
    /// OTCenter reads it from the device over the network.
    Automatic,
    /// The helper on the engineering PC watches a folder or runs the vendor tool.
    Bridge,
    /// The operator follows on-screen steps; the resulting file is picked up.
    Assisted,
    None,
}

/// What a device can do, answered separately for each function so that no
/// single "supported" flag can hide a gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Function {
    Identify,
    Health,
    Fingerprint,
    ProgramRead,
    ProgramWrite,
    /// A stored backup goes back into the device.
    Restore,
    Image,
    Screen,
    /// Live state of inputs and outputs.
    Io,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Capability {
    pub function: Function,
    pub access: Access,
    pub evidence: Evidence,
    /// `None` means nobody has established it, which is not the same as `false`.
    #[serde(default)]
    pub requires_stop: Option<bool>,
    /// Conditions and limits in plain language, keyed by locale (`tr`, `en`).
    #[serde(default)]
    pub note: Text,
}

/// Text in the two interface languages.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Text {
    #[serde(default)]
    pub tr: String,
    #[serde(default)]
    pub en: String,
}

impl Text {
    pub fn new(tr: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            tr: tr.into(),
            en: en.into(),
        }
    }
}
