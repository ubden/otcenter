//! Read-only access to controllers and panels, one module per protocol family.
//!
//! Each client refuses to send anything outside its own allow-list. Functions that
//! change a device live in a separate `write` module and need a maintenance permit.

mod boards;
pub mod enip;
pub mod esphome;
pub mod fatek;
pub mod find;
pub mod fins;
pub mod ftp;
pub mod modbus;
pub mod modbus_maps;
pub mod mqtt;
pub mod net;
pub mod node_red;
pub mod ping;
pub mod raspberry;
pub mod s7;
pub mod shelly;
pub mod siemens_web;
pub mod slmp;
pub mod tasmota;
pub mod tcp;
pub mod umas;
pub mod xgt;

use std::sync::Arc;

use otc_core::Driver;

/// All drivers, in the order the UI lists them.
pub fn all() -> Vec<Arc<dyn Driver>> {
    vec![
        Arc::new(s7::S7Driver),
        Arc::new(siemens_web::SiemensWebDriver),
        Arc::new(slmp::SlmpDriver),
        Arc::new(fins::FinsDriver),
        Arc::new(fatek::FatekDriver),
        Arc::new(xgt::XgtDriver),
        Arc::new(enip::EnipDriver),
        Arc::new(umas::UmasDriver),
        Arc::new(ftp::FtpDriver::SCHNEIDER),
        Arc::new(ftp::FtpDriver::OMRON),
        Arc::new(ftp::FtpDriver::HMI),
        Arc::new(modbus::ModbusDriver),
        Arc::new(modbus_maps::MapDriver(&modbus_maps::M2X1)),
        Arc::new(modbus_maps::MapDriver(&modbus_maps::M221)),
        Arc::new(modbus_maps::MapDriver(&modbus_maps::DVP)),
        Arc::new(modbus_maps::MapDriver(&modbus_maps::WEINTEK)),
        Arc::new(modbus_maps::MapDriver(&modbus_maps::FBS)),
        Arc::new(mqtt::NodeDriver),
        Arc::new(mqtt::TasmotaDriver),
        Arc::new(mqtt::Zigbee2MqttDriver::default()),
        Arc::new(mqtt::ZigbeeDeviceDriver),
        Arc::new(tasmota::TasmotaDriver),
        Arc::new(esphome::EsphomeDriver),
        Arc::new(shelly::ShellyDriver),
        Arc::new(raspberry::RaspberryDriver),
        Arc::new(node_red::NodeRedDriver),
        Arc::new(ping::PingDriver),
        Arc::new(tcp::TcpDriver),
    ]
}

pub fn by_id(id: &str) -> Option<Arc<dyn Driver>> {
    all().into_iter().find(|d| d.info().id == id)
}
