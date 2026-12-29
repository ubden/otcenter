//! The driver only asks.

use otc_core::{Driver, DriverError, Evidence, Function};
use otc_drivers::tasmota::{QUESTIONS, Question, TasmotaDriver, send};
use otc_sim::tasmota_http::*;

use super::plant::*;
use crate::raw::get;

#[tokio::test]
async fn every_other_command_is_blocked_before_it_leaves() {
    let (sim, ep) = relay().await;
    for text in [
        "",
        " ",
        "Status",
        "Status 1",
        "Status 5",
        "Status 00",
        "status 0",
        "Status 0 ",
        " Status 0",
        "Status 0;Power 1",
        "Backlog Status 0;Power 1",
        "Status 0\nPower 1",
        "Status 0&cmnd=Power",
        "Power",
        "Power 1",
        "Power1 ON",
        "Power TOGGLE",
        "Dimmer 50",
        "PulseTime 1",
        "ShutterOpen",
        "GPIO0",
        "GPIO12 224",
        "GPIO 1",
        "GPIO 255",
        "GPIOs",
        "GPIORead 1",
        "Gpio",
        "Template",
        "Template {}",
        "Module 1",
        "Restart 1",
        "Restart 99",
        "Reset 1",
        "Upgrade 1",
        "Upload 1",
        "OtaUrl http://10.0.0.1/x.bin",
        "WebPassword",
        "WebPassword x",
        "Password1 x",
        "SSId1 x",
        "MqttHost x",
        "SetOption128 1",
        "Webserver 1",
        "Rule1 on",
        "RuleTimer1 5",
        "Event x",
        "Br",
        "UfsDelete x",
        "SerialSend 1",
        "I2CWrite",
        "Sensor53 r",
    ] {
        let sent = send(&ep, Question::Text(text)).await;
        assert!(matches!(sent, Err(DriverError::Blocked(_))), "{text}");
    }
    let error = send(&ep, Question::Text(&"x".repeat(5000)))
        .await
        .unwrap_err();
    assert!(error.to_string().len() < 200);
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn a_full_run_sends_only_questions() {
    for version in [
        "16.1.0(release-tasmota)",
        "14.5.0(tasmota)",
        "13.3.0",
        "12.0.2(sensors)",
    ] {
        for hardware in ["ESP8266EX", "ESP32-C3 v0.4"] {
            for password in [None, Some(PASSWORD)] {
                let mut board = Board::pump_relay(password);
                (board.version, board.hardware) = (version.into(), hardware);
                let (sim, ep) = start(board).await;
                let errors = run_all(&ep).await;
                assert_eq!((&errors[0], &errors[1]), (&None, &None), "{version}");
                for s in sim.device.seen() {
                    let cmnd = s.query["cmnd"].as_str();
                    assert!(QUESTIONS.contains(&cmnd) || cmnd == "GPIO 255", "{cmnd}");
                    assert_eq!((s.method.as_str(), s.path.as_str()), ("GET", "/cm"));
                    assert!(s.query.keys().eq(["cmnd"]) && s.body.is_empty());
                }
                let obeyed = sim.device.with(|b| b.obeyed.clone());
                assert!(obeyed.is_empty(), "{version} {hardware}: {obeyed:?}");
            }
        }
    }
}

/// Between 14.4 and 14.6 an ESP32 takes this question for an order.
#[tokio::test]
async fn gpio_255_would_change_the_pins_of_some_boards_and_is_not_sent_to_them() {
    let mut board = Board::pump_relay(None);
    (board.version, board.hardware) = ("14.5.0(tasmota32)".into(), "ESP32-D0WD-V3 v3.1");
    let (sim, ep) = start(board).await;
    let report = TasmotaDriver.read_io(&ep, &[]).await.unwrap();
    let asked: Vec<String> = asked(&sim).into_iter().map(|(cmnd, _)| cmnd).collect();
    assert_eq!(asked, ["Status 2", "GPIO", "GPIORead"]);
    // This list leaves out what the template has fixed, and the driver does not guess.
    let of = |a: &str| report.points.iter().find(|p| p.address == a).unwrap();
    assert_eq!((of("GPIO14").value, of("GPIO12").value), (Some(0.0), None));

    get(sim.addr.port(), "/cm?cmnd=GPIO%20255").await;
    assert_eq!(sim.device.with(|b| b.obeyed.clone()), ["GPIO 255"]);
}

#[tokio::test]
async fn the_virtual_board_notices_orders() {
    let (sim, _) = start(Board::pump_relay(None)).await;
    get(sim.addr.port(), "/cm?cmnd=Power%20TOGGLE").await;
    assert_eq!(sim.device.with(|b| b.obeyed.clone()), ["Power TOGGLE"]);
}

#[test]
fn nothing_is_claimed_beyond_the_simulator() {
    let info = TasmotaDriver.info();
    assert_eq!((info.id.as_str(), info.default_port), ("tasmota", 80));
    let functions: Vec<_> = info.capabilities.iter().map(|c| c.function).collect();
    assert_eq!(
        functions,
        [Function::Identify, Function::Health, Function::Io]
    );
    assert!(
        info.capabilities
            .iter()
            .all(|c| c.evidence == Evidence::Simulated)
    );
    // Whoever enters the password has to know how it travels.
    let note = &info.capabilities[0].note;
    assert!(note.tr.contains("şifresiz") && note.en.contains("unencrypted"));
}
