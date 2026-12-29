//! Virtual PLCs and panels for tests and for the demo plant.
//!
//! Every simulator answers raw frames, so tests can cut a reply short, stay
//! silent or refuse access. A simulator repeats our own reading of a protocol:
//! a passing test here never counts as proof on real hardware.

pub mod enip;
pub mod esphome;
pub mod fatek;
pub mod fins;
pub mod ftp;
mod host;
pub mod http;
pub mod modbus;
pub mod modbus_maps;
pub mod mqtt;
pub mod node_red;
mod picture;
pub mod raspberry;
pub mod s7;
pub mod shelly;
pub mod siemens_web;
pub mod slmp;
pub mod tasmota_http;
pub mod tls;
pub mod umas;
pub mod vnc;
pub mod xgt;

pub use host::*;
