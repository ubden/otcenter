//! Identity, health, points and fingerprint.

use otc_core::{Confidence, Direction, Driver, DriverError, IoRange, IoSource, Severity};
use otc_drivers::esphome::EsphomeDriver;
use otc_sim::esphome::*;

use super::plant::*;

#[tokio::test]
async fn the_board_introduces_itself() {
    for (_sim, ep) in [boiler().await, open_boiler().await] {
        let id = EsphomeDriver.identify(&ep).await.unwrap();
        assert_eq!(id.name.as_deref(), Some("Kazan dairesi"));
        assert_eq!(id.model.as_deref(), Some("esp32dev"));
        assert_eq!(id.vendor.as_deref(), Some("Espressif"));
        assert_eq!(id.serial.as_deref(), Some("24:6F:28:AA:10:20"));
        assert_eq!(id.firmware.as_deref(), Some("ESPHome 2026.12.3"));
        assert_eq!(id.extra["hostname"], "kazan-dairesi");
        assert_eq!(id.extra["project_version"], "1.2");
        assert!(!id.extra.contains_key("area"));
    }
}

#[tokio::test]
async fn a_healthy_board_has_no_findings_and_only_real_values() {
    let (_sim, ep) = boiler().await;
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [""; 0]);
    assert_eq!(report.unjudged, [""; 0]);
    let metrics: Vec<_> = report
        .metrics
        .iter()
        .map(|m| (m.id.as_str(), m.value))
        .collect();
    assert_eq!(metrics.len(), 2, "{metrics:?}");
    assert!(metrics[0].0 == "uptime" && metrics[0].1 >= 90_000.0);
    assert_eq!(metrics[1], ("wifi_signal", -61.0));
}

#[tokio::test]
async fn a_board_without_a_key_is_a_finding() {
    let (_sim, ep) = open_boiler().await;
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["esphome.no_encryption"]);
    assert_eq!(report.diagnostics[0].severity, Severity::Warning);
}

const PROBLEM: &str = "esphome.problem.binary_sensor.seviye_ar_zas_";
const SENSOR_FAILED: &str = "esphome.sensor_failed.sensor.kazan_s_cakl___";

/// A board sends its values one by one after a start; an alarm must not end with the first
/// ones.
#[tokio::test]
async fn what_has_no_value_yet_is_not_over() {
    let (sim, ep) = boiler().await;
    sim.device.with(|b| {
        b.set("Seviye arızası", Value::Never);
        b.set(TEMPERATURE, Value::Missing);
        b.set("Wi-Fi Signal", Value::Never);
        b.set("Reset Reason", Value::Missing);
    });
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["esphome.no_value"]);
    for code in [PROBLEM, SENSOR_FAILED, "esphome.wifi"] {
        assert!(report.leaves_open(code), "{code}");
    }
    // It has run for longer than an hour, so that one is over.
    assert!(!report.leaves_open("esphome.reset"));
    sim.device.with(|b| b.set("Uptime", Value::Missing));
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert!(report.leaves_open("esphome.reset"));
}

#[tokio::test]
async fn faults_come_and_go() {
    let (sim, ep) = boiler().await;
    sim.device.with(Board::fail);
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [PROBLEM, SENSOR_FAILED]);
    assert!(report.diagnostics[0].text.tr.contains("Seviye arızası"));
    assert!(report.diagnostics[1].text.en.contains(TEMPERATURE));

    sim.device.with(|b| {
        b.recover();
        b.brown_out();
        b.set("Wi-Fi Signal", Value::Number(-88.0));
    });
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["esphome.wifi", "esphome.reset"]);
    assert!(report.diagnostics[1].text.en.contains("supply voltage"));

    sim.device.with(Board::recover);
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [""; 0]);
}

#[tokio::test]
async fn an_old_brown_out_is_no_finding_any_more() {
    let (sim, ep) = boiler().await;
    sim.device
        .with(|b| b.set("Reset Reason", Value::Text("brownout".into())));
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [""; 0]);
}

#[tokio::test]
async fn the_points_carry_the_names_of_the_entities() {
    let (_sim, ep) = boiler().await;
    let report = EsphomeDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(report.source, IoSource::Firmware);
    let short: Vec<_> = report
        .points
        .iter()
        .map(|p| (p.address.as_str(), p.value, p.unit.as_str()))
        .collect();
    assert_eq!(
        short[..7],
        [
            ("sensor.kazan_s_cakl___", Some(61.4), "°C"),
            ("binary_sensor.kap_", Some(0.0), ""),
            ("binary_sensor.seviye_ar_zas_", Some(0.0), ""),
            ("switch.pompa", Some(1.0), ""),
            ("light.uyar__lambas_", Some(0.0), ""),
            ("cover.damper", Some(35.0), "%"),
            ("number.hedef_s_cakl_k", Some(60.0), "°C"),
        ]
    );
    // The button can only be pressed, so it is no point.
    assert_eq!(short.len(), 10);
    let temperature = &report.points[0];
    assert!(temperature.analog && temperature.direction == Direction::Input);
    assert_eq!(temperature.label, TEMPERATURE);
    let pump = &report.points[3];
    assert!(!pump.analog && pump.direction == Direction::Output);
    let reason = report.points.last().unwrap();
    assert_eq!(
        (reason.address.as_str(), reason.value),
        ("text_sensor.reset_reason", None)
    );
}

#[tokio::test]
async fn a_point_without_a_value_is_silent_and_never_zero() {
    let (sim, ep) = boiler().await;
    sim.device.with(|b| {
        b.set(TEMPERATURE, Value::Number(f32::NAN));
        b.set("Kapı", Value::Missing);
        b.set(PUMP, Value::Never);
    });
    let report = EsphomeDriver.read_io(&ep, &[]).await.unwrap();
    for i in [0, 1, 3] {
        assert_eq!(report.points[i].value, None, "{:?}", report.points[i]);
    }
    let report = EsphomeDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [SENSOR_FAILED, "esphome.no_value"]);
    assert!(report.diagnostics[1].text.en.contains("Kapı, Pompa"));
}

#[tokio::test]
async fn single_points_can_be_asked_for() {
    let (sim, ep) = boiler().await;
    let of = async |start: &str, count| {
        let report = EsphomeDriver
            .read_io(&ep, &[IoRange::new(start, count)])
            .await;
        report.map(|r| r.points.into_iter().map(|p| p.address).collect::<Vec<_>>())
    };
    assert_eq!(of("switch.pompa", 1).await.unwrap(), ["switch.pompa"]);
    assert!(of("GPIO4", 1).await.unwrap().is_empty());
    let before = sim.requests();
    assert!(of("switch.pompa", 2).await.is_err());
    assert_eq!(sim.requests(), before);
}

#[tokio::test]
async fn equal_names_and_older_versions_are_understood() {
    let mut board = Board::boiler_room(Some(KEY));
    board.sends_object_id = true;
    board.version = "2025.12.4".into();
    let mut second = Entity::new(What::Switch, PUMP, Value::On(false));
    second.device = 7;
    board.entities.push(second);
    board
        .entities
        .push(Entity::new(What::Lock, "Pano", Value::Number(1.0)));
    let (_sim, ep) = start(board).await;
    let report = EsphomeDriver.read_io(&ep, &[]).await.unwrap();
    let find = |a: &str| report.points.iter().find(|p| p.address == a).unwrap();
    assert_eq!(find("switch.pompa").value, Some(1.0));
    assert_eq!(find("switch.pompa_2").value, Some(0.0));
    assert_eq!(find("lock.pano").value, None);
}

#[tokio::test]
async fn very_old_versions_are_named_as_the_reason() {
    let (sim, ep) = open_boiler().await;
    sim.device
        .with(|b| (b.trouble, b.version) = (Trouble::OldVersion, "2025.7.5".into()));
    assert!(EsphomeDriver.identify(&ep).await.is_ok());
    let error = EsphomeDriver.health(&ep).await.unwrap_err();
    let DriverError::Unsupported(words) = error else {
        panic!("{error:?}");
    };
    assert!(words.contains("2025.8"));
    // A newer board that hangs up has another reason, and an update would not help.
    for version in ["2025.8.0", "2026.12.3", "", "dev"] {
        sim.device.with(|b| b.version = version.into());
        let error = EsphomeDriver.health(&ep).await.unwrap_err();
        assert!(matches!(error, DriverError::Unreachable(_)), "{error:?}");
    }
}

#[tokio::test]
async fn a_new_build_changes_the_fingerprint_and_a_moving_value_does_not() {
    let (sim, ep) = boiler().await;
    let first = EsphomeDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(first.confidence, Confidence::Hint);
    sim.device.with(|b| {
        b.moving = true;
        b.fail();
    });
    assert_eq!(
        EsphomeDriver.fingerprint(&ep).await.unwrap().value,
        first.value
    );
    sim.device.with(|b| b.install("2026-12-29 08:00:00 +0300"));
    let second = EsphomeDriver.fingerprint(&ep).await.unwrap();
    assert_ne!(second.value, first.value);
    assert_eq!(second.parts["built"], "2026-12-29 08:00:00 +0300");
    sim.device.with(|b| b.install(""));
    let error = EsphomeDriver.fingerprint(&ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Unsupported(_)));
}
