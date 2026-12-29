//! Identity, health and pins.

use otc_core::{Driver, DriverError, IoRange, IoReport, IoSource, Severity};
use otc_drivers::tasmota::TasmotaDriver;
use otc_sim::tasmota_http::*;

use super::plant::*;

#[tokio::test]
async fn the_board_introduces_itself() {
    let (_sim, ep) = relay().await;
    let id = TasmotaDriver.identify(&ep).await.unwrap();
    assert_eq!(id.name.as_deref(), Some("Drenaj pompası"));
    assert_eq!(id.model.as_deref(), Some("ESP8266EX"));
    assert_eq!(id.serial.as_deref(), Some("5C:CF:7F:44:55:66"));
    assert_eq!(
        id.firmware.as_deref(),
        Some("Tasmota 16.1.0(release-tasmota)")
    );
    assert_eq!(id.extra["ip"], "10.0.4.32");
}

#[tokio::test]
async fn health_shows_what_is_wrong_and_only_what_was_read() {
    let (sim, ep) = relay().await;
    let codes_now = async || {
        let report = TasmotaDriver.health(&ep).await.unwrap();
        codes(&report).join(" ")
    };
    let report = TasmotaDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [""; 0]);
    let metrics: Vec<_> = report
        .metrics
        .iter()
        .map(|m| (m.id.as_str(), m.value))
        .collect();
    assert!(metrics[0].0 == "uptime" && metrics[0].1 >= 172_800.0);
    assert_eq!(metrics[1..], [("heap_free", 24.0), ("wifi_signal", -63.0)]);

    sim.device.with(Board::crash);
    assert_eq!(codes_now().await, "tasmota.reset tasmota.crash");
    // The record stays, but the start is long ago.
    sim.device.with(|b| b.up = 90_000);
    assert_eq!(codes_now().await, "tasmota.crash");
    sim.device.with(|b| {
        b.recover();
        (b.heap, b.signal) = (4, -89);
    });
    assert_eq!(codes_now().await, "tasmota.memory tasmota.wifi");
    sim.device.with(Board::recover);
    assert_eq!(codes_now().await, "");
}

#[tokio::test]
async fn a_board_without_a_password_is_a_finding() {
    let (_sim, ep) = start(Board::pump_relay(None)).await;
    let report = TasmotaDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["tasmota.no_password"]);
    assert_eq!(report.diagnostics[0].severity, Severity::Warning);
}

/// Address, name of the function and level.
fn short(report: &IoReport) -> Vec<(&str, String, Option<f64>)> {
    let points = report.points.iter();
    points
        .map(|p| {
            (
                p.address.as_str(),
                format!("{}{}", p.label, p.function),
                p.value,
            )
        })
        .collect()
}

#[tokio::test]
async fn the_pins_look_the_same_in_every_version() {
    let mut reports = Vec::new();
    for version in ["16.1.0(release-tasmota)", "14.5.0(tasmota)", "13.3.0(lite)"] {
        let mut board = Board::pump_relay(Some(PASSWORD));
        board.version = version.into();
        let (_sim, ep) = start(board).await;
        reports.push(TasmotaDriver.read_io(&ep, &[]).await.unwrap());
    }
    assert_eq!(short(&reports[0]), short(&reports[1]));
    assert_eq!(short(&reports[0]), short(&reports[2]));
    assert_eq!(reports[0].source, IoSource::Firmware);
    assert_eq!(
        short(&reports[0]),
        [
            ("GPIO0", "Button1".into(), Some(1.0)),
            ("GPIO1", String::new(), None),
            // The level of a bus says nothing.
            ("GPIO4", "I2C SDA1".into(), None),
            ("GPIO5", "I2C SCL1".into(), None),
            ("GPIO12", "Relay1".into(), Some(1.0)),
            ("GPIO13", "Led_i1".into(), Some(0.0)),
            ("GPIO14", "Switch1".into(), Some(0.0)),
        ]
    );
}

#[tokio::test]
async fn single_pins_can_be_asked_for() {
    let (sim, ep) = relay().await;
    let report = TasmotaDriver
        .read_io(&ep, &[IoRange::new("GPIO12", 2)])
        .await;
    assert_eq!(
        short(&report.unwrap()),
        [
            ("GPIO12", "Relay1".into(), Some(1.0)),
            ("GPIO13", "Led_i1".into(), Some(0.0))
        ]
    );
    let before = sim.requests();
    let report = TasmotaDriver.read_io(&ep, &[IoRange::new("", 1)]).await;
    assert!(report.is_err() && sim.requests() == before);
}

#[tokio::test]
async fn older_versions_do_not_tell_their_levels() {
    let mut board = Board::pump_relay(Some(PASSWORD));
    board.version = "13.2.0(tasmota)".into();
    let (sim, ep) = start(board).await;
    let error = TasmotaDriver.read_io(&ep, &[]).await.unwrap_err();
    assert!(matches!(error, DriverError::Unsupported(_)));
    // Not even asked: these versions blink their LED about an unknown command.
    assert!(asked(&sim).iter().all(|(cmnd, _)| cmnd == "Status 2"));
}
