//! The virtual board alone against the contract, with messages written by hand: it has to
//! refuse what a wrong or hostile sender could send, whatever our loader does.

use std::time::Duration;

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_sim::mqtt::*;
use rcgen::KeyPair;
use serde_json::{Value, json};

use super::{depot::*, plant::*};

/// The virtual ESP32-S3, as its address stands in what is signed.
const MAC: &str = "34:85:18:00:11:22";

fn sign(key: &KeyPair, text: &str) -> String {
    BASE64_STANDARD.encode(signature(key, text.as_bytes()).unwrap())
}

/// A `cmd/load` with a job that is signed as it stands.
fn load(id: &str, job: &Value, key: &KeyPair) -> Value {
    let text = job.to_string();
    json!({ "v": 1, "id": id, "job": text, "sig": sign(key, &text) })
}

/// A `cmd/restart` for the load `load`, whose job had the number `n`.
fn restart(id: &str, load: &str, n: u64, key: &KeyPair) -> Value {
    let sig = sign(key, &format!("otc1 restart dolum-1 {MAC} {n}"));
    json!({ "v": 1, "id": id, "load": load, "sig": sig })
}

fn confirm(id: &str, elf: &str, n: u64, key: &KeyPair) -> Value {
    let sig = sign(key, &format!("otc1 confirm dolum-1 {MAC} {n} {elf}"));
    json!({ "v": 1, "id": id, "elf": elf, "sig": sig })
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
    let without = |field: &str| {
        let mut job = job(&plant);
        job.as_object_mut().unwrap().remove(field);
        load("a1", &job, &plant.key)
    };
    let twice = |field: &str| {
        let text = job(&plant)
            .to_string()
            .replace(field, &[field; 2].join(","));
        json!({ "v": 1, "id": "a1", "job": text, "sig": sign(&plant.key, &text) })
    };
    let right = load("a1", &job(&plant), &plant.key);
    let mut altered = right.clone();
    altered["job"] = json!(right["job"].as_str().unwrap().replace("1.5.0", "1.5.1"));
    let mut unsigned = right.clone();
    unsigned["sig"] = json!("");
    // The right values in the right order, but not in an object.
    let fields = "device mac chip project version elf size sha256 url until n";
    let values = fields.split(' ').map(|f| job(&plant)[f].clone());
    let list = Value::Array(values.collect()).to_string();
    let listed = json!({ "v": 1, "id": "a1", "sig": sign(&plant.key, &list), "job": list });

    let cases: Vec<(&str, Value, Change)> = vec![
        ("signature", load("a1", &job(&plant), &stranger), |_| {}),
        ("signature", altered, |_| {}),
        ("signature", unsigned, |_| {}),
        ("signature", listed, |_| {}),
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
        // Without the last number an old job could come again.
        ("storage", right.clone(), |s| {
            s.loading = LoadTrouble::Forgets
        }),
        ("signature", without("elf"), |_| {}),
        ("signature", changed("elf", json!("4E".repeat(32))), |_| {}),
        (
            "signature",
            changed("sha256", json!("5D".repeat(32))),
            |_| {},
        ),
        ("signature", changed("n", json!(1_u64 << 53)), |_| {}),
        ("signature", changed("size", json!(1_u64 << 53)), |_| {}),
        ("signature", changed("until", json!(-1)), |_| {}),
        ("signature", twice(r#""n":42"#), |_| {}),
        ("signature", twice(r#""device":"dolum-1""#), |_| {}),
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
        let restart = restart("b1", "a1", 42, &plant.key);
        assert_eq!(ask(&plant, "restart", &restart).await, "refused load");
        assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
    }
    let plant = Plant::filling().await;
    plant.node.set(|s| s.loading = LoadTrouble::Worn);
    let answer = ask(&plant, "load", &load("a1", &job(&plant), &plant.key)).await;
    assert_eq!(answer, "failed storage");
}

/// Every message whose form is wrong is dropped: no answer, no effect.
#[tokio::test]
async fn what_is_no_message_gets_no_answer() {
    let plant = Plant::filling().await;
    let live = json!({ "v": 1, "id": "a1", "every_ms": 1000, "for_s": 20 });
    let job = load("a1", &job(&plant), &plant.key);
    let restart = restart("a1", "a1", 42, &plant.key);
    let confirm = confirm("a1", &"3f".repeat(32), 0, &plant.key);
    for (what, right) in [
        ("pins", live),
        ("load", job),
        ("restart", restart),
        ("confirm", confirm),
    ] {
        let mut wrong = Vec::new();
        let mut with = |field: &str, value: Value| {
            let mut other = right.clone();
            other[field] = value;
            wrong.push(other.to_string());
        };
        with("v", json!(2));
        with("v", json!("1"));
        with("v", json!(null));
        for id in ["", "xyz", "../a1", "a1 ", &"a".repeat(33)] {
            with("id", json!(id));
        }
        with("id", json!(17));
        with("new", json!("x".repeat(8192)));
        if what == "pins" {
            for every in [199, 60_001, (1_u64 << 53) - 1] {
                with("every_ms", json!(every));
            }
        }
        // The right values in their order, but in an array.
        let order = ["v", "id", "every_ms", "for_s", "job", "load", "elf", "sig"];
        let values = order.iter().filter_map(|f| right.get(f));
        wrong.push(Value::Array(values.cloned().collect()).to_string());
        for (field, value) in right.as_object().unwrap() {
            let mut other = right.clone();
            other.as_object_mut().unwrap().remove(field);
            wrong.push(other.to_string());
            // Twice the same, even with the same value.
            wrong.push(
                right
                    .to_string()
                    .replacen('{', &format!("{{\"{field}\":{value},"), 1),
            );
        }
        for text in wrong {
            let topic = format!("otc/v1/dolum-1/cmd/{what}");
            plant.broker.publish(&topic, text, false);
        }
    }
    // Commands are answered in their order, so everything before this one was read.
    // A field that nobody knows is ignored, twice as well.
    let last = r#"{"new":[1],"new":2,"v":1,"id":"FF","every_ms":200,"for_s":1}"#;
    let topic = "otc/v1/dolum-1/cmd/pins";
    plant.broker.publish(topic, last, false);
    assert_eq!(end(&plant.broker, "dolum-1", "FF").await, "accepted");
    let replies = plant.broker.seen().into_iter().filter(
        |s| matches!(s, Seen::Publish { topic, .. } if topic.starts_with("otc/v1/dolum-1/reply/")),
    );
    assert_eq!(replies.count(), 1);
    assert_eq!((plant.state(|s| s.taken), plant.depot.visits()), (0, 0));
}

/// Somebody in the network has heard everything that was ever sent and writes to the board.
#[tokio::test]
async fn a_word_is_good_for_one_board_one_job_and_one_purpose() {
    let mut plant = Plant::filling().await;
    let key = &KeyPair::from_pem(&plant.key.serialize_pem()).unwrap();
    let command = load("a1", &job(&plant), key);
    assert_eq!(ask(&plant, "load", &command).await, "ready");
    let elf = "4e".repeat(32);
    let stranger = job_key();
    let wrong = [
        String::new(),
        "AAAA".into(),
        sign(&stranger, &format!("otc1 restart dolum-1 {MAC} 42")),
        // Another job, board, address or word, and other letters than the contract has.
        sign(key, &format!("otc1 restart dolum-1 {MAC} 41")),
        sign(key, &format!("otc1 restart dolum-1 {MAC} 43")),
        sign(key, &format!("otc1 restart dolum-2 {MAC} 42")),
        sign(key, "otc1 restart dolum-1 34:85:18:00:11:23 42"),
        sign(key, &format!("otc1 confirm dolum-1 {MAC} 42 {elf}")),
        sign(key, &format!("otc1 restart dolum-1 {MAC} 42 ")),
        load("a1", &job(&plant), key)["sig"]
            .as_str()
            .unwrap()
            .into(),
    ];
    for (n, sig) in wrong.into_iter().enumerate() {
        let command = json!({ "v": 1, "id": format!("b{n}"), "load": "a1", "sig": sig });
        let answer = ask(&plant, "restart", &command).await;
        assert_eq!(answer, "refused signature", "case {n}");
    }
    // Also when the time is over: a wrong word does not even throw the program away.
    plant.node.set(|s| s.clock = Some(3600));
    let late = restart("c1", "a1", 41, key);
    assert_eq!(ask(&plant, "restart", &late).await, "refused signature");
    plant.node.set(|s| s.clock = Some(0));
    assert_eq!(plant.runs(), ("1.4.0".into(), true, false));
    // None of this has cost the board the program that is ready.
    let right = restart("c2", "a1", 42, key);
    assert_eq!(ask(&plant, "restart", &right).await, "accepted");
    is_back(&plant, &elf).await;
    assert_eq!(plant.runs(), ("1.5.0".into(), false, false));

    let old = confirm("d1", &elf, 42, key);
    for (n, sig) in [
        String::new(),
        sign(&stranger, &format!("otc1 confirm dolum-1 {MAC} 42 {elf}")),
        // The same program was loaded before, as job 41.
        sign(key, &format!("otc1 confirm dolum-1 {MAC} 41 {elf}")),
        sign(key, &format!("otc1 confirm dolum-2 {MAC} 42 {elf}")),
        sign(key, &format!("otc1 confirm dolum-1 {MAC} 42")),
        right["sig"].as_str().unwrap().into(),
    ]
    .into_iter()
    .enumerate()
    {
        let command = json!({ "v": 1, "id": format!("e{n}"), "elf": elf, "sig": sig });
        let answer = ask(&plant, "confirm", &command).await;
        assert_eq!(answer, "refused signature", "case {n}");
        assert!(!plant.runs().1);
    }
    // A board that has forgotten its number cannot know which word is the right one.
    plant.node.set(|s| s.loading = LoadTrouble::Forgets);
    assert_eq!(ask(&plant, "confirm", &old).await, "refused storage");
    assert!(!plant.runs().1);
    plant.node.set(|s| s.loading = LoadTrouble::None);
    let command = |id: &str| {
        let mut again = old.clone();
        again["id"] = json!(id);
        again
    };
    assert_eq!(ask(&plant, "confirm", &command("d5")).await, "accepted");
    assert!(plant.runs().1);

    // A confirmed program gives the same answers.
    assert_eq!(ask(&plant, "confirm", &command("d2")).await, "accepted");
    let mut wrong = command("d3");
    wrong["sig"] = json!(sign(key, &format!("otc1 confirm dolum-1 {MAC} 41 {elf}")));
    assert_eq!(ask(&plant, "confirm", &wrong).await, "refused signature");
    // During a download it has no time. Then the next job has taken the number, and what was
    // recorded is worth nothing any more.
    plant.node.set(|s| s.loading = LoadTrouble::Stalls);
    let mut next = job(&plant);
    next["n"] = json!(43);
    send(&plant.broker, "dolum-1", "load", &load("f1", &next, key));
    until(|| plant.state(|s| s.taken) == 43).await;
    assert_eq!(ask(&plant, "confirm", &command("d4")).await, "refused busy");
    plant.node.unplug();
    until(|| plant.broker.clients().is_empty()).await;
    plant.node.plug_in();
    is_back(&plant, &elf).await;
    let late = ask(&plant, "confirm", &command("d6")).await;
    assert_eq!(late, "refused signature");
}

/// Waits until the board is there and runs this program. It says so when it hears commands.
async fn is_back(plant: &Plant, elf: &str) {
    until(|| {
        let status = plant.broker.retained("otc/v1/dolum-1/status").unwrap();
        let status: Value = serde_json::from_slice(&status).unwrap();
        status["elf"] == elf
    })
    .await;
}

/// The address of this board has capital letters, what is signed never has.
#[tokio::test]
async fn an_esp8266_asks_for_the_same_signature() {
    let plant = Plant::new(NodeState::small()).await;
    let command = load("a1", &job(&plant), &plant.key);
    assert_eq!(ask(&plant, "load", &command).await, "ready");
    let restart = |id: &str, mac: &str| {
        let sig = sign(&plant.key, &format!("otc1 restart dolum-1 {mac} 42"));
        json!({ "v": 1, "id": id, "load": "a1", "sig": sig })
    };
    let answer = ask(&plant, "restart", &restart("b1", "5C:CF:7F:00:33:44")).await;
    assert_eq!(answer, "refused signature");
    let answer = ask(&plant, "restart", &restart("b2", "5c:cf:7f:00:33:44")).await;
    assert_eq!(answer, "accepted");
    until(|| plant.runs() == ("1.5.0".into(), true, false)).await;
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

    let restart = |id: &str, load: &str| restart(id, load, 42, &plant.key);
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

    let confirm = |id: &str, elf: &str| confirm(id, elf, 42, &plant.key);
    let old = "3f".repeat(32);
    assert_eq!(
        ask(&plant, "confirm", &confirm("c1", &old)).await,
        "refused load"
    );
    assert_eq!(status()["confirmed"], false);
    // It compares texts: the same number in capital letters is no hash of the contract.
    let answer = ask(&plant, "confirm", &confirm("c4", &"4E".repeat(32))).await;
    assert_eq!(answer, "refused load");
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
    let restart = |id: &str| restart(id, "a1", 42, &plant.key);
    assert_eq!(
        ask(&plant, "restart", &restart("b1")).await,
        "refused expired"
    );
    assert_eq!(ask(&plant, "restart", &restart("b2")).await, "refused load");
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
        let restart = restart("b1", "a1", 42, &plant.key);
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
