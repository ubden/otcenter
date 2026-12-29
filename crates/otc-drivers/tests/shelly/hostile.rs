//! Broken connections, wrong devices and answers made to do harm.

use std::time::{Duration, Instant};

use otc_core::{Driver, DriverError, Progress};
use otc_drivers::shelly::ShellyDriver;
use otc_sim::{Behavior, shelly::*};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::sleep,
};

use super::plant::*;
use crate::{
    common::endpoint,
    raw::{Speaker, http},
};

#[tokio::test]
async fn a_bad_line_gives_the_right_kind_of_error() {
    for (sim, ep) in [fan().await, lamp().await] {
        sim.set_behavior(Behavior::Silent);
        let started = Instant::now();
        for error in run_all(&ep).await {
            assert_eq!(error, Some(DriverError::Timeout));
        }
        assert!(started.elapsed() < Duration::from_secs(5));
        sim.set_behavior(Behavior::Truncated);
        for error in run_all(&ep).await {
            assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
        }
        // A bad line says nothing about the password.
        sim.set_behavior(Behavior::Normal);
        assert!(ShellyDriver.health(&ep).await.is_ok());
    }
}

#[tokio::test]
async fn another_device_behind_the_address_is_recognised() {
    for bytes in [
        http("200 OK", "<html><title>PLC</title></html>"),
        http("200 OK", "[]"),
        http("200 OK", "null"),
        http("200 OK", "{}"),
        http("200 OK", r#"{"type":"X","mac":"Y"}"#),
        http("200 OK", r#"{"gen":2,"model":5}"#),
        http(
            "200 OK",
            r#"{"gen":-1,"model":"X","mac":"Y","auth_en":true}"#,
        ),
        http("404 Not Found", ""),
        http("302 Found\r\nLocation: http://127.0.0.1:9/", ""),
        b"SSH-2.0-OpenSSH_9.6\r\n".to_vec(),
        b"\x03\x00\x00\x13\x0e\xd0".to_vec(),
        vec![0xff; 5000],
        // Too long, and too deep.
        b"HTTP/1.1 200 OK\r\nContent-Length: 99999999999\r\n\r\n{".to_vec(),
        http("200 OK", &"{\"a\":".repeat(100_000)),
        http("200 OK", &format!("[{}]", "{},".repeat(300_000))),
    ] {
        let other = Speaker::new(&bytes).await;
        let ep = with_account(&endpoint(other.port), "", PASSWORD);
        let mut errors = run_all(&ep).await;
        errors.push(ShellyDriver.identify(&ep).await.err());
        for error in errors {
            assert!(matches!(error, Some(DriverError::Protocol(_))), "{error:?}");
        }
        assert!(!other.heard_text().contains("uthorization"));
    }
}

#[tokio::test]
async fn nonsense_after_a_good_greeting_is_an_error() {
    let many = format!(
        r#"{{"id":1,"result":{{"scripts":[{}]}}}}"#,
        [r#"{"id":1}"#; 33].join(",")
    );
    for (method, body) in [
        ("Shelly.GetStatus", "[]"),
        ("Shelly.GetStatus", r#"{"id":1}"#),
        ("Shelly.GetStatus", r#"{"id":2,"result":{}}"#),
        ("Shelly.GetConfig", r#"{"id":1,"error":{"code":404}}"#),
        (
            "Shelly.GetConfig",
            r#"{"id":1,"error":{"code":-103,"message":"x"}}"#,
        ),
        (
            "Script.List",
            r#"{"id":1,"result":{"scripts":[{"id":"../../x"}]}}"#,
        ),
        ("Script.List", many.as_str()),
        ("Script.GetCode", r#"{"id":1,"result":{"data":5,"left":0}}"#),
    ] {
        let (sim, ep) = fan().await;
        sim.device
            .with(|d| d.raw.insert(method.into(), http("200 OK", body)));
        let errors = run_all(&ep).await;
        let wrong = errors.iter().flatten().count();
        assert!(wrong >= 2, "{method} {body}: {errors:?}");
        for error in errors.iter().flatten() {
            assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
        }
    }
}

/// Smaller devices have no scripts and no schedules.
#[tokio::test]
async fn a_device_without_scripts_is_no_error() {
    let (sim, ep) = fan().await;
    let none = http(
        "200 OK",
        r#"{"id":1,"error":{"code":404,"message":"No handler"}}"#,
    );
    sim.device.with(|d| {
        d.raw.insert("Script.List".into(), none.clone());
        d.raw.insert("Schedule.List".into(), none);
    });
    let c = capture(&ep).await;
    assert_eq!(c.artifacts.len(), 1);
}

#[tokio::test]
async fn strange_values_do_not_become_points() {
    let body = r#"{"id":1,"result":{"switch:0":{"output":"on"},"switch:-1":{"output":true},
        "../x:1":{"output":true},"switch:99999999999":{"output":true},"input:0":7,"sys":[],
        "temperature:1":{"tC":1e999}}}"#;
    let (sim, ep) = fan().await;
    let raw = http("200 OK", &body.replace("1e999", "\"hot\""));
    sim.device
        .with(|d| d.raw.insert("Shelly.GetStatus".into(), raw));
    let report = ShellyDriver.read_io(&ep, &[]).await.unwrap();
    let points: Vec<_> = report
        .points
        .iter()
        .map(|p| (p.address.as_str(), p.value))
        .collect();
    assert_eq!(points, [("switch:0", None), ("temperature:1", None)]);
}

/// The pages of the first generation have no error in JSON, so this is some other device.
#[tokio::test]
async fn an_error_page_is_not_taken_for_values() {
    for status in ["404 Not Found", "500 Internal Server Error"] {
        for page in ["/status", "/settings"] {
            let (sim, ep) = lamp().await;
            let raw = http(status, r#"{"relays":[{"ison":true}]}"#);
            sim.device.with(|d| d.raw.insert(page.into(), raw));
            let error = ShellyDriver.read_io(&ep, &[]).await.unwrap_err();
            assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
        }
    }
}

/// "Not available now" is not "there are none": a backup without them would look complete.
#[tokio::test]
async fn scripts_that_cannot_be_listed_now_are_not_left_out_in_silence() {
    for method in ["Script.List", "Schedule.List"] {
        let (sim, ep) = fan().await;
        let raw = http("500 Oops", r#"{"id":1,"error":{"code":-114}}"#);
        sim.device.with(|d| d.raw.insert(method.into(), raw));
        let result = ShellyDriver.capture(&ep, &Progress::silent()).await;
        assert!(matches!(result, Err(DriverError::Protocol(_))), "{method}");
    }
}

#[tokio::test]
async fn two_scripts_with_one_number_are_refused() {
    let (sim, ep) = fan().await;
    sim.device.with(|d| d.scripts.push(d.scripts[0].clone()));
    let result = ShellyDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(result, Err(DriverError::Protocol(_))));
}

/// One letter at a time would be a quarter of a million questions for each script.
#[tokio::test]
async fn a_script_in_crumbs_is_given_up() {
    let mut device = Device::fan_relay(None);
    device.scripts = (1..=32)
        .map(|id| Script {
            id,
            ..device.scripts[0].clone()
        })
        .collect();
    let crumb = http("200 OK", r#"{"id":1,"result":{"data":"x","left":9}}"#);
    device.raw.insert("Script.GetCode".into(), crumb);
    let (sim, ep) = start(device).await;
    let result = ShellyDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(result, Err(DriverError::Protocol(_))));
    assert!(sim.requests() < 2000, "{}", sim.requests());
}

/// Every answer comes in time, but there is no end to them.
#[tokio::test]
async fn a_backup_as_a_whole_has_a_time_limit() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut ep = endpoint(listener.local_addr().unwrap().port());
    ep.timeout = Duration::from_millis(60);
    let device = tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                while let Ok(n @ 1..) = stream.read(&mut buf).await {
                    let asked = String::from_utf8_lossy(&buf[..n]).into_owned();
                    let body = match asked {
                        a if a.starts_with("GET /shelly") => {
                            r#"{"gen":2,"model":"X","mac":"Y","ver":"1.0.0","auth_en":false}"#
                        }
                        a if a.contains("Script.List") => {
                            r#"{"id":1,"result":{"scripts":[{"id":1}]}}"#
                        }
                        a if a.contains("Script.GetCode") => {
                            sleep(Duration::from_millis(25)).await;
                            r#"{"id":1,"result":{"data":"x","left":9}}"#
                        }
                        _ => r#"{"id":1,"result":{}}"#,
                    };
                    let _ = stream.write_all(&http("200 OK", body)).await;
                }
            });
        }
    });
    let started = Instant::now();
    let result = ShellyDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(result, Err(DriverError::Timeout)));
    assert!(started.elapsed() < Duration::from_secs(12));
    device.abort();
}
