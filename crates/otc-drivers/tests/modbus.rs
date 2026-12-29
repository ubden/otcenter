mod common;

use common::tcp;
use otc_core::*;
use otc_drivers::modbus::ModbusDriver;
use otc_sim::{Behavior, modbus::ModbusDevice};

#[tokio::test]
async fn reads_device_identification() {
    let (_sim, ep) = tcp(ModbusDevice::with_identification(&[
        (0, "Schneider Electric"),
        (1, "TM241CE24T"),
        (2, "05.01.12.06"),
    ]))
    .await;
    let id = ModbusDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Schneider Electric"));
    assert_eq!(id.model.as_deref(), Some("TM241CE24T"));
    assert_eq!(id.firmware.as_deref(), Some("05.01.12.06"));
}

#[tokio::test]
async fn a_device_without_identification_is_still_healthy() {
    let (sim, ep) = tcp(ModbusDevice::default()).await;
    assert!(matches!(
        ModbusDriver.identify(&ep).await,
        Err(DriverError::Unsupported(_))
    ));
    assert_eq!(
        ModbusDriver.health(&ep).await.unwrap().condition,
        Condition::Reachable
    );
    assert!(
        sim.device
            .seen
            .lock()
            .unwrap()
            .iter()
            .all(|f| [3, 0x2B].contains(f))
    );
}

#[tokio::test]
async fn silence_is_a_timeout() {
    let (sim, ep) = tcp(ModbusDevice::default()).await;
    sim.set_behavior(Behavior::Silent);
    assert_eq!(ModbusDriver.health(&ep).await, Err(DriverError::Timeout));
}
