//! A program that was loaded past OTCenter is noticed even where it cannot be read.

mod common;

use common::Server;
use serde_json::{Value, json};

fn state<'a>(backups: &'a Value, device: &Value) -> &'a Value {
    let mut all = backups.as_array().unwrap().iter();
    all.find(|b| b["device_id"] == device["id"]).unwrap()
}

/// Lets the next round look at once.
async fn edit(s: &Server, device: &Value) {
    let path = format!("/demo/{}", device["host"].as_str().unwrap());
    let done = s.send("POST", &path, json!("edit_program")).await;
    assert_eq!(done.status, 204, "{}", done.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_program_loaded_past_otcenter_is_told() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    let devices = s.get("/devices").await.body;
    let find = |host: &str| {
        let mut all = devices.as_array().unwrap().iter();
        all.find(|d| d["host"] == host).unwrap().clone()
    };
    let (siemens, logix) = (find("127.77.0.23"), find("127.77.0.24"));
    let settle = format!("/devices/{}/settle", siemens["id"].as_str().unwrap());

    // The first look only takes note of what is there.
    let looked = |b: &Value, d: &Value| !state(b, d)["checked_at"].is_null();
    let first = s
        .wait("/backups", |b| looked(b, &siemens) && looked(b, &logix))
        .await;
    for d in [&siemens, &logix] {
        assert!(state(&first, d)["changed_at"].is_null(), "{first}");
    }

    edit(&s, &siemens).await;
    edit(&s, &logix).await;
    let found = s
        .wait("/backups", |b| {
            let changed = |d| !state(b, d)["changed_at"].is_null();
            changed(&siemens) && changed(&logix)
        })
        .await;
    // A checksum proves the change, the change counter of the tags does not.
    let sure = |d| state(&found, d)["change_is_sure"].clone();
    assert_eq!((sure(&siemens), sure(&logix)), (json!(true), json!(false)));
    for (d, kind, severity) in [
        (&siemens, "program.replaced", "warning"),
        (&logix, "program.maybe_replaced", "info"),
    ] {
        let path = format!("/events?device={}", d["id"].as_str().unwrap());
        let events = s
            .wait(&path, |v| {
                let mut events = v["events"].as_array().unwrap().iter();
                events.any(|e| e["kind"] == kind)
            })
            .await;
        let mut events = events["events"].as_array().unwrap().iter();
        let event = events.find(|e| e["kind"] == kind).unwrap();
        assert_eq!(event["severity"], severity, "{event}");
    }

    // Nothing is stored yet that could be the program in the device.
    let at = state(&found, &siemens)["changed_at"].as_i64().unwrap();
    let r = s.send("POST", &settle, json!({ "changed_at": at })).await;
    assert_eq!((r.status, &r.body["code"]), (409, &json!("no_version")));

    // Nobody stops a machine for a backup but a person.
    let backup = format!("/devices/{}/backup", siemens["id"].as_str().unwrap());
    let finished = |job: Value| {
        move |v: &Value| {
            let mut jobs = v.as_array().unwrap().iter();
            jobs.any(|j| j["id"] == job["id"] && !j["finished_at"].is_null())
        }
    };
    let running = s.send("POST", &backup, json!({})).await.body;
    let jobs = s.wait("/jobs", finished(running.clone())).await;
    let mut jobs = jobs.as_array().unwrap().iter();
    let refused = jobs.find(|j| j["id"] == running["id"]).unwrap();
    assert_eq!(refused["error_kind"], "precondition", "{refused}");

    let act = async |what: &str| {
        let r = s.send("POST", "/demo/127.77.0.23", json!(what)).await;
        assert_eq!(r.status, 204, "{}", r.body);
    };
    act("stop").await;
    let stopped = s.send("POST", &backup, json!({})).await.body;
    s.wait("/jobs", finished(stopped)).await;
    act("run").await;
    let stored = s.get("/backups").await.body;
    let now = state(&stored, &siemens);
    assert_eq!(now["device_version"], 1, "{now}");
    assert!(now["changed_at"].is_null(), "the new version answers it");

    // Another change. Somebody knows that the stored project is what was loaded.
    edit(&s, &siemens).await;
    let found = s
        .wait("/backups", |b| !state(b, &siemens)["changed_at"].is_null())
        .await;
    let at = state(&found, &siemens)["changed_at"].as_i64().unwrap();
    let r = s
        .send("POST", &settle, json!({ "changed_at": at - 1 }))
        .await;
    assert_eq!((r.status, &r.body["code"]), (409, &json!("changed_again")));
    let r = s.send("POST", &settle, json!({ "changed_at": at })).await;
    assert_eq!(r.status, 204, "{}", r.body);
    let settled = s.get("/backups").await.body;
    assert!(state(&settled, &siemens)["changed_at"].is_null());
    let audit = s.get("/audit").await.body;
    assert_eq!(audit[0]["action"], "program.settle", "{}", audit[0]);
}
