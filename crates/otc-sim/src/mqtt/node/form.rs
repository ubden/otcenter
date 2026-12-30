//! The strict forms of the contract. What does not fit is no message: a missing field, a known
//! field that appears twice, another version, an id that is no hexadecimal number.

use serde::{Deserialize, de::DeserializeOwned};

/// The largest message of the contract.
const LARGEST: usize = 8 * 1024;

/// Reads straight into the struct: a detour over [`serde_json::Value`] would lose the fields
/// that appear twice. An array would fill the struct as well, but a message is an object.
pub fn parse<T: DeserializeOwned>(payload: &[u8]) -> Option<T> {
    let fits = payload.len() <= LARGEST && payload.trim_ascii_start().starts_with(b"{");
    fits.then(|| serde_json::from_slice(payload).ok())?
}

/// `v` of this contract.
#[derive(Deserialize)]
#[serde(try_from = "u64")]
pub struct One;

impl TryFrom<u64> for One {
    type Error = &'static str;

    fn try_from(v: u64) -> Result<Self, Self::Error> {
        (v == 1).then_some(Self).ok_or("another version")
    }
}

/// 1 to 32 hexadecimal digits.
#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Id(pub String);

impl TryFrom<String> for Id {
    type Error = &'static str;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        let right = (1..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit());
        right.then_some(Self(id)).ok_or("no id")
    }
}

/// A whole number that every JSON reader keeps: at most 2^53 - 1.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "u64")]
pub struct Whole(pub u64);

impl TryFrom<u64> for Whole {
    type Error = &'static str;

    fn try_from(n: u64) -> Result<Self, Self::Error> {
        (n < 1 << 53).then_some(Self(n)).ok_or("too large")
    }
}

/// SHA-256 as 64 hexadecimal digits in lower case.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
pub struct Hash(pub String);

impl TryFrom<String> for Hash {
    type Error = &'static str;

    fn try_from(hash: String) -> Result<Self, Self::Error> {
        let digit = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        let right = hash.len() == 64 && hash.bytes().all(digit);
        right.then_some(Self(hash)).ok_or("no SHA-256")
    }
}
