//! What the server and the bridge on an engineering computer say to each other.

use std::collections::BTreeMap;

use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ErrorKind;

/// Everything a bridge needs to find and trust its server, as one line to copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pairing {
    /// Addresses of the server; the first one that answers is used.
    pub urls: Vec<String>,
    /// SHA-256 of the server's certificate in hexadecimal digits.
    pub fingerprint: String,
    pub key: String,
}

const MARK: &str = "otc1.";

impl Pairing {
    pub fn encode(&self) -> String {
        let json = serde_json::to_vec(self).unwrap_or_default();
        format!("{MARK}{}", BASE64_URL_SAFE_NO_PAD.encode(json))
    }

    pub fn decode(code: &str) -> Option<Self> {
        // Mail programs like to break long lines.
        let code: String = code.split_whitespace().collect();
        let json = BASE64_URL_SAFE_NO_PAD
            .decode(code.strip_prefix(MARK)?)
            .ok()?;
        serde_json::from_slice(&json).ok()
    }
}

/// Header fields with which a bridge describes itself.
pub const COMPUTER_HEADER: &str = "x-otc-computer";
pub const VERSION_HEADER: &str = "x-otc-version";

#[derive(Debug, Serialize, Deserialize)]
pub struct Work {
    /// How long a folder must stay untouched before it is taken.
    pub quiet_seconds: u64,
    pub watches: Vec<Task>,
    /// A program to start now. Older servers do not know it.
    #[serde(default)]
    pub run: Option<Run>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub path: String,
    pub pattern: String,
    /// Turns the files into open formats before they are sent. Empty for none.
    #[serde(default)]
    pub tool: String,
}

/// What a program on the engineering computer is good for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Purpose {
    /// Reads the program of a device into a folder.
    Read,
    /// Loads the files of a folder into a device.
    Write,
    /// Turns project files into formats that everybody can read.
    Export,
    /// Makes an image of a disk, usually of this very computer, as one file in a folder.
    Image,
}

/// A program that the owner of the engineering computer has set up there. The server learns
/// its name and nothing else: neither what is started nor with which arguments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ToolOffer {
    pub name: String,
    pub purpose: Purpose,
    /// After this time it is ended.
    pub minutes: u32,
}

/// The server asks for one of the offered programs.
#[derive(Clone, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub tool: String,
    pub purpose: Purpose,
    /// Values for the places in its arguments, such as `address`.
    pub values: BTreeMap<String, String>,
    pub username: String,
    pub password: String,
    /// For [`Purpose::Write`]: what the folder has to hold before it starts.
    pub files: Vec<Stored>,
}

impl std::fmt::Debug for Run {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Run")
            .field("id", &self.id)
            .field("tool", &self.tool)
            .field("purpose", &self.purpose)
            .field("values", &self.values)
            .field("username", &self.username)
            .field("password", &"***")
            .field("files", &self.files)
            .finish()
    }
}

/// A sign of life while a program runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunStep {
    /// The last line it wrote.
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunEnd {
    /// For [`Purpose::Read`]: what it left in the folder.
    pub files: Vec<Stored>,
    pub failure: Option<RunFailure>,
    /// The last line of a program that has done its work. It can hold what a person must know,
    /// such as the mode in which a CPU was left. Older bridges do not send it.
    #[serde(default)]
    pub said: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunFailure {
    pub kind: ErrorKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// `ok`, `waiting` or `error`.
    pub state: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stored {
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Delivery {
    pub files: Vec<Stored>,
    /// User who is logged in at the computer.
    pub actor: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bridge_understands_a_server_without_programs() {
        let old = r#"{"quiet_seconds":60,"watches":[{"id":"w","path":"C:\\x","pattern":""}]}"#;
        let work: Work = serde_json::from_str(old).unwrap();
        assert!(work.run.is_none() && work.watches[0].tool.is_empty());
    }

    #[test]
    fn a_password_never_reaches_debug_output() {
        let run = Run {
            id: "r".into(),
            tool: "t".into(),
            purpose: Purpose::Read,
            values: BTreeMap::new(),
            username: "u".into(),
            password: "secret".into(),
            files: vec![],
        };
        assert!(!format!("{run:?}").contains("secret"));
    }

    #[test]
    fn a_pairing_code_survives_a_line_break() {
        let p = Pairing {
            urls: vec!["https://10.0.0.5:8471".into()],
            fingerprint: "ab".repeat(32),
            key: "secret".into(),
        };
        let mut code = p.encode();
        code.insert_str(40, "\r\n ");
        assert_eq!(Pairing::decode(&code), Some(p));
        assert_eq!(Pairing::decode("otc1.%%"), None);
        assert_eq!(Pairing::decode("hello"), None);
    }
}
