//! The answers of Tasmota are the same over MQTT and HTTP, so the parser is shared with
//! the driver for MQTT. Over HTTP all parts of an answer arrive in one object.

use serde::Deserialize;

pub use crate::mqtt::tasmota::wire::{
    Device, Firmware, Network, Parameters, Running, part, points,
};

/// Object that is only there after a crash; its content is for the makers of Tasmota.
#[derive(Deserialize)]
pub struct Crash {}
