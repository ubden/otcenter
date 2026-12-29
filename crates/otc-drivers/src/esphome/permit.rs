//! The allow-list. The same connection that shows a relay also switches it, starts
//! services and replaces the encryption key, so only questions without content leave.
//!
//! Numbers from `api.proto` of ESPHome 2026.12.

use otc_core::{DriverError, DriverResult};

pub const HELLO: u16 = 1;
pub const DISCONNECT: u16 = 5;
pub const DISCONNECT_ANSWER: u16 = 6;
pub const PING: u16 = 7;
pub const PING_ANSWER: u16 = 8;
pub const DEVICE_INFO: u16 = 9;
pub const LIST_ENTITIES: u16 = 11;
pub const SUBSCRIBE_STATES: u16 = 20;

/// Our name and version 1.10 of the API. The greeting is the only message with content, and
/// that is not free either: with its field 4 a visitor has the device call him back.
pub const GREETING: &[u8] = b"\x0a\x08OTCenter\x10\x01\x18\x0a";

/// Everything the driver may ever send.
pub const ALLOWED: [u16; 8] = [
    HELLO,
    DISCONNECT,
    DISCONNECT_ANSWER,
    PING,
    PING_ANSWER,
    DEVICE_INFO,
    LIST_ENTITIES,
    SUBSCRIBE_STATES,
];

pub fn check(kind: u16, data: &[u8]) -> DriverResult<()> {
    let content = if kind == HELLO { GREETING } else { &[] };
    if ALLOWED.contains(&kind) && data == content {
        return Ok(());
    }
    Err(DriverError::Blocked(format!("ESPHome message {kind}")))
}
