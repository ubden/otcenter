//! What the server and the bridge on an engineering computer say to each other.

use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub path: String,
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// `ok`, `waiting` or `error`.
    pub state: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
