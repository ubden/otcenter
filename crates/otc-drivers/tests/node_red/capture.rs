//! Identity, revision and backup.

use otc_core::{ArtifactClass, Capture, Confidence, Driver, Progress};
use otc_drivers::node_red::NodeRedDriver;
use otc_sim::node_red::*;
use serde_json::{Value, json};

use super::plant::*;

fn file(capture: &Capture, path: &str) -> String {
    let found = capture.artifacts.iter().find(|a| a.path == path);
    String::from_utf8(found.unwrap().bytes.clone()).unwrap()
}

#[tokio::test]
async fn the_runtime_tells_who_it_is() {
    let (sim, ep) = line().await;
    sim.device
        .with(|r| r.project = Some("Dolum\u{202e} hattı".into()));
    let identity = NodeRedDriver.identify(&ep).await.unwrap();
    assert_eq!(identity.model.as_deref(), Some("Node-RED"));
    assert_eq!(identity.firmware.as_deref(), Some("5.0.12"));
    assert_eq!(identity.name.as_deref(), Some("Dolum hattı"));
    assert_eq!(identity.extra["nodejs"], "v24.24.0");
    assert_eq!(identity.extra["os"], "Linux 6.12.47 arm64");
    assert_eq!(identity.serial, None);
}

#[tokio::test]
async fn the_revision_moves_with_the_program_and_is_only_a_hint() {
    let (sim, ep) = line().await;
    let first = NodeRedDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(first.confidence, Confidence::Hint);
    assert!(first.method.contains("password does not change it"));
    assert_eq!(NodeRedDriver.fingerprint(&ep).await.unwrap(), first);
    sim.device
        .with(|r| r.edit("d100000000000003", "func", "return null;"));
    assert_ne!(NodeRedDriver.fingerprint(&ep).await.unwrap(), first);
}

#[tokio::test]
async fn a_backup_holds_flows_and_modules_and_names_its_gaps() {
    let (sim, ep) = line().await;
    sim.device.with(|r| {
        let theme = ("theme-dark".into(), "1.2.0".into(), "dark".into());
        r.plugins.push(theme);
    });
    let capture = NodeRedDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    assert_eq!(
        capture.included,
        [ArtifactClass::SourceExport, ArtifactClass::Configuration]
    );
    let flows: Value = serde_json::from_str(&file(&capture, "flows.json")).unwrap();
    assert_eq!(flows, Value::from(sim.device.with(|r| r.flows.clone())));
    // How otc-formats recognises this file.
    let modules = file(&capture, "modules.json");
    assert!(modules.starts_with("{\n  \"format\": \"node-red-modules\""));
    let modules: Value = serde_json::from_str(&modules).unwrap();
    let names: Vec<_> = modules["modules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| format!("{} {}", m["name"], m["version"]).replace('"', ""))
        .collect();
    assert_eq!(
        names,
        [
            "node-red 5.0.12",
            "node-red-dashboard 3.6.6",
            "theme-dark 1.2.0"
        ]
    );
    assert!(!capture.restorable);
    assert_eq!(capture.missing.len(), 3);
    assert!(capture.missing[0].en.contains("Passwords"));

    // The same program gives the same bytes.
    let again = NodeRedDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    assert_eq!(file(&again, "flows.json"), file(&capture, "flows.json"));
    assert_eq!(file(&again, "modules.json"), file(&capture, "modules.json"));
}

#[tokio::test]
async fn passwords_do_not_get_into_the_backup() {
    let (sim, ep) = line().await;
    sim.device.with(|r| {
        r.edit(
            "c100000000000001",
            "credentials",
            json!({"user": "sizan-1", "password": "sizan-2"}),
        );
        r.edit(
            "d100000000000001",
            "env",
            json!([{"name": "KEY", "type": "cred", "value": "sizan-3"}]),
        );
    });
    let capture = NodeRedDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    for artifact in &capture.artifacts {
        let content = String::from_utf8_lossy(&artifact.bytes);
        assert!(!content.contains("sizan") && !content.contains(PASSWORD));
    }
    assert!(!format!("{:?}", capture.missing).contains("sizan"));
}

#[tokio::test]
async fn a_typed_in_password_is_pointed_out_but_not_repeated() {
    let (sim, ep) = line().await;
    sim.device.with(|r| {
        r.edit(
            "d100000000000003",
            "func",
            "const password = \"acik-yazi\";\nreturn msg;",
        );
    });
    let capture = NodeRedDriver
        .capture(&ep, &Progress::silent())
        .await
        .unwrap();
    let warning = capture.missing.last().unwrap();
    assert!(warning.tr.contains("function \"sınır\""), "{warning:?}");
    assert!(!format!("{:?}", capture.missing).contains("acik-yazi"));
}

#[tokio::test]
async fn the_editor_can_live_under_another_path() {
    let (sim, ep) = line().await;
    sim.device.with(|r| r.root = "/red/admin".into());
    let wrong = NodeRedDriver.identify(&ep).await.unwrap_err();
    assert!(wrong.to_string().contains("option root"), "{wrong}");
    let ep = ep.with_option("root", "/red/admin/");
    assert!(NodeRedDriver.identify(&ep).await.is_ok());
}

#[tokio::test]
async fn an_older_runtime_is_read_the_same_way() {
    let (sim, ep) = line().await;
    sim.device.with(|r| {
        r.version = "4.1.17".into();
        r.limit = Limit::Old;
    });
    let identity = NodeRedDriver.identify(&ep).await.unwrap();
    assert_eq!(identity.firmware.as_deref(), Some("4.1.17"));
    assert!(NodeRedDriver.health(&ep).await.is_ok());
    // Plugins came with version 1.3.
    let unknown = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n";
    sim.device
        .with(|r| r.raw.insert("GET /plugins".into(), unknown.into()));
    let capture = NodeRedDriver.capture(&ep, &Progress::silent()).await;
    assert!(file(&capture.unwrap(), "modules.json").contains("node-red-dashboard"));
}
