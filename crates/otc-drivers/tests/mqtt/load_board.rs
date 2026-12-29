//! The virtual board alone against the contract, with messages written by hand: it has to
//! refuse what a wrong or hostile sender could send, whatever our loader does.

use std::time::Duration;

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_sim::mqtt::*;
use rcgen::KeyPair;
use serde_json::{Value, json};

use super::{depot::*, plant::*};

/// A `cmd/load` with a job that is signed as it stands.
fn load(id: &str, job: &Value, key: &KeyPair) -> Value {
    let text = job.to_string();
    let sig = BASE64_STANDARD.encode(signature(key, text.as_bytes()).unwrap());
    json!({ "v": 1, "id": id, "job": text, "sig": sig })
}

fn job(plant: &Plant) -> Value {
    serde_json::to_value(plant.job()).unwrap()
}

fn send(broker: &MqttBroker, board: &str, what: &str, command: &Value) {
    broker.publish(
        &format!("otc/v1/{board}/cmd/{what}"),
        command.to_string(),
        false,
    );
}

/// Every answer to one request, in order.
fn answers(broker: &MqttBroker, board: &str, id: &str) -> Vec<Value> {
    let place = format!("otc/v1/{board}/reply/{id}");
    let seen = broker.seen().into_iter();
    seen.filter_map(|s| match s {
        Seen::Publish { topic, payload, .. } if topic == place => {
            Some(serde_json::from_slice(&payload).unwrap())
        }
        _ => None,
    })
    .collect()
}

/// Waits for `ready`, `refused`, `failed`, or `accepted` to a command without steps.
async fn end(broker: &MqttBroker, board: &str, id: &str) -> String {
    let word = |v: &Value| match v["why"].as_str() {
        Some(why) => format!("{} {why}", v["state"].as_str().unwrap()),
        None => v["state"].as_str().unwrap().to_owned(),
    };
    let last = || answers(broker, board, id).last().map(word);
    let on_the_way = |s: &String| id.starts_with('a') && (s == "accepted" || s == "fetching");
    until(|| last().is_some_and(|s| !on_the_way(&s))).await;
    last().unwrap()
}

async fn ask(plant: &Plant, what: &str, command: &Value) -> String {
    send(&plant.broker, "dolum-1", what, command);
    end(&plant.broker, "dolum-1", command["id"].as_str().unwrap()).await
}

#[tokio::test]
async fn every_reason_to_refuse_a_job() {
    let mut plant = Plant::filling().await;
    let stranger = job_key();
    let old = in_seconds(-1);
    let changed = |field: &str, value: Value| {
        let mut job = job(&plant);
        job[field] = value;
        load("a1", &job, &plant.key)
    };
    let right = load("a1", &job(&plant), &plant.key);
    let mut altered = right.clone();
    altered["job"] = json!(right["job"].as_str().unwrap().replace("1.5.0", "1.5.1"));
    let mut unsigned = right.clone();
    unsigned["sig"] = json!("");

    let cases: Vec<(&str, Value, Change)> = vec![
        ("signature", load("a1", &job(&plant), &stranger), |_| {}),
        ("signature", altered, |_| {}),
        ("signature", unsigned, |_| {}),
        ("signature", right.clone(), |s| s.trust = None),
        ("device", changed("device", json!("dolum-2")), |_| {}),
        // A spare board that was given the same name.
        ("device", changed("mac", json!("34:85:18:00:11:99")), |_| {}),
        ("chip", changed("chip", json!("esp32")), |_| {}),
        ("expired", changed("until", json!(old)), |_| {}),
        ("expired", right.clone(), |s| s.clock = Some(3600)),
        // A board that does not know the time cannot know that the job is still good.
        ("expired", right.clone(), |s| s.clock = None),
        ("replayed", right.clone(), |s| s.taken = 42),
        ("size", changed("size", json!(0)), |_| {}),
        ("space", right.clone(), |s| s.room = 1000),
        ("busy", right.clone(), |s| s.confirmed = false),
    ];
    let start = plant.state(NodeState::clone);
    for (n, (why, mut command, change)) in cases.into_iter().enumerate() {
        plant.node.set(|s| {
            *s = start.clone();
            change(s);
        });
        let taken = plant.state(|s| s.taken);
        command["id"] = json!(format!("a{n}"));
        let answer = ask(&plant, "load", &command).await;
        assert_eq!(answer, format!("refused {why}"), "case {n}");
        assert_eq!(
            plant.state(|s| s.taken),
            taken,
            "a refused job costs no number"
        );
    }
    assert_eq!(plant.depot.visits(), 0);
    assert_eq!(plant.runs().0, "1.4.0");
    plant.node.unplug();
}

#[tokio::test]
async fn every_way_a_download_can_fail() {
    let program = next_program();
    let good = || file_for("esp32s3");
    let cases = [
        ("hash", good(), Delivery::Damaged),
        ("size", good(), Delivery::Short),
        ("size", good(), Delivery::Long),
        ("download", good(), Delivery::BreaksOff),
        ("download", good(), Delivery::NotFound),
        ("chip", file_for("esp32"), Delivery::Whole),
        ("chip", b"not a program at all".to_vec(), Delivery::Whole),
        // The board has revision 0.2.
        (
            "version",
            program_file("esp32s3", (3, 99), &program, 100),
            Delivery::Whole,
        ),
        (
            "version",
            program_file("esp32s3", (0, 1), &program, 100),
            Delivery::Whole,
        ),
    ];
    for (why, file, delivery) in cases {
        let plant = Plant::with(NodeState::filling(), file, delivery).await;
        let answer = ask(&plant, "load", &load("a1", &job(&plant), &plant.key)).await;
        assert_eq!(answer, format!("failed {why}"), "{delivery:?}");
        assert_eq!(plant.state(|s| s.taken), 42, "the number is used up");
        let restart = json!({ "v": 1, "id": "b1", "load": "a1" });
        assert_eq!(ask(&plant, "restart", &restart).await, "refused load");
        assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
    }
}

#[tokio::test]
async fn only_the_known_certificate_is_trusted() {
    let plant = Plant::filling().await;
    plant.node.set(|s| {
        s.trust.as_mut().unwrap().certificate = "ab".repeat(32);
    });
    let answer = ask(&plant, "load", &load("a1", &job(&plant), &plant.key)).await;
    assert_eq!(answer, "failed download");
    let mut open = job(&plant);
    open["url"] = json!(plant.depot.url().replace("https", "http"));
    open["n"] = json!(43);
    let answer = ask(&plant, "load", &load("a2", &open, &plant.key)).await;
    assert_eq!(answer, "failed download");
    assert_eq!(plant.depot.visits(), 0);
}

#[tokio::test]
async fn a_load_from_the_first_to_the_last_message() {
    let plant = Plant::filling().await;
    let command = load("a1", &job(&plant), &plant.key);
    assert_eq!(ask(&plant, "load", &command).await, "ready");
    let states: Vec<Value> = answers(&plant.broker, "dolum-1", "a1");
    assert_eq!(
        states[0],
        json!({ "v": 1, "id": "a1", "state": "accepted" })
    );
    // The same message twice is the same question, not a second load.
    let before = states.len();
    send(&plant.broker, "dolum-1", "load", &command);
    until(|| answers(&plant.broker, "dolum-1", "a1").len() > before).await;
    assert_eq!(ask(&plant, "load", &command).await, "ready");
    assert_eq!(plant.depot.visits(), 1);
    // Under another id it is an old job.
    let mut again = command.clone();
    again["id"] = json!("a2");
    assert_eq!(ask(&plant, "load", &again).await, "refused replayed");

    let restart = |id: &str, load: &str| json!({ "v": 1, "id": id, "load": load });
    assert_eq!(
        ask(&plant, "restart", &restart("b1", "a2")).await,
        "refused load"
    );
    assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
    assert_eq!(
        ask(&plant, "restart", &restart("b2", "a1")).await,
        "accepted"
    );
    let status = || -> Value {
        let status = plant.broker.retained("otc/v1/dolum-1/status").unwrap();
        serde_json::from_slice(&status).unwrap()
    };
    until(|| status()["elf"] == "4e".repeat(32)).await;
    assert_eq!(status()["confirmed"], false);
    assert_eq!(status()["slot"], "ota_1");

    let confirm = |id: &str, elf: &str| json!({ "v": 1, "id": id, "elf": elf });
    let old = "3f".repeat(32);
    assert_eq!(
        ask(&plant, "confirm", &confirm("c1", &old)).await,
        "refused load"
    );
    assert_eq!(status()["confirmed"], false);
    for id in ["c2", "c3"] {
        let new = "4e".repeat(32);
        assert_eq!(ask(&plant, "confirm", &confirm(id, &new)).await, "accepted");
    }
    until(|| status()["confirmed"] == true).await;
    assert_eq!(status()["returned"], false);
}

#[tokio::test]
async fn a_restart_after_the_time_of_the_job_is_refused() {
    let plant = Plant::filling().await;
    let command = load("a1", &job(&plant), &plant.key);
    assert_eq!(ask(&plant, "load", &command).await, "ready");
    plant.node.set(|s| s.clock = Some(3600));
    let restart = json!({ "v": 1, "id": "b1", "load": "a1" });
    assert_eq!(ask(&plant, "restart", &restart).await, "refused expired");
    assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
}

#[tokio::test]
async fn a_program_nobody_confirms_is_given_up() {
    for power_cut in [false, true] {
        let trial = Duration::from_millis(if power_cut { 20_000 } else { 1500 });
        let file = file_for("esp32s3");
        let state = NodeState::filling();
        let mut plant = Plant::on_trial(state, file, Delivery::Whole, trial).await;
        let command = load("a1", &job(&plant), &plant.key);
        assert_eq!(ask(&plant, "load", &command).await, "ready");
        let restart = json!({ "v": 1, "id": "b1", "load": "a1" });
        assert_eq!(ask(&plant, "restart", &restart).await, "accepted");
        until(|| plant.runs() == ("1.5.0".into(), false, false)).await;
        if power_cut {
            plant.node.unplug();
            plant.node.plug_in();
        }
        until(|| plant.runs() == ("1.4.0".into(), true, true)).await;
        assert_eq!(plant.state(|s| s.elf.clone()), "3f".repeat(32));
        assert_eq!(plant.state(|s| s.slot), Some("ota_0"));
    }
}

#[tokio::test]
async fn a_stored_command_is_no_command() {
    let mut plant = Plant::filling().await;
    plant.node.unplug();
    until(|| plant.broker.clients().is_empty()).await;
    let command = load("a1", &job(&plant), &plant.key);
    let place = "otc/v1/dolum-1/cmd/load";
    plant.broker.publish(place, command.to_string(), true);
    let before = plant.broker.seen().len();
    plant.node.plug_in();
    let reports = |s: &Seen| matches!(s, Seen::Publish { topic, .. } if topic.ends_with("/pins"));
    until(|| plant.broker.seen()[before..].iter().any(reports)).await;
    pause(300).await;
    assert!(answers(&plant.broker, "dolum-1", "a1").is_empty());
    assert_eq!((plant.state(|s| s.taken), plant.depot.visits()), (0, 0));
    // The board is well: the same command, sent now, is taken.
    assert_eq!(ask(&plant, "load", &command).await, "ready");
}
