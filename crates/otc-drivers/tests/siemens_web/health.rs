//! Mode, hardware status, alarms and what an old CPU cannot tell.

use otc_core::{Condition, Driver, DriverError, RunMode, Severity};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::siemens_web::{Alarm, Family};

use super::plant::*;

fn alarm(number: u32, is_active: bool, text: &str) -> Alarm {
    Alarm {
        number,
        is_active,
        text: text.into(),
    }
}

#[tokio::test]
async fn a_running_cpu_is_well() {
    let line = start(cpu(Family::S71500, 42)).await;
    let report = look(&line).await;
    assert_eq!(
        (report.condition, report.mode),
        (Condition::Ok, RunMode::Run)
    );
    assert_eq!(codes(&report), [""; 0]);
    let metrics: Vec<_> = report
        .metrics
        .iter()
        .map(|m| (m.id.as_str(), m.value, m.unit.as_str()))
        .collect();
    assert_eq!(
        metrics,
        [
            ("scan_time", 4.0, "ms"),
            ("scan_time_min", 1.0, "ms"),
            ("scan_time_max", 12.5, "ms"),
            ("load_memory_used", 25.0, "%"),
            ("memory_card_worn", 2.0, "%"),
        ]
    );
    line.assert_tidy();
}

#[tokio::test]
async fn every_mode_is_reported_and_none_is_guessed() {
    let line = start(cpu(Family::S71500, 42)).await;
    for (text, mode, condition) in [
        ("run", RunMode::Run, Condition::Ok),
        ("stop", RunMode::Stop, Condition::Warning),
        ("stop_self_init", RunMode::Stop, Condition::Warning),
        ("startup", RunMode::Startup, Condition::Ok),
        ("hold", RunMode::Pause, Condition::Warning),
        ("remote_unknown", RunMode::Unknown, Condition::Unknown),
        ("unknown", RunMode::Unknown, Condition::Unknown),
        ("something_new", RunMode::Unknown, Condition::Unknown),
    ] {
        line.change(|s| s.mode = text.into());
        let report = look(&line).await;
        assert_eq!((report.mode, report.condition), (mode, condition), "{text}");
        let is_named = mode == RunMode::Unknown;
        assert_eq!(codes(&report).contains(&"operating_mode"), is_named);
        if is_named {
            assert!(find(&report, "operating_mode").text.en.contains(text));
        }
    }
}

#[tokio::test]
async fn a_stop_comes_with_the_switch_and_the_newest_events() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| {
        (s.mode, s.selector) = ("stop".into(), "stop".into());
        s.buffer = (1..=9).map(|n| format!("event {n}")).collect();
    });
    let report = look(&line).await;
    assert_eq!(find(&report, "mode_selector").severity, Severity::Info);
    let events: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "2:16385")
        .collect();
    assert_eq!(events.len(), 5);
    assert!(events[0].text.tr.ends_with("event 1"));
    assert!(events.iter().all(|e| e.severity == Severity::Info));
}

#[tokio::test]
async fn alarms_count_while_they_are_active() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| s.alarms = vec![alarm(37, false, "Kapak açıktı")]);
    let report = look(&line).await;
    assert_eq!((report.condition, codes(&report).len()), (Condition::Ok, 0));

    line.change(|s| s.alarms.push(alarm(38, true, "Yağ basıncı düşük\u{202e}")));
    let report = look(&line).await;
    assert_eq!(report.condition, Condition::Warning);
    let found = find(&report, "alarm.38");
    assert_eq!(found.severity, Severity::Warning);
    assert_eq!(found.text.tr, "Alarm 38: Yağ basıncı düşük");
    assert!(!codes(&report).contains(&"alarm.37"));

    // The project may have no text for it.
    line.change(|s| s.alarms = vec![alarm(39, true, " ")]);
    assert_eq!(find(&look(&line).await, "alarm.39").text.en, "Alarm 39");

    line.change(|s| s.alarms = (0..60).map(|n| alarm(n, true, "x")).collect());
    let report = look(&line).await;
    let more = find(&report, "more_alarms");
    assert!(more.text.en.contains("60") && more.text.en.contains("50"));
}

/// The very first look counts too: OTCenter may have been started again since the alarm.
#[tokio::test]
async fn an_alarm_out_of_sight_is_not_over() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| s.alarms = (0..60).map(|n| alarm(n, true, "x")).collect());
    let report = look(&line).await;
    find(&report, "more_alarms");
    assert_eq!(report.unjudged, ["alarm."]);
    assert!(report.leaves_open("alarm.700"));

    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| {
        let refused = vec![3, 3];
        s.failing.insert("Alarms.Browse".into(), refused);
    });
    let report = look(&line).await;
    find(&report, "not_read.alarms");
    for code in ["alarm.700", "more_alarms"] {
        assert!(report.leaves_open(code), "{code}");
    }

    // A whole list decides about all of them.
    line.change(|s| s.alarms = vec![alarm(5, true, "x")]);
    let report = look(&line).await;
    find(&report, "alarm.5");
    assert_eq!(report.unjudged, [""; 0]);
}

#[tokio::test]
async fn the_hardware_status_decides_about_a_fault() {
    let line = start(cpu(Family::G2, 41)).await;
    for (own, below, condition, code) in [
        ("good", "error", Condition::Warning, "status_subordinate"),
        ("error", "good", Condition::Fault, "status.error"),
        (
            "maintenance_required",
            "good",
            Condition::Warning,
            "status.maintenance_required",
        ),
        (
            "maintenance_demanded",
            "good",
            Condition::Warning,
            "status.maintenance_demanded",
        ),
        (
            "something_new",
            "good",
            Condition::Ok,
            "status.something_new",
        ),
        (
            "not_reachable",
            "unknown",
            Condition::Warning,
            "status.not_reachable",
        ),
    ] {
        line.change(|s| {
            s.hardware = (own.into(), below.into());
            s.messages = vec!["Module removed".into()];
        });
        let report = look(&line).await;
        assert_eq!(report.condition, condition, "{own}/{below}");
        find(&report, code);
        assert_eq!(find(&report, "message").text.en, "Module removed");
        // Only a word about the hardware itself ends an error.
        let is_open = matches!(own, "error" | "something_new" | "not_reachable");
        assert_eq!(report.leaves_open("status.error"), is_open, "{own}");
        let is_open = below == "unknown";
        assert_eq!(report.leaves_open("status_subordinate"), is_open, "{below}");
    }
}

#[tokio::test]
async fn what_cannot_be_read_neither_hides_the_mode_nor_passes_for_good_news() {
    let line = start(cpu(Family::S71500, 42)).await;
    for (method, form, words, code, open) in [
        (
            "Modules.ReadStatus",
            "[]",
            "hardware status",
            "not_read.status",
            ["status.error", "status_subordinate"],
        ),
        (
            "Alarms.Browse",
            r#"{"entries":[{}],"count_current":1}"#,
            "alarms",
            "not_read.alarms",
            ["alarm.37", "more_alarms"],
        ),
    ] {
        line.change(|s| s.alarms = vec![alarm(37, true, "x")]);
        assert_eq!(look(&line).await.unjudged, [""; 0]);
        for is_busy in [true, false] {
            line.change(|s| {
                if is_busy {
                    s.failing.insert(method.into(), vec![3, 3]);
                } else {
                    s.raw.insert(method.into(), form.into());
                }
            });
            let report = look(&line).await;
            assert_eq!(
                (report.mode, report.condition),
                (RunMode::Run, Condition::Warning)
            );
            assert!(find(&report, code).text.en.contains(words));
            assert!(open.iter().all(|code| report.leaves_open(code)));
            line.change(|s| s.raw.clear());
        }
    }
    line.change(|s| s.alarms.clear());
    assert_eq!(look(&line).await.condition, Condition::Ok);
    line.assert_tidy();
}

#[tokio::test]
async fn a_new_form_of_a_side_matter_does_not_hide_a_stop() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| {
        s.mode = "stop".into();
        for (method, answer) in [
            ("Plc.ReadModeSelectorState", "7"),
            ("Plc.ReadLoadMemoryInformation", r#"{"load_memory":{}}"#),
            ("Plc.ReadRuntimeInformation", "{}"),
            ("Project.ReadLanguages", "7"),
            ("DiagnosticBuffer.Browse", r#"{"entries":[{}]}"#),
        ] {
            s.raw.insert(method.into(), answer.into());
        }
    });
    let report = look(&line).await;
    assert_eq!(
        (report.mode, report.condition),
        (RunMode::Stop, Condition::Warning)
    );
    assert_eq!((codes(&report), report.metrics.len()), (vec![], 0));
    line.assert_tidy();
}

#[tokio::test]
async fn an_unread_redundancy_is_not_taken_for_a_good_one() {
    let line = start(cpu(Family::Redundant, 42)).await;
    line.change(|s| {
        s.mode = "run_redundant".into();
        s.failing
            .insert("Redundancy.ReadSystemState".into(), vec![2]);
    });
    let report = look(&line).await;
    assert_eq!(report.condition, Condition::Warning);
    let unread = find(&report, "not_read.redundancy");
    assert!(unread.text.tr.starts_with("Yedeklilik durumu"));
    assert_eq!(report.unjudged, ["not_redundant"]);
}

#[tokio::test]
async fn unread_access_control_is_not_taken_for_switched_on() {
    let line = start(cpu(Family::S71500, 42)).await;
    assert_eq!(look(&line).await.unjudged, [""; 0]);
    line.change(|s| {
        s.raw.insert("Api.GetAuthenticationMode".into(), "7".into());
    });
    let report = look(&line).await;
    assert_eq!(codes(&report), [""; 0]);
    assert_eq!(report.unjudged, ["access_control_off"]);
}

#[tokio::test]
async fn old_cpus_tell_what_they_can() {
    for (family, version) in [(Family::S71500, 28), (Family::S71200, 45)] {
        let line = start(cpu(family, version)).await;
        let report = look(&line).await;
        assert_eq!(report.condition, Condition::Reachable);
        assert_eq!(report.mode, RunMode::Unknown);
        // Without use for the password it is not sent.
        assert_eq!(line.called(), ["Api.Browse"]);
    }
    for (family, version) in [
        (Family::S71500, 29),
        (Family::S71500, 30),
        (Family::S71500, 31),
        (Family::S71500, 40),
        (Family::G2, 10),
        (Family::Redundant, 40),
    ] {
        let line = start(cpu(family, version)).await;
        line.change(|s| s.mode = "stop".into());
        let report = look(&line).await;
        let got = (report.mode, report.condition);
        assert_eq!(got, (RunMode::Stop, Condition::Warning), "{version}");
    }
}

#[tokio::test]
async fn each_cpu_of_a_redundant_pair_is_asked_by_its_own_number() {
    for (side, hwid) in [(1, "65149"), (2, "65349")] {
        let line = start(cpu(Family::Redundant, 42)).await;
        line.change(|s| {
            s.side = side;
            s.mode = "run_redundant".into();
        });
        let report = look(&line).await;
        assert_eq!(
            (report.condition, report.mode),
            (Condition::Ok, RunMode::Run)
        );
        let bodies = line.bodies().concat();
        let status = format!(r#""method":"Modules.ReadStatus","params":{{"hwid":{hwid},"#);
        let mode =
            format!(r#""method":"Plc.ReadOperatingMode","params":{{"redundancy_id":{side}}}"#);
        assert!(
            bodies.contains(&status) && bodies.contains(&mode),
            "{bodies}"
        );

        line.change(|s| {
            s.mode = "run".into();
            s.system_state = "run_solo".into();
        });
        let report = look(&line).await;
        assert_eq!(report.condition, Condition::Warning);
        assert!(find(&report, "not_redundant").text.tr.contains("run_solo"));
    }
}

#[tokio::test]
async fn a_cpu_that_is_neither_of_the_pair_is_not_asked_further() {
    let line = start(cpu(Family::Redundant, 42)).await;
    let pair = "Redundancy.ReadSystemInformation";
    line.change(|s| {
        let answer = r#"{"connected_redundancy_id":3}"#;
        s.raw.insert(pair.into(), answer.into());
    });
    let error = SiemensWebDriver.health(&line.ep).await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
    let called = line.called();
    assert_eq!(called[called.len() - 2..], [pair, "Api.Logout"]);
    line.assert_tidy();
}

#[tokio::test]
async fn weak_protection_of_the_cpu_is_pointed_out() {
    let state = cpu(Family::S71500, 42);
    let rights = ["read_diagnostics", "write_value", "change_operating_mode"];
    let line = start(state.with_user("admin", "a", &rights)).await;
    line.change(|s| (s.is_open, s.password_warning) = (true, true));
    let ep = with_account(&line.ep, "admin", "a");
    let report = SiemensWebDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Warning);
    let severity = |code| find(&report, code).severity;
    assert_eq!(severity("access_control_off"), Severity::Warning);
    assert_eq!(severity("password_expires"), Severity::Warning);
    assert_eq!(severity("account_rights"), Severity::Info);
    let named = &find(&report, "account_rights").text.en;
    assert!(
        named.contains("(change_operating_mode, write_value)"),
        "{named}"
    );
}

#[tokio::test]
async fn a_look_is_small_and_uses_one_connection() {
    let line = start(cpu(Family::S71500, 42)).await;
    look(&line).await;
    assert_eq!((line.sim.requests(), line.connections()), (5, 1));
    // Before V4.1 the CPU ends the connection after each answer.
    let line = start(cpu(Family::S71500, 40)).await;
    look(&line).await;
    assert_eq!((line.sim.requests(), line.connections()), (5, 5));
}
