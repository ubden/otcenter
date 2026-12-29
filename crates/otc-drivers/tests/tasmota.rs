//! The Tasmota driver for HTTP against the virtual board.

mod common;

#[path = "tasmota/guard.rs"]
mod guard;
#[path = "tasmota/hostile.rs"]
mod hostile;
#[path = "tasmota/plant.rs"]
mod plant;
#[path = "boards/raw.rs"]
mod raw;
#[path = "tasmota/sign_in.rs"]
mod sign_in;
#[path = "tasmota/values.rs"]
mod values;
