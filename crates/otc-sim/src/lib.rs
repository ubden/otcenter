//! Virtual PLCs and panels for tests and for the demo plant.
//!
//! Every simulator answers raw frames, so tests can cut a reply short, stay
//! silent or refuse access. A simulator repeats our own reading of a protocol:
//! a passing test here never counts as proof on real hardware.

mod host;
pub mod modbus;
mod picture;
pub mod s7;
pub mod vnc;

pub use host::*;
