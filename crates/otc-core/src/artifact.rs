use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::Identity;

/// Backup classes B01 to B12 of the catalogue, section 16.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ArtifactClass {
    EditableSource,
    SourceExport,
    CompiledApplication,
    HmiRuntime,
    Configuration,
    RetainData,
    Recipes,
    DeviceImage,
    Firmware,
    History,
    Workstation,
    SecurityMetadata,
}

impl ArtifactClass {
    /// Catalogue code, for reports and manifests.
    pub fn code(self) -> &'static str {
        match self {
            Self::EditableSource => "B01",
            Self::SourceExport => "B02",
            Self::CompiledApplication => "B03",
            Self::HmiRuntime => "B04",
            Self::Configuration => "B05",
            Self::RetainData => "B06",
            Self::Recipes => "B07",
            Self::DeviceImage => "B08",
            Self::Firmware => "B09",
            Self::History => "B10",
            Self::Workstation => "B11",
            Self::SecurityMetadata => "B12",
        }
    }

    pub fn is_editable(self) -> bool {
        matches!(self, Self::EditableSource | Self::SourceExport)
    }
}

/// One file taken from a device, byte for byte.
#[derive(Debug, Clone)]
pub struct Artifact {
    /// Relative path with forward slashes, stable between captures.
    pub path: String,
    pub class: ArtifactClass,
    pub bytes: Vec<u8>,
}

impl Artifact {
    pub fn new(path: impl Into<String>, class: ArtifactClass, bytes: Vec<u8>) -> Self {
        Self {
            path: path.into(),
            class,
            bytes,
        }
    }

    pub fn sha256(&self) -> String {
        sha256_hex(&self.bytes)
    }
}

/// The hash of something too large to hold in memory.
pub fn sha256_of(mut from: impl std::io::Read) -> std::io::Result<String> {
    let mut hash = Sha256::new();
    let mut part = vec![0; 128 * 1024];
    loop {
        match from.read(&mut part)? {
            0 => return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => hash.update(&part[..n]),
        }
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// Everything one backup run collected, including an honest list of gaps.
#[derive(Debug, Clone, Default)]
pub struct Capture {
    pub identity: Identity,
    pub artifacts: Vec<Artifact>,
    pub included: Vec<ArtifactClass>,
    /// What the device holds but this capture does not contain, in plain words.
    pub missing: Vec<crate::Text>,
    /// Whether the vendor describes a way to bring the device back from this alone.
    pub restorable: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_published_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
