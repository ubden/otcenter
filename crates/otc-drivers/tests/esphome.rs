//! The ESPHome driver against the virtual board.

mod common;

#[path = "esphome/guard.rs"]
mod guard;
#[path = "esphome/hostile.rs"]
mod hostile;
#[path = "esphome/plant.rs"]
mod plant;
#[path = "boards/raw.rs"]
mod raw;
#[path = "esphome/sign_in.rs"]
mod sign_in;
#[path = "esphome/values.rs"]
mod values;
