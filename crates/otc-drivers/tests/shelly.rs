//! The Shelly driver against virtual devices of the first and the second generation.

mod common;

#[path = "shelly/capture.rs"]
mod capture;
#[path = "shelly/guard.rs"]
mod guard;
#[path = "shelly/hostile.rs"]
mod hostile;
#[path = "shelly/plant.rs"]
mod plant;
#[path = "boards/raw.rs"]
mod raw;
#[path = "shelly/sign_in.rs"]
mod sign_in;
#[path = "shelly/values.rs"]
mod values;
