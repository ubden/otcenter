//! Putting a program back into one runtime, and every reason not to.

use std::time::Duration;

use otc_core::{
    Capture, Driver, DriverError, DriverResult, Endpoint, MaintenancePermit, PermitGates, Progress,
    Writer,
};
use otc_drivers::node_red::{NodeRedDriver, writer::NodeRedWriter};
use otc_sim::{Sim, node_red::*};
use serde_json::{Value, json};

use super::plant::*;

const DEPLOY: &str = "POST /flows";

fn permit() -> MaintenancePermit {
    MaintenancePermit::issue(PermitGates {
        job_id: "j".into(),
        device_id: "d".into(),
        typed_name_matches: true,
        safety_acknowledged: true,
        current_state_saved: true,
        identity_matches: true,
        no_safety_program: true,
    })
    .unwrap()
}

/// A runtime whose account may write, a backup of it, and a change made afterwards.
async fn changed_line() -> (Sim<NodeRed>, Endpoint, Capture) {
    let (sim, ep) = line().await;
    sim.device
        .with(|r| r.users[0].permissions = vec!["*".into()]);
    let progress = Progress::silent();
    let capture = NodeRedDriver.capture(&ep, &progress).await.unwrap();
    sim.device
        .with(|r| r.edit("d100000000000003", "func", "return null;"));
    (sim, ep, capture)
}

fn rev(sim: &Sim<NodeRed>) -> String {
    sim.device.with(|r| r.rev())
}

async fn restore(ep: &Endpoint, capture: &Capture, rev: &str) -> DriverResult<()> {
    restore_and_ask(ep, capture, rev).await.map(|_| ())
}

/// Also what is left to a person afterwards.
async fn restore_and_ask(
    ep: &Endpoint,
    capture: &Capture,
    rev: &str,
) -> DriverResult<Option<String>> {
    let writer = NodeRedWriter::new(rev).with_settle_time(Duration::ZERO);
    let (permit, progress) = (permit(), Progress::silent());
    writer.restore(ep, capture, &permit, &progress).await?;
    Ok(writer.afterwards().map(|t| t.en))
}

fn why(result: DriverResult<()>) -> String {
    match result {
        Err(DriverError::Precondition(why) | DriverError::Protocol(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_saved_program_comes_back_and_is_checked() {
    let (sim, ep, capture) = changed_line().await;
    let saved: Value = serde_json::from_slice(&capture.artifacts[0].bytes).unwrap();
    sim.device.with(|r| r.run = Run::Safe);
    restore(&ep, &capture, &rev(&sim)).await.unwrap();
    assert_eq!(Value::from(sim.device.with(|r| r.flows.clone())), saved);
    assert!(sim.device.with(|r| r.is_running()));

    let seen = sim.device.seen();
    let at = seen
        .iter()
        .position(|s| s.method == "POST" && s.path == "/flows")
        .unwrap();
    assert_eq!(seen[at].headers["node-red-api-version"], "v2");
    let body: Value = serde_json::from_slice(&seen[at].body).unwrap();
    assert!(body["rev"].as_str().is_some_and(|r| !r.is_empty()));
    // Read back afterwards, then the token that can write is given up.
    let after: Vec<String> = requests(&sim)[at + 1..].to_vec();
    assert_eq!(
        after,
        [
            "GET /flows",
            "GET /nodes",
            "GET /flows/state",
            "POST /auth/revoke"
        ]
    );
    // Only the one of the driver is left, and it can only read.
    assert_eq!(sim.device.with(|r| r.live_tokens()), 1);
    // The other one could change the program, but not install modules.
    let asked = seen.iter().filter(|s| s.path == "/auth/token");
    let scopes: Vec<String> = asked.map(|s| s.form()["scope"].clone()).collect();
    assert_eq!(scopes, ["read", "read flows.write"]);
}

#[tokio::test]
async fn an_account_that_may_only_change_flows_is_enough() {
    let (sim, ep, capture) = changed_line().await;
    sim.device
        .with(|r| r.users[0].permissions = vec!["read".into(), "flows.write".into()]);
    restore(&ep, &capture, &rev(&sim)).await.unwrap();
}

#[tokio::test]
async fn a_conflict_stops_the_restore() {
    let (sim, ep, capture) = changed_line().await;
    let theirs = vec![json!({"id": "x", "type": "tab", "label": "theirs"})];
    sim.device.with(|r| r.rival = Some(theirs.clone()));
    let why = why(restore(&ep, &capture, &rev(&sim)).await);
    assert!(why.contains("somebody else has deployed"), "{why}");
    assert_eq!(sim.device.with(|r| r.flows.clone()), theirs);
    assert_eq!(count(&sim, DEPLOY), 1);
    assert_eq!(count(&sim, "POST /auth/revoke"), 1);
}

#[tokio::test]
async fn nothing_is_written_over_a_program_that_was_not_saved() {
    let (sim, ep, capture) = changed_line().await;
    let saved = rev(&sim);
    sim.device
        .with(|r| r.edit("d100000000000003", "func", "return [msg];"));
    for old in [saved.as_str(), ""] {
        let why = why(restore(&ep, &capture, old).await);
        assert!(why.contains("back it up again"), "{why}");
    }
    assert_eq!(count(&sim, DEPLOY), 0);
}

#[tokio::test]
async fn a_missing_module_is_named_before_anything_is_written() {
    let (sim, ep, capture) = changed_line().await;
    sim.device.with(|r| r.uninstall("node-red-dashboard"));
    let why = why(restore(&ep, &capture, &rev(&sim)).await);
    assert!(why.contains("ui_gauge (node-red-dashboard 3.6.6)"), "{why}");
    assert_eq!(count(&sim, DEPLOY), 0);
}

#[tokio::test]
async fn an_accepted_program_that_does_not_start_is_told_to_a_person() {
    // Flows that somebody has stopped stay stopped; safe mode normally ends.
    for (run, never_starts, words) in [
        (Run::Stop, false, "stopped"),
        (Run::Safe, true, "safe mode"),
    ] {
        let (sim, ep, capture) = changed_line().await;
        sim.device.with(|r| {
            r.run = run;
            r.never_starts = never_starts;
        });
        let left = restore_and_ask(&ep, &capture, &rev(&sim)).await.unwrap();
        let left = left.unwrap();
        assert!(
            left.contains("does not run") && left.contains(words),
            "{left}"
        );
        assert_eq!(count(&sim, DEPLOY), 1);
    }
}

#[tokio::test]
async fn an_unclear_answer_is_not_repeated() {
    let (sim, ep, capture) = changed_line().await;
    let cut = "HTTP/1.1 200 OK\r\nContent-Length: 80\r\n\r\n{\"re";
    sim.device.with(|r| r.raw.insert(DEPLOY.into(), cut.into()));
    let result = restore(&ep, &capture, &rev(&sim)).await;
    assert!(result.as_ref().is_err_and(|e| !e.is_transient()));
    let why = why(result);
    assert!(why.contains("not known whether"), "{why}");
    assert_eq!(count(&sim, DEPLOY), 1);
}

#[tokio::test]
async fn every_other_answer_says_what_is_known_about_the_program() {
    for (status, body, words) in [
        ("413 Payload Too Large", "<html>", "apiMaxLength"),
        ("401 Unauthorized", "Unauthorized", "nothing was written"),
        ("403 Forbidden", "Forbidden", "nothing was written"),
        ("400 Bad Request", "{}", "not known whether"),
        ("500 Internal Server Error", "", "not known whether"),
        ("200 OK", "<html>", "not known whether"),
        ("200 OK", "{}", "not known whether"),
        ("204 No Content", "", "not known whether"),
    ] {
        let (sim, ep, capture) = changed_line().await;
        let length = body.len();
        let raw = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n\r\n{body}");
        sim.device.with(|r| r.raw.insert(DEPLOY.into(), raw.into()));
        let error = restore(&ep, &capture, &rev(&sim)).await.unwrap_err();
        assert!(!error.is_transient() && error != DriverError::Auth);
        assert!(error.to_string().contains(words), "{status}: {error}");
        assert_eq!(count(&sim, DEPLOY), 1);
    }
}

#[tokio::test]
async fn an_old_runtime_cannot_confirm_that_the_program_runs() {
    let (sim, ep, capture) = changed_line().await;
    sim.device.with(|r| r.version = "2.2.2".into());
    let old = rev(&sim);
    let left = restore_and_ask(&ep, &capture, &old).await.unwrap();
    assert!(left.unwrap().contains("older than 3"));
    assert_ne!(rev(&sim), old, "it is there all the same");
}

#[tokio::test]
async fn nothing_is_written_where_no_program_was_loaded() {
    let (sim, ep, capture) = changed_line().await;
    sim.device.with(|r| r.is_loaded = false);
    let why = why(restore(&ep, &capture, &rev(&sim)).await);
    assert!(why.contains("could not load its program"), "{why}");
    assert_eq!(count(&sim, DEPLOY), 0);
}

#[tokio::test]
async fn an_active_project_is_left_alone() {
    let (sim, ep, capture) = changed_line().await;
    sim.device.with(|r| r.project = Some("dolum".into()));
    let why = why(restore(&ep, &capture, &rev(&sim)).await);
    assert!(why.contains("project"), "{why}");
    assert_eq!(count(&sim, DEPLOY), 0);
}

#[tokio::test]
async fn an_account_that_may_only_read_cannot_restore() {
    let (sim, ep, capture) = changed_line().await;
    sim.device
        .with(|r| r.users[0].permissions = vec!["read".into()]);
    for _ in 0..3 {
        let got = restore(&ep, &capture, &rev(&sim)).await;
        assert_eq!(got, Err(DriverError::Auth));
    }
    // One sign-in of the backup, one for the restore. Reading still works.
    assert_eq!(count(&sim, "POST /auth/token"), 2);
    assert!(NodeRedDriver.health(&ep).await.is_ok());
    assert_eq!(count(&sim, "POST /auth/token"), 2);
}

#[tokio::test]
async fn a_backup_without_flows_is_refused() {
    let (sim, ep, mut capture) = changed_line().await;
    let before = sim.requests();
    for bytes in [&b"[]"[..], b"{}", b"[{", b""] {
        capture.artifacts[0].bytes = bytes.to_vec();
        let why = why(restore(&ep, &capture, &rev(&sim)).await);
        assert!(why.contains("no readable flows"), "{why}");
    }
    assert_eq!(sim.requests(), before);
}

#[test]
fn the_operator_is_warned_in_both_languages() {
    let writer = NodeRedWriter::new("r");
    assert_eq!(writer.driver_id(), "node-red");
    let warnings = writer.warnings();
    assert!(warnings.iter().any(|w| w.en.contains("outputs can switch")));
    assert!(warnings.iter().all(|w| !w.tr.is_empty()));
}
