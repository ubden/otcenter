//! Loading a program into a virtual board, over the real interface of the server: nothing
//! goes out before every gate is passed, and nothing counts as done that the board has not
//! confirmed.

#[path = "load/address.rs"]
mod address;
mod common;
#[path = "load/demo.rs"]
mod demo;
#[path = "load/interrupted.rs"]
mod interrupted;
#[path = "load/plant.rs"]
mod plant;
#[path = "load/records.rs"]
mod records;
#[path = "load/settings.rs"]
mod settings;

use std::time::Duration;

use common::Server;
use otc_sim::mqtt::{LoadTrouble, NodeState};
use plant::*;
use serde_json::{Value, json};
use tokio::time::sleep;

const COMMANDS: [&str; 3] = ["cmd/load", "cmd/restart", "cmd/confirm"];

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_program_is_loaded_and_the_history_says_so() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let look = p.look(&p.new).await;
    assert_eq!(look["doubts"], json!([]));
    assert_eq!(look["can_return"], true);
    assert_eq!(look["running"]["number"], 1);
    assert_eq!(look["program"]["version"], "1.5.0");
    assert_eq!(look["program"]["highest"], 199);
    assert_eq!(look["board"]["mac"], "34:85:18:00:11:22");
    assert!(p.topics().is_empty(), "looking sends nothing");

    let job = p.begin().await;
    p.ready(&job).await;
    assert_eq!(p.board.state.lock().unwrap().elf, OLD.repeat(32));
    assert_eq!(p.topics(), COMMANDS[..1]);
    assert_eq!(p.running().await, 1);
    // Whoever deletes or changes the device now would leave the load without its record.
    let device = format!("/devices/{}", p.id);
    let removed = p.server.send("DELETE", &device, Value::Null).await;
    assert_eq!(removed.body["code"], "load_busy");
    let path = format!("{device}/password");
    let password = p.server.send("PUT", &path, json!({ "password": "x" }));
    assert_eq!(password.await.body["code"], "load_busy");

    assert_eq!(p.say("restart", &job).await.status, 204);
    let late = p.say("stop", &job).await;
    assert_eq!(late.body["code"], "load_restarting", "{}", late.body);
    let done = p.ended(&job).await;
    assert_eq!(done["state"], "done", "{done}");
    let result = &done["result"];
    assert_eq!(
        (&result["end"], &result["code"]),
        (&json!("done"), &Value::Null)
    );
    assert_eq!(
        (&result["number"], &result["before"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(result["program"], "dolum-olcum 1.5.0");
    {
        let state = p.board.state.lock().unwrap();
        assert_eq!((&state.elf, state.confirmed), (&NEW.repeat(32), true));
    }
    assert_eq!(p.topics(), COMMANDS);
    assert!(p.commands().iter().all(|(_, _, retain)| !retain));

    // Our own work is not reported as a lost connection or as a foreign change.
    p.check().await;
    assert_eq!(p.running().await, 2);
    assert_eq!(p.events().await, ["load.done"]);
    assert_eq!(p.audit().await, ["load.start", "load.restart", "load.done"]);

    // And back: the earlier version is a program like any other.
    let back = p.start(&p.old, json!({})).await;
    let job = back.body["id"].as_str().unwrap();
    p.ready(job).await;
    p.say("restart", job).await;
    assert_eq!(p.ended(job).await["result"]["end"], "done");
    assert_eq!(p.running().await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_load_is_not_reported_as_a_program_from_somebody_else() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let db = otc_store::Db::open(&p.server.dir.path().join("otcenter.db")).unwrap();
    let look = async || {
        db.run_blocking(|c| otc_store::check_soon(c, &p.id))
            .unwrap();
        let looked = |b: &Value| b[0]["checked_at"].is_i64();
        p.server.wait("/backups", looked).await;
    };
    look().await;
    assert_eq!(p.load().await["result"]["end"], "done");
    look().await;
    assert_eq!(p.events().await, ["load.done"]);
    // One that came past OTCenter still is.
    p.board.set(|s| s.elf = "77".repeat(32));
    fresh(&p, |board| board["elf"] == "77".repeat(32)).await;
    look().await;
    assert!(p.events().await.contains(&"program.replaced".into()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_is_sent_while_a_gate_is_closed() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let refused = async |version: &str, more: Value| {
        let r = p.start(version, more).await;
        assert!(matches!(r.status, 409 | 422), "{} {}", r.status, r.body);
        r.body["code"].as_str().unwrap().to_owned()
    };
    // The person.
    let other = json!({ "device_name": "Dolum karti" });
    assert_eq!(refused(&p.new, other).await, "load_name_mismatch");
    let unsafe_ = json!({ "safety": false });
    assert_eq!(refused(&p.new, unsafe_).await, "load_safety_needed");
    let path = format!("/devices/{}/load", p.id);
    let silent = json!({ "version": p.new });
    let silent = p.server.send("POST", &path, silent).await;
    assert_eq!(silent.body["code"], "load_name_mismatch");

    // The board. The look says the same as the attempt.
    let closed = async |code: &str| {
        assert_eq!(p.doubts(&p.new).await, [code]);
        assert_eq!(refused(&p.new, json!({})).await, code);
    };
    let was = p.board.state.lock().unwrap().clone();
    p.board.set(|s| s.mac = "34:85:18:99:99:99");
    closed_after_news(&p, "load_other_board").await;
    closed("load_other_board").await;
    p.board.set(|s| *s = was.clone());
    p.board.set(|s| s.revision = Some(200));
    closed_after_news(&p, "load_revision").await;
    closed("load_revision").await;
    p.board.set(|s| *s = was.clone());
    p.board.set(|s| s.confirmed = false);
    closed_after_news(&p, "load_on_trial").await;
    closed("load_on_trial").await;
    p.board.set(|s| *s = was.clone());
    p.board.set(|s| s.elf = "77".repeat(32));
    closed_after_news(&p, "load_unknown_program").await;
    closed("load_unknown_program").await;
    assert_eq!(p.look(&p.new).await["running"], Value::Null);
    // The way out that the text describes: the file of that program goes into the history.
    let by_hand = p.store(&[("elle.bin", &program("esp32s3", "77"))]).await;
    assert_eq!(p.doubts(&p.new).await, [] as [&str; 0]);
    // It takes the place of the one before, or no later version could ever be loaded.
    assert_eq!(p.doubts(&by_hand).await, ["load_same_program"]);
    assert_eq!(p.running().await, 3);
    p.board.set(|s| *s = was.clone());
    fresh(&p, |board| board["elf"] == OLD.repeat(32)).await;

    // The file.
    let (one, other) = (program("esp32s3", NEW), program("esp32s3", "77"));
    let version = p.store(&[("dolum.bin", &one), ("elle.bin", &other)]).await;
    assert_eq!(refused(&version, json!({})).await, "load_several_programs");
    assert_eq!(refused(&p.old, json!({})).await, "load_same_program");
    let files: [(&str, &[u8]); 2] = [("dolum.bin", b"no program"), ("elle.bin", b"none")];
    let version = p.store(&files).await;
    assert_eq!(refused(&version, json!({})).await, "load_no_program");
    let wrong = p.store(&[("dolum.bin", &program("esp32", NEW))]).await;
    assert_eq!(refused(&wrong, json!({})).await, "load_chip");
    let nowhere = p.start("nowhere", json!({})).await;
    assert_eq!(nowhere.status, 404);

    // The way.
    p.network(false).await;
    closed("load_network_off").await;
    p.network(true).await;

    assert_eq!(
        p.topics(),
        [] as [&str; 0],
        "the board never heard of all this"
    );
    assert_eq!(p.audit().await, [] as [&str; 0]);
    assert_eq!(p.load().await["result"]["end"], "done");
}

/// The board reports a change of its state by itself, a moment later.
async fn closed_after_news(p: &Plant, code: &str) {
    for _ in 0..40 {
        if p.doubts(&p.new).await == [code] {
            return;
        }
        sleep(Duration::from_millis(250)).await;
    }
    panic!("no news: {:?}", p.doubts(&p.new).await);
}

async fn fresh(p: &Plant, test: impl Fn(&Value) -> bool) {
    for _ in 0..40 {
        if test(&p.look(&p.new).await["board"]) {
            return;
        }
        sleep(Duration::from_millis(250)).await;
    }
    panic!("no news from the board");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_device_without_our_library_or_a_foreign_version_is_refused() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let area = p.server.get("/areas").await.body[0]["id"].clone();
    let other = json!({ "area_id": area, "model_id": "siemens.s7-300.cpu-315-2-pn-dp", "name": "PLC",
                        "driver": null, "host": "", "options": {}, "poll_seconds": 3600 });
    let other = p.server.send("POST", "/devices", other).await.body;
    let path = format!("/devices/{}/load", other["id"].as_str().unwrap());
    let input = json!({ "version": p.new, "device_name": "PLC", "safety": true });
    let foreign = p.server.send("POST", &path, input).await;
    assert_eq!(foreign.body["code"], "invalid_version", "{}", foreign.body);
    let files: [(&str, &[u8]); 1] = [("dolum.bin", &program("esp32s3", NEW))];
    let versions = format!("/devices/{}/versions", other["id"].as_str().unwrap());
    p.server.upload(&versions, &files, "").await;
    let own = p.server.get(&versions).await.body[0]["id"].clone();
    let input = json!({ "version": own, "device_name": "PLC", "safety": true });
    let plc = p.server.send("POST", &path, input).await;
    assert_eq!(plc.body["code"], "load_unsupported", "{}", plc.body);
    assert!(p.topics().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_controller_with_a_safety_program_is_never_loaded() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let path = format!("/devices/{}", p.id);
    let mut device = p.server.get(&path).await.body;
    device["model_id"] = json!("siemens.s7-1500.cpu-1516f-3");
    let changed = p.server.send("PUT", &path, device).await;
    assert_eq!(changed.status, 200, "{}", changed.body);
    let input = json!({ "version": p.new, "device_name": NAME, "safety": true });
    let load = p.server.send("POST", &format!("{path}/load"), input).await;
    assert_eq!(
        (load.status, &load.body["code"]),
        (409, &json!("load_failsafe"))
    );
    assert!(p.topics().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_engineers_load_and_only_the_one_who_started_restarts() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let admin = p.server.cookie.clone();
    let mut guest = Server {
        addr: p.server.addr,
        cookie: admin,
        dir: p.server.dir.clone(),
    };
    for role in ["viewer", "operator", "engineer"] {
        let user =
            json!({ "username": role, "name": role, "password": "uzun-bir-parola", "role": role });
        let made = p.server.send("POST", "/users", user).await;
        assert_eq!(made.status, 200, "{}", made.body);
    }
    let job = p.begin().await;
    p.ready(&job).await;
    let base = format!("/devices/{}", p.id);
    let word = json!({ "job": job });
    let input = json!({ "version": p.new, "device_name": NAME, "safety": true });
    let calls = [
        ("GET", format!("{base}/load?version={}", p.new), Value::Null),
        ("POST", format!("{base}/load"), input),
        ("POST", format!("{base}/load/restart"), word.clone()),
        ("POST", format!("{base}/load/stop"), word.clone()),
        ("GET", "/load/trust".into(), Value::Null),
        ("GET", format!("{base}/load/settings"), Value::Null),
        ("GET", "/load/library".into(), Value::Null),
    ];
    for (role, status) in [("", 401), ("viewer", 403), ("operator", 403)] {
        guest.cookie.clear();
        if !role.is_empty() {
            assert_eq!(guest.login(role, "uzun-bir-parola").await.status, 200);
        }
        for (method, path, body) in &calls {
            let r = guest.send(method, path, body.clone()).await;
            assert_eq!(r.status, status, "{role} {method} {path}: {}", r.body);
        }
    }
    assert_eq!(guest.get(&format!("{base}/running")).await.status, 200);

    // Another engineer has not made sure that the machine is safe, but may always stop.
    guest.login("engineer", "uzun-bir-parola").await;
    let restart = guest.send("POST", &calls[2].1, word.clone()).await;
    assert_eq!(restart.body["code"], "load_not_yours", "{}", restart.body);
    let wrong = guest.send("POST", &calls[3].1, json!({ "job": "x" })).await;
    assert_eq!(wrong.status, 404);
    assert_eq!(guest.send("POST", &calls[3].1, word).await.status, 204);
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_stopped", "{ended}");
    assert_eq!(ended["result"]["end"], "unchanged");
    assert_eq!(p.topics(), COMMANDS[..1]);
    assert_eq!(p.audit().await, ["load.start", "load.stop"]);
    let stopped = p.server.get("/audit").await.body[0].clone();
    assert_eq!(stopped["actor"], "engineer");
    assert_eq!(p.events().await, [] as [&str; 0]);
    assert_eq!(p.running().await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_a_second_word_nothing_is_restarted() {
    let mut pace = quick();
    pace.job = Duration::from_secs(3);
    let p = Plant::new(NodeState::filling(), pace).await;
    let job = p.begin().await;
    p.ready(&job).await;
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_too_late", "{ended}");
    assert_eq!(ended["result"]["end"], "unchanged");
    assert_eq!(p.say("restart", &job).await.status, 404);
    assert_eq!(p.topics(), COMMANDS[..1]);
    assert_eq!(p.events().await, ["load.failed"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_return_to_the_old_program_is_a_failure() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    p.board.set(|s| s.loading = LoadTrouble::FallsBack);
    let ended = p.load().await;
    assert_eq!(ended["state"], "failed");
    assert_eq!(ended["result"]["end"], "returned", "{ended}");
    assert_eq!(ended["result"]["code"], "load_returned");
    for lang in ["tr", "en"] {
        assert!(!ended["result"]["text"][lang].as_str().unwrap().is_empty());
    }
    assert_eq!(p.running().await, 1);
    // Monitoring reads from the board itself that it went back, sooner or later.
    let mut events = p.events().await;
    events.retain(|e| e != "device.warning");
    assert_eq!(events, ["load.returned"]);
    assert_eq!(
        p.audit().await,
        ["load.start", "load.restart", "load.failed"]
    );

    // It starts the new program but never hears that it may keep it.
    p.board.set(NodeState::recover);
    p.board.set(|s| s.loading = LoadTrouble::Deaf);
    fresh(&p, |board| board["confirmed"] == true).await;
    assert_eq!(p.load().await["result"]["end"], "returned");
    assert_eq!(p.running().await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_board_that_stays_away_leaves_the_end_open() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    p.board.set(|s| s.loading = LoadTrouble::StaysAway);
    let ended = p.load().await;
    assert_eq!(ended["result"]["end"], "unknown", "{ended}");
    assert_eq!(ended["result"]["code"], "load_silent");
    let path = format!("/devices/{}/running", p.id);
    let runs = p.server.get(&path).await.body;
    assert_eq!(
        (&runs["version"], &runs["elf"]),
        (&Value::Null, &Value::Null)
    );
    assert!(p.events().await.contains(&"load.unknown".into()));
}

/// The order to restart is in the network now, and the board could follow it later.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_board_that_does_not_take_the_order_is_not_called_unchanged() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let job = p.begin().await;
    p.ready(&job).await;
    p.board.set(|s| s.loading = LoadTrouble::Swamped);
    assert_eq!(p.say("restart", &job).await.status, 204);
    let ended = p.ended(&job).await;
    let result = &ended["result"];
    assert_eq!(result["code"], "load_not_taken", "{ended}");
    assert_eq!(result["end"], "unknown");
    assert_eq!(result["restarted"], true);
    assert!(result["text"]["tr"].as_str().unwrap().contains("dakika"));
    let events = p.events().await;
    assert!(events.contains(&"load.unknown".into()), "{events:?}");
    let topics = p.topics();
    assert!(topics.len() > 2 && topics[1..].iter().all(|t| t == "cmd/restart"));
    assert_eq!(p.board.state.lock().unwrap().elf, OLD.repeat(32));

    // The next load takes the place of the program that waits.
    p.board.set(|s| s.loading = LoadTrouble::None);
    assert_eq!(p.load().await["result"]["end"], "done");
}

/// The key of the vault has signed all three commands, each for this board and this job.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_board_with_another_key_is_neither_restarted_nor_confirmed() {
    let stranger = |s: &mut NodeState| s.trust.as_mut().unwrap().key[40] ^= 1;
    let p = Plant::new(NodeState::filling(), quick()).await;
    let job = p.begin().await;
    p.ready(&job).await;
    p.board.set(stranger);
    assert_eq!(p.say("restart", &job).await.status, 204);
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_refused_signature", "{ended}");
    assert_eq!(ended["result"]["end"], "unchanged");
    assert_eq!(p.topics(), COMMANDS[..2]);
    assert_eq!(p.running().await, 1);

    let p = Plant::new(NodeState::filling(), quick()).await;
    let job = p.begin().await;
    p.ready(&job).await;
    // The word is sent as soon as the new program shows itself.
    p.board.set(|s| s.loading = LoadTrouble::Flooded);
    assert_eq!(p.say("restart", &job).await.status, 204);
    p.job(&job, |j| j["step"] == "confirming").await;
    p.board.set(|s| {
        s.loading = LoadTrouble::None;
        s.taken += 1;
    });
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_not_confirmed", "{ended}");
    assert_eq!(ended["result"]["end"], "unknown");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refusal_of_the_board_is_reported_and_not_tried_in_another_way() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    p.board.set(|s| s.trust.as_mut().unwrap().key[40] ^= 1);
    let job = p.begin().await;
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_refused_signature", "{ended}");
    assert_eq!(ended["result"]["end"], "unchanged");
    assert_eq!(p.topics(), COMMANDS[..1]);
    assert_eq!(p.events().await, ["load.failed"]);
    // The certificate of another server: the board does not even ask for the file.
    p.trust().await;
    p.board
        .set(|s| s.trust.as_mut().unwrap().certificate = "ab".repeat(32));
    let job = p.begin().await;
    let ended = p.ended(&job).await;
    assert_eq!(ended["result"]["code"], "load_refused_download", "{ended}");
    assert_eq!(p.running().await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn of_two_loads_at_the_same_time_one_is_refused() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let both = tokio::join!(p.start(&p.new, json!({})), p.start(&p.new, json!({})));
    let (mut first, mut second) = both;
    if first.status != 200 {
        std::mem::swap(&mut first, &mut second);
    }
    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(
        (second.status, &second.body["code"]),
        (409, &json!("load_busy"))
    );
    assert_eq!(p.doubts(&p.new).await, ["load_busy"]);
    let job = first.body["id"].as_str().unwrap();
    p.ready(job).await;
    // Two windows, two clicks: the second one changes nothing.
    let both = tokio::join!(p.say("restart", job), p.say("restart", job));
    let mut answers = [both.0.status, both.1.status];
    answers.sort();
    assert_eq!(answers, [204, 409]);
    assert_eq!(p.ended(job).await["result"]["end"], "done");
    assert_eq!(p.topics(), COMMANDS);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_device_that_is_changed_during_the_checks_is_not_loaded() {
    let p = Plant::new(NodeState::filling(), quick()).await;
    let path = format!("/devices/{}", p.id);
    let devices = p.server.get("/devices").await.body;
    let mut device = devices.as_array().unwrap()[0].clone();
    for delay in 0..24 {
        device["name"] = json!(format!("Boş kart {delay}"));
        let change = async {
            sleep(Duration::from_millis(delay)).await;
            p.server.send("PUT", &path, device.clone()).await
        };
        let (begun, changed) = tokio::join!(p.start(&p.new, json!({})), change);
        // The typed name belongs to the record that the person saw. Either the load begins
        // and the record stays, or the other way round.
        let both = (begun.status, changed.status);
        assert!(
            matches!(both, (200, 409) | (409 | 422, 200)),
            "{delay} ms: {both:?} {}",
            begun.body
        );
        if let Some(job) = begun.body["id"].as_str() {
            assert_eq!(changed.body["code"], "load_busy");
            p.say("stop", job).await;
            p.ended(job).await;
            p.board.set(|s| s.taken = 0);
        }
        device["name"] = json!(NAME);
        while p.server.send("PUT", &path, device.clone()).await.status != 200 {
            sleep(Duration::from_millis(20)).await;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_board_without_a_way_back_needs_one_more_yes() {
    let p = Plant::new(NodeState::small(), quick()).await;
    let look = p.look(&p.new).await;
    assert_eq!(
        (&look["doubts"], &look["can_return"]),
        (&json!([]), &json!(false))
    );
    assert_eq!(look["program"]["project"], "dolum");
    let refused = p.start(&p.new, json!({})).await;
    assert_eq!(refused.body["code"], "load_no_return", "{}", refused.body);
    assert!(p.topics().is_empty());

    // The job has room for 96 bytes, and the name of such a program is that of its file.
    let long = format!("{}.bin", "u".repeat(100));
    let long = p.store(&[(&long, &program("esp8266", "77"))]).await;
    let refused = p.start(&long, json!({ "no_return": true })).await;
    assert_eq!(refused.body["code"], "load_invalid", "{}", refused.body);
    assert_eq!(p.server.get("/jobs").await.body, json!([]), "nothing began");

    let begun = p.start(&p.new, json!({ "no_return": true })).await;
    assert_eq!(begun.body["result"]["can_return"], false, "{}", begun.body);
    let job = begun.body["id"].as_str().unwrap();
    p.ready(job).await;
    p.say("restart", job).await;
    let ended = p.ended(job).await;
    assert_eq!(ended["result"]["end"], "done", "{ended}");
    assert_eq!(p.topics(), COMMANDS[..2], "there is nothing to confirm");
    assert_eq!(p.running().await, 2);
}
