//! The server ends in the middle of a load. The next one says what it knows, and no more.

use std::{sync::Arc, time::Duration};

use otc_sim::mqtt::{LoadTrouble, NodeState};
use serde_json::Value;
use tokio::{runtime::Runtime, task::spawn_blocking};

use crate::{
    common::{Server, no_cards},
    plant::*,
};

/// The plant goes on while its server, which has a runtime of its own, goes away.
async fn plant() -> (Plant, Runtime) {
    let runtime = Runtime::new().unwrap();
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let server = runtime.spawn(Server::start_at(dir, no_cards(), quick()));
    let p = Plant::on(server.await.unwrap(), NodeState::filling()).await;
    (p, runtime)
}

/// Ends the server as a power cut does, and starts the next one on the same data.
async fn restart(p: &mut Plant, old: Option<Runtime>) {
    if let Some(old) = old {
        spawn_blocking(|| old.shutdown_timeout(Duration::from_secs(5)))
            .await
            .unwrap();
    }
    let dir = p.server.dir.clone();
    p.server = Server {
        cookie: p.server.cookie.clone(),
        ..Server::start_at(dir, no_cards(), quick()).await
    };
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn before_the_restart_nothing_has_changed() {
    let (mut p, runtime) = plant().await;
    let job = p.begin().await;
    p.ready(&job).await;
    restart(&mut p, Some(runtime)).await;

    let ended = p.ended(&job).await;
    assert_eq!(ended["state"], "failed");
    let result = &ended["result"];
    assert_eq!(
        (&result["end"], &result["code"]),
        (&"unchanged".into(), &"load_interrupted".into())
    );
    assert_eq!(p.running().await, 1);
    assert_eq!(p.audit().await, ["load.start", "load.failed"]);
    // The old word does not count any more, and nobody has said it instead of the person.
    assert_eq!(p.say("restart", &job).await.status, 404);
    assert_eq!(p.topics(), ["cmd/load"]);
    assert_eq!(p.board.state.lock().unwrap().elf, OLD.repeat(32));

    // Whoever begins again passes every gate again, with a number that the board takes.
    p.server.wait("/network", |n| n["running"] == true).await;
    assert_eq!(p.load().await["result"]["end"], "done");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn after_the_restart_nobody_claims_to_know() {
    let (mut p, runtime) = plant().await;
    p.board.set(|s| s.loading = LoadTrouble::StaysAway);
    let job = p.begin().await;
    p.ready(&job).await;
    p.say("restart", &job).await;
    p.job(&job, |j| j["result"]["restarted"] == true).await;
    for _ in 0..100 {
        if p.topics().len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    restart(&mut p, Some(runtime)).await;

    let ended = p.ended(&job).await;
    assert_eq!(ended["state"], "failed");
    assert_eq!(ended["result"]["end"], "unknown", "{ended}");
    assert_eq!(ended["result"]["code"], "load_interrupted");
    let path = format!("/devices/{}/running", p.id);
    assert_eq!(p.server.get(&path).await.body["elf"], Value::Null);
    let closed = ["load.start", "load.restart", "load.failed"];
    assert_eq!(p.audit().await, closed);

    // It is said once, and nothing is ever repeated by itself.
    restart(&mut p, None).await;
    assert_eq!(p.audit().await, closed);
    let told = p.events().await;
    assert_eq!(told.iter().filter(|k| *k == "load.unknown").count(), 1);
    assert_eq!(p.topics(), ["cmd/load", "cmd/restart"]);
}
