//! A device that goes away, or gets another account, leaves no open session behind.

mod common;

use std::time::Duration;

use common::Server;
use otc_sim::{
    Sim,
    node_red::{NodeRed, Runtime},
};
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};

const USER: &str = "izleme";
const PASSWORD: &str = "parola-akis";

async fn tokens(sim: &Sim<NodeRed>, wanted: usize) {
    let reached = async {
        while sim.device.with(|r| r.live_tokens()) != wanted {
            sleep(Duration::from_millis(30)).await;
        }
    };
    let reached = timeout(Duration::from_secs(10), reached).await;
    let now = sim.device.with(|r| r.live_tokens());
    assert!(reached.is_ok(), "{now} sessions, not {wanted}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_changed_or_removed_device_is_signed_out() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let line = NodeRed::new(Runtime::filling_line(USER, PASSWORD));
    let sim = Sim::tcp(([127, 0, 0, 1], 0), line).await.unwrap();
    let areas = s.get("/areas").await.body;
    let input = json!({
        "area_id": areas[0]["id"], "name": "Akışlar", "model_id": "openjs.node-red.runtime",
        "asset_tag": "", "note": "", "driver": "node-red", "host": "127.0.0.1",
        "port": sim.addr.port(), "username": USER, "options": {}, "poll_seconds": 3600,
    });
    let device = s.send("POST", "/devices", input.clone()).await;
    assert!(device.status < 300, "{}", device.body);
    let path = format!("/devices/{}", device.body["id"].as_str().unwrap());
    let password = format!("{path}/password");
    let check = async || s.send("POST", &format!("{path}/check"), Value::Null).await;

    s.send("PUT", &password, json!({ "password": PASSWORD }))
        .await;
    let r = check().await;
    assert_eq!(r.body["condition"], "ok", "{}", r.body);
    tokens(&sim, 1).await;

    // Another name changes nothing about the way to the device.
    let mut renamed = input.clone();
    renamed["name"] = json!("Dolum akışları");
    let r = s.send("PUT", &path, renamed.clone()).await;
    assert_eq!(r.status, 200, "{}", r.body);
    sleep(Duration::from_millis(400)).await;
    tokens(&sim, 1).await;

    renamed["username"] = json!("baska");
    s.send("PUT", &path, renamed).await;
    tokens(&sim, 0).await;

    s.send("PUT", &path, input).await;
    check().await;
    tokens(&sim, 1).await;
    let r = s.send("DELETE", &path, Value::Null).await;
    assert_eq!(r.status, 204, "{}", r.body);
    tokens(&sim, 0).await;
}
