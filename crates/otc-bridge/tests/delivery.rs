//! The bridge and the server together, over the encrypted listener.

mod common;

use std::{path::Path, time::Duration};

use common::Server;
use otc_bridge::{Bridge, Client, Config};
use otc_core::bridge::Pairing;
use serde_json::json;

fn write_old(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let old = std::time::SystemTime::now() - Duration::from_secs(3600);
    file.set_modified(old).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_folder_reaches_the_history() {
    let s = Server::start().await;
    let (status, _, _) = s
        .send("POST", "/bridges", json!({ "name": "MUH-PC" }))
        .await;
    assert_eq!(status, 409, "no bridge without an encrypted listener");

    let port = s.open_network().await;
    let (bridge_id, pairing) = s.new_bridge().await;
    assert_eq!(pairing.urls, [format!("https://127.0.0.1:{port}")]);

    let wrong = Pairing {
        fingerprint: "00".repeat(32),
        ..pairing.clone()
    };
    let e = Client::new(&wrong).unwrap().work().await.unwrap_err();
    assert!(e.to_string().contains("another certificate"), "{e}");
    let stranger = Pairing {
        key: "x".into(),
        ..pairing.clone()
    };
    let e = Client::new(&stranger).unwrap().work().await.unwrap_err();
    assert!(e.to_string().contains("pair it again"), "{e}");
    let plain = Pairing {
        urls: vec!["http://127.0.0.1:1".into()],
        ..pairing.clone()
    };
    assert!(Client::new(&plain).is_err());

    let area = s.get("/areas").await[0]["id"].clone();
    let device = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "Pres" });
    let (_, _, device) = s.send("POST", "/devices", device).await;
    let device = device["id"].as_str().unwrap().to_string();
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("Pres hattı");
    std::fs::create_dir(&folder).unwrap();
    write_old(&folder.join("main.scl"), "A := 1;");
    let watch = json!({ "bridge_id": bridge_id, "path": folder, "pattern": "" });
    let (status, _, w) = s
        .send("POST", &format!("/devices/{device}/watches"), watch)
        .await;
    assert_eq!(status, 200, "{w}");

    let mut config = Config {
        server: pairing,
        allowed: vec![],
        tools: vec![],
    };
    let mut bridge = Bridge::new(config.clone()).unwrap();
    assert_eq!(bridge.round().await.unwrap(), 0);
    let state = s.get("/watches").await;
    assert_eq!(
        (&state[0]["state"], &state[0]["detail"]),
        (&json!("error"), &json!("not_allowed"))
    );

    config.allow(home.path()).unwrap();
    let mut bridge = Bridge::new(config).unwrap();
    assert_eq!(bridge.round().await.unwrap(), 1);
    assert_eq!(bridge.round().await.unwrap(), 0);
    let versions = s.get(&format!("/devices/{device}/versions")).await;
    assert_eq!(
        (&versions[0]["number"], &versions[0]["reason"]),
        (&json!(1), &json!("folder"))
    );
    assert!(versions[0]["actor"].as_str().unwrap().contains('@'));
    let detail = s
        .get(&format!(
            "/versions/{}",
            versions[0]["id"].as_str().unwrap()
        ))
        .await;
    assert_eq!(detail["files"][0]["path"], "Pres hattı/main.scl");
    assert_eq!(s.get("/watches").await[0]["state"], "ok");
    assert_eq!(
        s.get("/bridges").await[0]["version"],
        env!("CARGO_PKG_VERSION")
    );

    let (_, _, net) = s
        .send("PUT", "/network", json!({ "enabled": false, "port": port }))
        .await;
    assert_eq!(net["running"], false);
    assert!(bridge.round().await.is_err());
}
