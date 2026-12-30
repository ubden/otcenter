//! Identity, health and points.

use otc_core::{Direction, Driver, IoRange, IoReport, IoSource, Severity};
use otc_drivers::shelly::ShellyDriver;
use otc_sim::shelly::*;

use super::plant::*;

#[tokio::test]
async fn both_generations_introduce_themselves() {
    let (_sim, ep) = fan().await;
    let id = ShellyDriver.identify(&ep).await.unwrap();
    assert_eq!(id.name.as_deref(), Some("Pano fanı"));
    assert_eq!(id.model.as_deref(), Some("SNSW-001P16EU"));
    assert_eq!(id.serial.as_deref(), Some("441793A1B2C4"));
    assert_eq!(id.firmware.as_deref(), Some("1.7.5"));
    assert_eq!(
        (&*id.extra["generation"], &*id.extra["application"]),
        ("2", "Plus1PM")
    );

    let (_sim, ep) = lamp().await;
    let id = ShellyDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("SHSW-PM"));
    assert_eq!(
        id.firmware.as_deref(),
        Some("20230913-114010/v1.14.0-gcb84623")
    );
    assert_eq!(id.extra["generation"], "1");
    assert_eq!(id.name, None);
}

#[tokio::test]
async fn a_healthy_device_has_no_findings_and_only_real_values() {
    for ((_sim, ep), free) in [(fan().await, 138.0), (lamp().await, 37.5)] {
        let report = ShellyDriver.health(&ep).await.unwrap();
        assert_eq!(codes(&report), [""; 0]);
        assert_eq!(report.unjudged, [""; 0]);
        let metrics: Vec<_> = report
            .metrics
            .iter()
            .map(|m| (m.id.as_str(), m.value))
            .collect();
        assert!(metrics[0].0 == "uptime" && metrics[0].1 >= 7200.0);
        assert_eq!(
            metrics[1..],
            [
                ("heap_free", free),
                ("wifi_signal", -57.0),
                ("temperature", 48.3)
            ]
        );
    }
}

#[tokio::test]
async fn faults_come_and_go() {
    for ((sim, ep), hot, load) in [
        (
            fan().await,
            "shelly.overtemp.switch:0",
            "shelly.overpower.switch:0",
        ),
        (lamp().await, "shelly.overtemp", "shelly.overpower.relay:0"),
    ] {
        sim.device.with(Device::overheat);
        let report = ShellyDriver.health(&ep).await.unwrap();
        assert_eq!(codes(&report), [hot]);
        assert_eq!(report.diagnostics[0].severity, Severity::Fault);
        sim.device.with(|d| d.errors = vec!["overpower".into()]);
        let report = ShellyDriver.health(&ep).await.unwrap();
        assert_eq!(codes(&report), [load]);
        sim.device.with(Device::recover);
        let report = ShellyDriver.health(&ep).await.unwrap();
        assert_eq!(codes(&report), [""; 0]);
    }
}

#[tokio::test]
async fn open_doors_are_findings() {
    for device in [Device::fan_relay, Device::old_lamp] {
        let (_sim, ep) = start(device(None)).await;
        let report = ShellyDriver.health(&ep).await.unwrap();
        assert_eq!(codes(&report), ["shelly.no_password"]);
    }
    let (sim, ep) = fan().await;
    sim.device.with(|d| d.mqtt = true);
    let report = ShellyDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["shelly.mqtt_control"]);
    assert!(report.diagnostics[0].text.tr.contains("enable_control"));
    sim.device
        .with(|d| (d.mqtt_control, d.mqtt_connected) = (false, false));
    let report = ShellyDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["shelly.mqtt_lost"]);
}

#[tokio::test]
async fn smaller_things_are_mentioned() {
    let change = |d: &mut Device| {
        (d.signal, d.update, d.restart_required) = (-86, Some("1.8.0"), true);
    };
    let (sim, ep) = fan().await;
    sim.device.with(change);
    let report = ShellyDriver.health(&ep).await.unwrap();
    assert_eq!(
        codes(&report),
        ["shelly.wifi", "shelly.restart", "shelly.update"]
    );
    assert!(report.diagnostics[2].text.en.contains("1.8.0"));
    let (sim, ep) = lamp().await;
    sim.device.with(change);
    let report = ShellyDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["shelly.wifi", "shelly.update"]);
}

fn short(report: &IoReport) -> Vec<(&str, &str, Option<f64>, &str)> {
    let points = report.points.iter();
    points
        .map(|p| {
            (
                p.address.as_str(),
                p.label.as_str(),
                p.value,
                p.unit.as_str(),
            )
        })
        .collect()
}

#[tokio::test]
async fn outputs_inputs_and_values_of_the_second_generation() {
    let (sim, ep) = fan().await;
    let report = ShellyDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(report.source, IoSource::Firmware);
    assert_eq!(
        short(&report),
        [
            ("input:0", "", Some(0.0), ""),
            ("switch:0", "Fan", Some(1.0), ""),
            ("switch:0.apower", "Fan", Some(41.7), "W"),
            ("temperature:100", "Pano içi", Some(31.6), "°C"),
        ]
    );
    assert_eq!(report.points[1].direction, Direction::Output);
    sim.device.with(|d| (d.input, d.output) = (None, false));
    let report = ShellyDriver.read_io(&ep, &[]).await.unwrap();
    let values: Vec<_> = report.points.iter().map(|p| p.value).collect();
    assert_eq!(values, [None, Some(0.0), Some(0.0), Some(31.6)]);
}

#[tokio::test]
async fn outputs_and_inputs_of_the_first_generation() {
    let (_sim, ep) = lamp().await;
    let report = ShellyDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(
        short(&report),
        [
            ("relay:0", "Lamba", Some(1.0), ""),
            ("input:0", "", Some(0.0), "")
        ]
    );
}

#[tokio::test]
async fn single_points_can_be_asked_for() {
    let (sim, ep) = fan().await;
    let report = ShellyDriver
        .read_io(&ep, &[IoRange::new("switch:0", 1)])
        .await;
    assert_eq!(
        short(&report.unwrap()),
        [("switch:0", "Fan", Some(1.0), "")]
    );
    let before = sim.requests();
    let report = ShellyDriver
        .read_io(&ep, &[IoRange::new("switch:0", 0)])
        .await;
    assert!(report.is_err() && sim.requests() == before);
}
