//! The settings file for the program of a board, as the server hands it out.

use otc_sim::mqtt::NodeState;
use serde_json::{Value, json};

use crate::{
    common::{Reply, Server},
    plant::*,
};

const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../boards/otcenter-node/extras/test/from_server/usual.h"
);

fn text(r: &Reply) -> String {
    assert_eq!(r.status, 200, "{}", r.body);
    String::from_utf8(r.bytes.clone()).unwrap()
}

fn value<'a>(file: &'a str, name: &str) -> &'a str {
    let head = format!("#define {name} ");
    let found = file.lines().find_map(|l| l.strip_prefix(&head));
    found.unwrap_or_else(|| panic!("{name} is missing"))
}

/// Adds a board that nobody can reach: 192.0.2.0/24 is for examples only.
async fn add(server: &Server, change: Value) -> String {
    let area = server.get("/areas").await.body[0]["id"].clone();
    let mut device = json!({
        "area_id": area, "model_id": "espressif.esp32-s3.devkitc-1",
        "name": "Dolum \"kartı\" \\ ??/ */\n#error",
        "driver": "otc-node", "host": "192.0.2.5", "poll_seconds": 3600,
        "username": "otcenter",
        "options": { "device": BOARD, "tls": "on", "tls_sha256": "5C:".repeat(31) + "5C" },
    });
    let change = change.as_object().unwrap().clone();
    device.as_object_mut().unwrap().extend(change);
    let added = server.send("POST", "/devices", device).await;
    assert_eq!(added.status, 200, "{}", added.body);
    added.body["id"].as_str().unwrap().into()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_settings_file_fits_to_one_device_and_holds_no_password() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let s = &p.server;
    let id = add(s, json!({})).await;
    let password = json!({ "password": "gizli-parola-7" });
    let path = format!("/devices/{id}/password");
    assert_eq!(s.send("PUT", &path, password).await.status, 200);

    let path = format!("/devices/{id}/load/settings");
    let reply = s.get(&path).await;
    let file = text(&reply);
    assert!(reply.head.contains("text/plain; charset=utf-8"));
    assert!(reply.head.contains("cache-control: no-store"));
    assert!(reply.head.contains("otcenter_config.h"));
    assert!(!file.contains("gizli-parola-7") && !file.contains("PRIVATE KEY"));

    // The key and the certificate of a server are different every time.
    let trust = s.get("/load/trust").await.body;
    let (key, certificate) = (trust["key"].as_str(), trust["certificate"].as_str());
    let steady = file
        .replace(key.unwrap(), &format!("04{}", "a1".repeat(64)))
        .replace(certificate.unwrap(), &"b2".repeat(32));
    assert_ne!(steady, file);
    if std::env::var_os("OTC_WRITE_SAMPLES").is_some() {
        std::fs::write(SAMPLE, &steady).unwrap();
    }
    // Set OTC_WRITE_SAMPLES to write it anew, then run the C++ tests of the library.
    assert_eq!(std::fs::read_to_string(SAMPLE).unwrap(), steady);

    // The board of the plant is reached without encryption, through a broker on this computer.
    let plain = text(&s.get(&format!("/devices/{}/load/settings", p.id)).await);
    assert_eq!(value(&plain, "OTC_BROKER_CERTIFICATE"), "nullptr");
    let port = p.broker.addr.port().to_string();
    assert_eq!(value(&plain, "OTC_BROKER_PORT"), port);
    assert!(!value(&plain, "OTC_BROKER").contains("127."), "{plain}");

    let asked = text(&s.get(&format!("{path}?time_server=ntp.fabrika.lan")).await);
    assert_eq!(value(&asked, "OTC_TIME_SERVER"), "\"ntp.fabrika.lan\"");
    let wrong = s.get(&format!("{path}?time_server=a%22b")).await;
    assert_eq!(
        (wrong.status, &wrong.body["code"]),
        (422, &json!("invalid_time_server"))
    );

    // Without network access a board could not fetch a program anyway.
    p.network(false).await;
    let closed = text(&s.get(&path).await);
    assert_eq!(value(&closed, "OTC_LOAD_KEY"), "\"\"");
    assert_eq!(value(&closed, "OTC_LOAD_CERTIFICATE"), "\"\"");
    assert_eq!(p.audit().await, ["load.settings"; 4]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_boards_with_our_library_have_a_settings_file() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let refused = async |change: Value| {
        let id = add(&s, change).await;
        s.get(&format!("/devices/{id}/load/settings")).await
    };
    let other = refused(json!({ "driver": "tasmota-mqtt" })).await;
    assert_eq!(
        (other.status, &other.body["code"]),
        (409, &json!("load_unsupported"))
    );
    let nowhere = refused(json!({ "host": "" })).await;
    assert_eq!(
        (nowhere.status, &nowhere.body["code"]),
        (409, &json!("not_monitored"))
    );
    let named = refused(json!({ "options": { "device": "Dolum 1" } })).await;
    assert_eq!(named.body["code"], "device_precondition", "{}", named.body);
    assert_eq!(s.get("/devices/none/load/settings").await.status, 404);
}
