//! The virtual plant shows a load, a refusal and a return without any hardware.

use serde_json::{Value, json};

use crate::{
    common::{Server, no_cards},
    plant::{NEW, find},
};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_demo_plant_can_be_loaded() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    let named = |v: &Value| {
        let mut devices = v.as_array().unwrap().iter();
        devices.find(|d| d["name"] == "Dolum ölçüm kartı").cloned()
    };
    let board = named(&s.get("/devices").await.body).unwrap();
    let base = format!("/devices/{}", board["id"].as_str().unwrap());
    let running = format!("{base}/running");
    s.wait(&running, |r| r["number"] == 1).await;
    let versions = s.get(&format!("{base}/versions")).await.body;
    let next = versions.as_array().unwrap().iter();
    let next = next.clone().find(|v| v["number"] == 2).unwrap()["id"].clone();
    let look = format!("{base}/load?version={}", next.as_str().unwrap());
    // Nobody has to open the server to the network for a board that is not real.
    s.wait(&look, |l| l["doubts"] == json!([])).await;
    let network = s.get("/network").await.body;
    assert_eq!(network["access"]["enabled"], false, "{network}");

    let act = async |action: &str| {
        let path = format!("/demo/{}", board["host"].as_str().unwrap());
        assert_eq!(s.send("POST", &path, json!(action)).await.status, 204);
    };
    let load = async || {
        let input = json!({ "version": next, "device_name": board["name"], "safety": true });
        let begun = s.send("POST", &format!("{base}/load"), input).await;
        assert_eq!(begun.status, 200, "{}", begun.body);
        let job = begun.body["id"].as_str().unwrap().to_owned();
        let step = |j: &Value| j["step"] == "ready" || !j["result"]["end"].is_null();
        if find(&s, &job, step).await["step"] == "ready" {
            let path = format!("{base}/load/restart");
            s.send("POST", &path, json!({ "job": job })).await;
        }
        let ended = find(&s, &job, |j| !j["result"]["end"].is_null()).await;
        ended["result"].clone()
    };
    act("refuse_load").await;
    assert_eq!(load().await["code"], "load_refused_space");
    act("fall_back").await;
    assert_eq!(load().await["end"], "returned");
    act("clear").await;
    s.wait(&look, |l| l["doubts"] == json!([])).await;
    assert_eq!(load().await["end"], "done");
    assert_eq!(s.get(&running).await.body["number"], 2);
    // A program that comes from somewhere else is noticed again soon after the load.
    let watched = |all: &Value| {
        let mut all = all.as_array().unwrap().iter();
        all.any(|b| b["device_id"] == board["id"] && b["is_watched"] == true)
    };
    s.wait("/backups", watched).await;

    // The virtual board keeps its program over a restart of the server, as a real one does.
    let again = Server::start_in(s.dir.clone(), no_cards()).await;
    let again = Server {
        cookie: s.cookie.clone(),
        ..again
    };
    let path = format!("{base}/check");
    assert_eq!(again.send("POST", &path, json!({})).await.status, 200);
    let seen = again.wait(&look, |l| !l["board"].is_null()).await;
    assert_eq!(seen["board"]["elf"], NEW.repeat(32));
}
