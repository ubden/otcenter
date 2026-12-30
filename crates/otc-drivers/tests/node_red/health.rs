//! Every finding, and that it goes away again.

use otc_core::{Condition, Driver, DriverError, Progress, RunMode, Severity};
use otc_drivers::node_red::NodeRedDriver;
use otc_sim::node_red::*;
use serde_json::json;

use super::plant::*;

#[tokio::test]
async fn a_well_set_up_runtime_is_well() {
    let (_sim, ep) = line().await;
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), [""; 0]);
    assert_eq!(report.unjudged, [""; 0]);
    assert_eq!(
        (report.condition, report.mode),
        (Condition::Ok, RunMode::Unknown)
    );
    let metrics: Vec<_> = report
        .metrics
        .iter()
        .map(|m| (m.id.as_str(), m.value, m.unit.as_str()))
        .collect();
    assert_eq!(
        metrics,
        [
            ("memory_used", 94.0, "MB"),
            ("memory_free", 512.0, "MB"),
            ("load", 0.12, ""),
            ("uptime", 86_400.0, "s"),
        ]
    );
}

#[tokio::test]
async fn an_open_editor_is_found_without_an_account() {
    let (sim, ep) = start(Runtime::default()).await;
    let ep = without_account(&ep);
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Fault);
    let open = find(&report, "nodered.open");
    assert_eq!(open.severity, Severity::Fault);
    assert!(open.text.tr.contains("adminAuth") && open.text.en.contains("adminAuth"));
    // Closed: no fault any more, but nothing else can be said either.
    sim.device.with(|r| r.door = Door::Password);
    assert!(NodeRedDriver.health(&ep).await.is_err());
}

#[tokio::test]
async fn strangers_who_may_write_are_found_without_an_account() {
    let (sim, ep) = line().await;
    let guest = without_account(&ep);
    for (rights, is_fault) in [
        (vec!["read"], false),
        (vec!["*"], true),
        (vec!["read", "flows.write"], true),
        (vec!["settings.read", "context.write"], true),
        (vec!["*.read"], false),
    ] {
        let rights: Vec<String> = rights.into_iter().map(str::to_owned).collect();
        sim.device.with(|r| r.strangers = Some(rights.clone()));
        let found = match NodeRedDriver.health(&guest).await {
            Ok(report) => codes(&report).contains(&"nodered.write"),
            Err(_) => false,
        };
        assert_eq!(found, is_fault, "{rights:?}");
    }
}

/// What is known without a password must not disappear behind a wrong one.
#[tokio::test]
async fn a_fault_at_the_door_is_shown_even_if_the_sign_in_fails() {
    let (sim, ep) = line().await;
    sim.device.with(|r| r.strangers = Some(vec!["*".into()]));
    let report = NodeRedDriver
        .health(&with_password(ep, "yanlis"))
        .await
        .unwrap();
    assert_eq!(codes(&report), ["nodered.write", "nodered.unchecked"]);
    assert_eq!(report.condition, Condition::Fault);
    // What lies behind the door is not over because nobody got in.
    for code in [
        "nodered.unsupported",
        "nodered.not_loaded",
        "nodered.stopped",
        "nodered.safe",
        "nodered.missing_types.ui_gauge",
        "nodered.memory",
    ] {
        assert!(report.leaves_open(code), "{code}");
    }
    assert!(!report.leaves_open("nodered.open") && !report.leaves_open("nodered.plain"));
}

#[tokio::test]
async fn missing_node_types_are_a_fault_although_the_state_says_start() {
    let (sim, ep) = line().await;
    let gone = sim.device.with(|r| r.uninstall("node-red-dashboard"));
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(
        codes(&report),
        [
            "nodered.missing_types.ui_gauge",
            "nodered.missing_types.ui_group",
            "nodered.missing_types.ui_tab"
        ]
    );
    let text = &find(&report, "nodered.missing_types.ui_group").text;
    assert!(text.en.contains(": ui_group."), "{text:?}");
    sim.device.with(|r| r.install(gone));
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Ok);

    // Installed, but it did not load. An error can arrive as an empty object.
    for error in [
        json!("Error: serialport"),
        json!({"code": "MODULE_NOT_FOUND"}),
        json!({}),
    ] {
        sim.device
            .with(|r| r.sets.last_mut().unwrap().err = Some(error));
        let report = NodeRedDriver.health(&ep).await.unwrap();
        let text = &find(&report, "nodered.missing_types.ui_gauge").text;
        assert!(text.tr.contains(": ui_gauge."), "{text:?}");
    }
    // Or it is switched off.
    sim.device.with(|r| {
        let set = r.sets.last_mut().unwrap();
        (set.err, set.enabled) = (None, false);
    });
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["nodered.missing_types.ui_gauge"]);
}

#[tokio::test]
async fn a_program_that_could_not_be_loaded_is_a_fault() {
    let (sim, ep) = line().await;
    sim.device.with(|r| r.is_loaded = false);
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["nodered.not_loaded"]);
    assert_eq!(report.condition, Condition::Fault);
    assert!(report.leaves_open("nodered.stopped"));
    assert!(report.leaves_open("nodered.missing_types.ui_gauge"));
    assert!(!report.leaves_open("nodered.memory"));
    // There is nothing to compare or to save, and the person learns why.
    let revision = NodeRedDriver.fingerprint(&ep).await.map(drop);
    let backup = NodeRedDriver.capture(&ep, &Progress::silent()).await;
    for result in [revision, backup.map(drop)] {
        assert!(
            matches!(&result, Err(DriverError::Precondition(why)) if why.contains("the editor")),
            "{result:?}"
        );
    }
}

/// `GET /flows/state` and `GET /diagnostics` came with version 3.
#[tokio::test]
async fn an_old_runtime_is_still_checked() {
    let (sim, ep) = line().await;
    sim.device.with(|r| {
        r.version = "2.2.2".into();
        r.limit = Limit::Old;
    });
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(
        codes(&report),
        [
            "nodered.unsupported",
            "nodered.state",
            "nodered.diagnostics"
        ]
    );
    assert_eq!(report.condition, Condition::Warning);
    for code in ["nodered.stopped", "nodered.safe", "nodered.memory"] {
        assert!(report.leaves_open(code), "{code}");
    }
    sim.device.with(|r| r.uninstall("node-red-dashboard"));
    let report = NodeRedDriver.health(&ep).await.unwrap();
    find(&report, "nodered.missing_types.ui_gauge");
}

/// An open editor stays the most important thing to say, also when the rest takes too long.
#[tokio::test]
async fn an_open_editor_is_reported_although_the_rest_is_silent() {
    let (sim, ep) = start(Runtime::default()).await;
    sim.device
        .with(|r| r.raw.insert("GET /flows".into(), Vec::new()));
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["nodered.open", "nodered.unchecked"]);
    let text = &find(&report, "nodered.unchecked").text;
    assert!(text.en.contains("did not answer in time"), "{text:?}");
}

#[tokio::test]
async fn stopped_flows_and_safe_mode_are_warnings() {
    let (sim, ep) = line().await;
    for (run, code) in [(Run::Stop, "nodered.stopped"), (Run::Safe, "nodered.safe")] {
        sim.device.with(|r| r.run = run);
        let report = NodeRedDriver.health(&ep).await.unwrap();
        assert_eq!(codes(&report), [code]);
        assert_eq!(report.condition, Condition::Warning);
    }
}

#[tokio::test]
async fn little_memory_and_commands_are_mentioned() {
    let (sim, ep) = line().await;
    sim.device.with(|r| {
        r.memory_free = 30 << 20;
        let command = json!({"id": "e1", "type": "exec", "z": "d100000000000001"});
        r.flows.push(command);
    });
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["nodered.exec", "nodered.memory"]);
    assert_eq!(find(&report, "nodered.exec").severity, Severity::Info);
    assert!(
        find(&report, "nodered.memory")
            .text
            .en
            .contains("30 MB of 1024 MB")
    );
}

#[tokio::test]
async fn without_diagnostics_there_are_no_numbers() {
    let (sim, ep) = line().await;
    sim.device.with(|r| r.diagnostics = false);
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["nodered.diagnostics"]);
    assert_eq!(report.unjudged, ["nodered.memory"]);
    assert!(report.metrics.is_empty());
    assert_eq!(report.condition, Condition::Ok);
    let identity = NodeRedDriver.identify(&ep).await.unwrap();
    assert_eq!(identity.firmware.as_deref(), Some("5.0.12"));
    assert!(identity.extra.is_empty());
}
