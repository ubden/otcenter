//! An installation behind a broker, and the endpoints that lead to it.

use std::time::Duration;

use otc_core::{Contact, Driver, DriverResult, Endpoint, HealthReport, Metric};
use otc_drivers::mqtt::{Zigbee2MqttDriver, ZigbeeDeviceDriver};
use otc_sim::mqtt::*;

use super::plant::*;

pub const BASE: &str = "zigbee2mqtt";
pub const DOOR: &str = "0x00158d0001020304";
pub const DEPOT: &str = "0x00124b0022aa0001";
pub const LEAK: &str = "0xa4c13800000000b1";
pub const CORRIDOR: &str = "0x0017880100000c01";
pub const PLUG: &str = "0xa4c13800000000d1";
pub const RELAY: &str = "0x04cf8c0000000e01";
pub const UNSUPPORTED: &str = "0xa4c13800000000f1";

/// As it comes from the factory: its messages do not say when a device spoke.
fn plant() -> ZigbeeState {
    let mut state = ZigbeeState::plant();
    state.config["advanced"]["last_seen"] = "disable".into();
    state
}

/// Reports about itself so often that a test need not wait.
pub fn lively() -> ZigbeeState {
    ZigbeeState {
        health_every: Some(Duration::from_millis(80)),
        ..plant()
    }
}

/// Says nothing by itself after its start.
pub fn still() -> ZigbeeState {
    ZigbeeState {
        health_every: None,
        ..plant()
    }
}

/// Waited for until everything stands at the broker.
pub async fn network(broker: &MqttBroker, state: ZigbeeState) -> VirtualZigbee {
    at(broker, BASE, state).await
}

pub async fn at(broker: &MqttBroker, base: &str, state: ZigbeeState) -> VirtualZigbee {
    let zigbee = VirtualZigbee::start(broker.addr, base, None, state);
    known(broker, &format!("{base}/bridge/devices")).await;
    zigbee
}

/// The way to the installation. The same endpoint with an address leads to a device.
pub fn bridge(broker: &MqttBroker) -> Endpoint {
    let mut ep = endpoint(broker, "");
    ep.options.clear();
    ep
}

pub fn driver() -> Zigbee2MqttDriver {
    Zigbee2MqttDriver {
        patience: Duration::from_millis(1500),
    }
}

/// Health of the installation when it has been heard.
pub async fn heard(ep: &Endpoint) -> HealthReport {
    let ask = async || driver().health(ep).await;
    let live =
        |r: &DriverResult<HealthReport>| r.as_ref().is_ok_and(|h| h.contact == Contact::Device);
    answer(ask, live).await.unwrap()
}

/// Asks for the health of a device until the report fits.
pub async fn device_health(ep: &Endpoint, fits: impl Fn(&HealthReport) -> bool) -> HealthReport {
    let ask = async || ZigbeeDeviceDriver.health(ep).await.unwrap();
    answer(ask, fits).await
}

pub fn metric<'a>(report: &'a HealthReport, id: &str) -> Option<&'a Metric> {
    report.metrics.iter().find(|m| m.id == id)
}

pub fn text_of<'a>(report: &'a HealthReport, code: &str) -> &'a otc_core::Text {
    let found = report.diagnostics.iter().find(|d| d.code == code);
    &found.unwrap_or_else(|| panic!("{code} is missing")).text
}
