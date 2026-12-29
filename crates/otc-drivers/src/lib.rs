//! Read-only access to controllers and panels, one module per protocol family.
//!
//! Each client refuses to send anything outside its own allow-list. Functions that
//! change a device live in a separate `write` module and need a maintenance permit.

pub mod modbus;
pub mod net;
pub mod ping;
pub mod s7;
pub mod tcp;

use std::sync::Arc;

use otc_core::Driver;

/// All drivers, in the order the UI lists them.
pub fn all() -> Vec<Arc<dyn Driver>> {
    vec![
        Arc::new(s7::S7Driver),
        Arc::new(modbus::ModbusDriver),
        Arc::new(ping::PingDriver),
        Arc::new(tcp::TcpDriver),
    ]
}

pub fn by_id(id: &str) -> Option<Arc<dyn Driver>> {
    all().into_iter().find(|d| d.info().id == id)
}
