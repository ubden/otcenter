//! Settings, scripts and schedules, and the fingerprint made from them.

use otc_core::{ArtifactClass, Confidence, Driver, DriverError, Progress};
use otc_drivers::shelly::ShellyDriver;
use otc_sim::shelly::*;

use super::plant::*;

fn script(id: u32, code: &str) -> Script {
    Script {
        id,
        name: format!("s{id}"),
        enable: false,
        running: false,
        code: code.into(),
    }
}

#[tokio::test]
async fn the_second_generation_gives_settings_scripts_and_schedules() {
    let (sim, ep) = fan().await;
    // Letters of two to four bytes, so that pieces of 1024 bytes end in the middle of them.
    let long = "// ğ€😀 sıcaklık \"x\\n\"\n\t".repeat(300);
    sim.device.with(|d| d.scripts.push(script(2, &long)));
    let c = capture(&ep).await;
    let paths: Vec<_> = c.artifacts.iter().map(|a| a.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "config.json",
            "schedules.json",
            "scripts.json",
            "scripts/1.js",
            "scripts/2.js"
        ]
    );
    assert_eq!(c.artifacts[4].bytes, long.as_bytes());
    let first = sim.device.with(|d| d.scripts[0].code.clone());
    assert_eq!(c.artifacts[3].bytes, first.as_bytes());
    assert_eq!(
        c.included,
        [ArtifactClass::SourceExport, ArtifactClass::Configuration]
    );
    assert!(!c.restorable);
    assert_eq!(c.missing.len(), 2);
    let config = String::from_utf8_lossy(&c.artifacts[0].bytes);
    assert!(config.contains("\"power_limit\": 2800"), "{config}");
}

#[tokio::test]
async fn the_first_generation_gives_settings_without_secrets_and_state() {
    let (_sim, ep) = lamp().await;
    let c = capture(&ep).await;
    assert_eq!(c.artifacts.len(), 1);
    assert_eq!(c.artifacts[0].path, "settings.json");
    let text = String::from_utf8_lossy(&c.artifacts[0].bytes);
    assert!(text.contains("\"max_power\": 3500") && text.contains("Fabrika-IoT"));
    for word in ["ap-geheim", "481216", "gizli", "unixtime", "ison"] {
        assert!(!text.contains(word), "{word}: {text}");
    }
}

#[tokio::test]
async fn a_script_with_a_password_is_left_out_and_named() {
    let (sim, ep) = fan().await;
    let code = "let c = { user: \"x\", password: \"kazan-77-daire\" };";
    sim.device.with(|d| d.scripts.push(script(4, code)));
    let c = capture(&ep).await;
    assert!(c.artifacts.iter().all(|a| a.path != "scripts/4.js"));
    let named = c.missing.last().unwrap();
    assert!(named.tr.contains("scripts/4.js") && named.en.contains("scripts/4.js"));
    assert!(!format!("{c:?}").contains("kazan-77"));

    // A change in it is noticed all the same.
    let first = ShellyDriver.fingerprint(&ep).await.unwrap();
    assert!(!format!("{first:?}").contains("kazan-77"));
    sim.device.with(|d| d.scripts[1].code += " // 2");
    let second = ShellyDriver.fingerprint(&ep).await.unwrap();
    assert_ne!(second.value, first.value);
}

#[tokio::test]
async fn the_fingerprint_follows_the_program_and_not_the_values() {
    for (sim, ep) in [fan().await, lamp().await] {
        let first = ShellyDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(first.confidence, Confidence::Hint);
        sim.device.with(|d| {
            (d.moving, d.signal, d.power) = (true, -70, 12.0);
            d.scripts.iter_mut().for_each(|s| s.running = false);
        });
        let same = ShellyDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(same.value, first.value);
        // Another setting, and another firmware.
        sim.device.with(|d| d.mqtt = true);
        let second = ShellyDriver.fingerprint(&ep).await.unwrap();
        assert_ne!(second.value, first.value);
        sim.device.with(|d| d.firmware += "-b");
        let third = ShellyDriver.fingerprint(&ep).await.unwrap();
        assert_ne!(third.value, second.value);
    }
    let (sim, ep) = fan().await;
    let first = ShellyDriver.fingerprint(&ep).await.unwrap();
    sim.device.with(|d| d.scripts[0].code += "// 36");
    let second = ShellyDriver.fingerprint(&ep).await.unwrap();
    assert_ne!(second.parts["scripts/1.js"], first.parts["scripts/1.js"]);
    assert_eq!(second.parts["config.json"], first.parts["config.json"]);
}

#[tokio::test]
async fn a_script_without_an_end_is_given_up() {
    let (sim, ep) = fan().await;
    sim.device.with(|d| {
        d.trouble = Trouble::EndlessScript;
        d.raw.insert("Script.GetCode".into(), endless());
    });
    let error = ShellyDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(error, Err(DriverError::Protocol(_))), "{error:?}");
    // It says that something is left and gives nothing.
    sim.device
        .with(|d| d.raw.insert("Script.GetCode".into(), nothing()));
    let error = ShellyDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(error, Err(DriverError::Protocol(_))), "{error:?}");
}

/// 100 KB at a time, and always more to come.
fn endless() -> Vec<u8> {
    let data = "x".repeat(100_000);
    let body = format!(r#"{{"id":1,"result":{{"data":"{data}","left":9}}}}"#);
    crate::raw::http("200 OK", &body)
}

fn nothing() -> Vec<u8> {
    crate::raw::http("200 OK", r#"{"id":1,"result":{"data":"","left":9}}"#)
}
