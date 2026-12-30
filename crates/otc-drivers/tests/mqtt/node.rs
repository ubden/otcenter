//! Boards with our own library.

use otc_core::{
    Condition, Confidence, Contact, Direction, Driver, DriverError, DriverResult, IoRange,
    IoReport, IoSource, RunMode,
};
use otc_drivers::mqtt::NodeDriver;
use otc_sim::mqtt::*;

use super::plant::*;

#[tokio::test]
async fn a_board_tells_who_it_is_and_what_it_runs() {
    let broker = open_broker().await;
    let node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    let id = NodeDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("esp32s3"));
    assert_eq!(id.serial.as_deref(), Some("34:85:18:00:11:22"));
    assert_eq!(id.firmware.as_deref(), Some("1.4.0"));
    assert_eq!(id.name.as_deref(), Some("dolum-olcum"));
    assert_eq!(id.extra["slot"], "ota_0");
    assert_eq!(id.vendor, None);

    let print = NodeDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(print.value, "3f".repeat(32));
    assert_eq!(print.confidence, Confidence::Exact);
    node.set(|s| (s.version, s.elf) = ("1.5.0".into(), "4e".repeat(32)));
    let asked = async || NodeDriver.fingerprint(&ep).await;
    answer(asked, |a| {
        a.as_ref().is_ok_and(|p| p.value == "4e".repeat(32))
    })
    .await
    .unwrap();

    for elf in ["", "zz", &"0".repeat(64)] {
        node.set(|s| s.elf = "4e".repeat(32));
        answer(asked, Result::is_ok).await.unwrap();
        node.set(|s| s.elf = elf.into());
        let refused = answer(asked, Result::is_err).await;
        assert!(matches!(refused, Err(DriverError::Unsupported(_))), "{elf}");
    }
}

#[tokio::test]
async fn pins_are_live_with_one_request_while_somebody_reads() {
    let broker = open_broker().await;
    let node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    let report = NodeDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(report.source, IoSource::Firmware);
    assert_eq!(report.points.len(), 8);
    assert_eq!(value(&report, "GPIO4"), Some(1.0));
    assert_eq!(value(&report, "GPIO25"), Some(0.0));
    // Switched-off input stage and bus lines have no value, not 0.
    assert_eq!(value(&report, "GPIO27"), None);
    assert_eq!(value(&report, "GPIO21"), None);
    let pressure = report
        .points
        .iter()
        .find(|p| p.address == "GPIO34")
        .unwrap();
    assert_eq!((pressure.value, pressure.analog), (Some(1650.0), true));
    assert_eq!((&*pressure.unit, &*pressure.label), ("mV", "Basınç"));
    assert_eq!(pressure.direction, Direction::Input);

    for on in [false, true, false] {
        let want = Some(f64::from(u8::from(on)));
        node.set(|s| s.pins[0].value = want);
        let range = [IoRange::new("GPIO4", 1)];
        let asked = async || NodeDriver.read_io(&ep, &range).await;
        let seen = |a: &DriverResult<IoReport>| a.as_ref().is_ok_and(|r| value(r, "GPIO4") == want);
        let report = answer(asked, seen).await.unwrap();
        assert_eq!(report.points.len(), 1);
        assert_eq!(value(&report, "GPIO4"), want);
    }
    assert_eq!(published(&broker).len(), 1, "one request is enough");
}

#[tokio::test]
async fn the_request_is_renewed_by_readers_and_by_nobody_else() {
    let broker = open_broker().await;
    let _node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    NodeDriver.read_io(&ep, &[]).await.unwrap();
    pause(8200).await;
    assert_eq!(published(&broker).len(), 1);
    NodeDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(published(&broker).len(), 2);
}

#[tokio::test]
async fn many_readers_share_connection_and_request() {
    let broker = open_broker().await;
    let _one = node(&broker, "dolum-1", NodeState::filling()).await;
    let _two = node(&broker, "dolum-2", NodeState::small()).await;
    let (a, b) = (endpoint(&broker, "dolum-1"), endpoint(&broker, "dolum-2"));
    let answers = tokio::join!(
        NodeDriver.read_io(&a, &[]),
        NodeDriver.read_io(&a, &[]),
        NodeDriver.read_io(&b, &[]),
        NodeDriver.health(&b),
        NodeDriver.identify(&a),
    );
    assert_eq!(answers.0.unwrap().points.len(), 8);
    assert_eq!(answers.1.unwrap().points.len(), 8);
    assert_eq!(answers.2.unwrap().points.len(), 1);
    assert!(answers.3.is_ok());
    assert!(answers.4.is_ok());
    assert_eq!(sign_ins(&broker), 1);
    assert_eq!(published(&broker).len(), 2);
}

#[tokio::test]
async fn a_lost_report_leads_to_a_new_full_one() {
    let broker = open_broker().await;
    let node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    NodeDriver.read_io(&ep, &[]).await.unwrap();
    node.set(|s| s.trouble = NodeTrouble::Loses);
    // Of two changes in a row one gets lost; the gap shows with the other.
    for (pin, on) in [(0, 0.0), (1, 1.0), (6, 1.0)] {
        node.set(|s| s.pins[pin].value = Some(on));
        pause(1100).await;
    }
    let read = async || NodeDriver.read_io(&ep, &[]).await.unwrap();
    let report = answer(read, |r| value(r, "GPIO25") == Some(1.0)).await;
    assert_eq!(value(&report, "GPIO4"), Some(0.0));
    assert_eq!(value(&report, "GPIO5"), Some(1.0));
    assert_eq!(published(&broker).len(), 2);
}

#[tokio::test]
async fn health_follows_the_fault_switch() {
    let broker = open_broker().await;
    let node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    // What the broker had stored is shown, but it is no verdict yet.
    let first = NodeDriver.health(&ep).await.unwrap();
    assert_eq!(first.condition, Condition::Unknown);
    assert_eq!(codes(&first), ["mqtt.retained"]);
    let metric = |id: &str| first.metrics.iter().find(|m| m.id == id).unwrap().value;
    assert_eq!(metric("wifi_signal"), -61.0);
    assert_eq!(metric("heap_min"), 141_000.0 / 1024.0);

    assert_eq!(first.contact, Contact::Kept);

    let verdict = async || NodeDriver.health(&ep).await.unwrap();
    node.set(|s| s.heap = 181_000);
    let well = answer(verdict, |h| codes(h).is_empty()).await;
    assert_eq!(
        (well.condition, well.mode),
        (Condition::Ok, RunMode::Unknown)
    );
    assert_eq!(well.contact, Contact::Device);
    assert_eq!(well.unjudged, [""; 0]);

    node.set(NodeState::brown_out);
    let bad = answer(verdict, |h| codes(h) == ["node.reset"]).await;
    assert_eq!(bad.condition, Condition::Warning);

    node.set(|s| {
        s.recover();
        s.returned = true;
    });
    answer(verdict, |h| codes(h) == ["node.returned"]).await;

    node.set(NodeState::recover);
    let well = answer(verdict, |h| codes(h).is_empty()).await;
    assert_eq!(well.condition, Condition::Ok);
}

#[tokio::test]
async fn a_small_board_leaves_out_what_it_cannot_tell() {
    let broker = open_broker().await;
    let _node = node(&broker, "sicaklik", NodeState::small()).await;
    let ep = endpoint(&broker, "sicaklik");
    let report = NodeDriver.health(&ep).await.unwrap();
    let ids: Vec<&str> = report.metrics.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["uptime", "heap_free", "wifi_signal"]);
    let id = NodeDriver.identify(&ep).await.unwrap();
    assert!(!id.extra.contains_key("slot"));
}

#[tokio::test]
async fn a_pulled_plug_is_the_device_and_not_the_broker() {
    let broker = open_broker().await;
    let mut node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    NodeDriver.read_io(&ep, &[]).await.unwrap();
    node.unplug();
    pause(200).await;
    for answer in [
        NodeDriver.health(&ep).await.map(drop),
        NodeDriver.identify(&ep).await.map(drop),
        NodeDriver.read_io(&ep, &[]).await.map(drop),
    ] {
        let Err(DriverError::Unreachable(why)) = answer else {
            panic!("{answer:?}");
        };
        assert!(why.starts_with("the board dolum-1 has lost"), "{why}");
    }
    node.plug_in();
    pause(400).await;
    assert_eq!(
        NodeDriver.health(&ep).await.unwrap().condition,
        Condition::Ok
    );
}

/// The board starts again within the time of the live request and has forgotten it.
#[tokio::test]
async fn pins_from_before_a_restart_are_not_shown() {
    let broker = open_broker().await;
    let mut node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    NodeDriver.read_io(&ep, &[]).await.unwrap();
    node.unplug();
    pause(200).await;
    node.plug_in();
    let back = answer(async || NodeDriver.read_io(&ep, &[]).await, Result::is_ok).await;
    assert_eq!(value(&back.unwrap(), "GPIO4"), Some(1.0));
    node.set(|s| s.pins[0].value = Some(0.0));
    pause(1200).await;
    let report = NodeDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(value(&report, "GPIO4"), Some(0.0));
    assert_eq!(published(&broker).len(), 2);
}

/// Good values from before must not hide that the board has become unreadable.
#[tokio::test]
async fn an_unreadable_message_ends_what_was_known() {
    let broker = open_broker().await;
    let node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    let verdict = async || NodeDriver.health(&ep).await.unwrap();
    verdict().await;
    node.set(|s| s.heap = 181_000);
    answer(verdict, |h| h.condition == Condition::Ok).await;
    node.set(|s| s.trouble = NodeTrouble::Mute);
    broker.publish("otc/v1/dolum-1/health", [0xFF; 9000], false);
    let report = answer(verdict, |h| h.condition != Condition::Ok).await;
    assert_eq!(codes(&report), ["node.no_health"]);
    assert!(report.metrics.is_empty());
    // The board is there, but nobody knows how it is.
    assert_eq!(report.contact, Contact::Device);
    for code in ["node.reset", "node.memory", "node.wifi"] {
        assert!(report.leaves_open(code), "{code}");
    }
    assert!(!report.leaves_open("node.returned"));
    broker.publish("otc/v1/dolum-1/status", b"{", false);
    let lost = answer(async || NodeDriver.identify(&ep).await, Result::is_err).await;
    assert!(matches!(lost, Err(DriverError::Protocol(_))), "{lost:?}");
}

#[tokio::test]
async fn a_name_nobody_uses_is_said_so() {
    let broker = open_broker().await;
    let ep = endpoint(&broker, "yok");
    let answer = NodeDriver.health(&ep).await;
    let Err(DriverError::Unreachable(why)) = answer else {
        panic!("{answer:?}");
    };
    assert!(why.contains("no board named yok"), "{why}");
}

#[tokio::test]
async fn a_board_may_refuse_or_ignore_the_live_request() {
    let broker = open_broker().await;
    let node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    node.set(|s| s.trouble = NodeTrouble::Busy);
    let refused = NodeDriver.read_io(&ep, &[]).await;
    assert_eq!(
        refused,
        Err(DriverError::Precondition("the board is busy".into()))
    );
    node.set(|s| s.trouble = NodeTrouble::Mute);
    let ignored = NodeDriver.read_io(&ep, &[]).await;
    let Err(DriverError::Precondition(why)) = ignored else {
        panic!("{ignored:?}");
    };
    assert!(why.contains("did not answer"), "{why}");
}

#[tokio::test]
async fn messages_outside_the_contract_are_not_used() {
    for trouble in [
        NodeTrouble::Garbage,
        NodeTrouble::Oversized,
        NodeTrouble::Version2,
    ] {
        let broker = open_broker().await;
        let state = NodeState {
            trouble,
            ..NodeState::filling()
        };
        let _node = node(&broker, "dolum-1", state).await;
        let ep = endpoint(&broker, "dolum-1");
        for answer in [
            NodeDriver.health(&ep).await.map(drop),
            NodeDriver.fingerprint(&ep).await.map(drop),
            NodeDriver.read_io(&ep, &[]).await.map(drop),
        ] {
            assert!(
                matches!(answer, Err(DriverError::Protocol(_))),
                "{trouble:?}: {answer:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_moving_board_changes_by_itself() {
    let broker = open_broker().await;
    let state = NodeState {
        moving: true,
        ..NodeState::filling()
    };
    let _node = node(&broker, "dolum-1", state).await;
    let ep = endpoint(&broker, "dolum-1");
    let first = NodeDriver.read_io(&ep, &[]).await.unwrap();
    for _ in 0..40 {
        pause(200).await;
        let now = NodeDriver.read_io(&ep, &[]).await.unwrap();
        let moved = |a: &str| value(&now, a) != value(&first, a);
        if moved("GPIO4") && moved("GPIO34") {
            return;
        }
    }
    panic!("nothing moved");
}

#[tokio::test]
async fn a_plant_full_of_boards_needs_one_connection() {
    let broker = open_broker().await;
    let mut asked = tokio::task::JoinSet::new();
    for i in 0..150 {
        let topic = format!("otc/v1/kart-{i}/status");
        let text = format!(r#"{{"v":1,"online":true,"version":"{i}"}}"#);
        broker.publish(&topic, text, true);
        let mut ep = endpoint(&broker, &format!("kart-{i}"));
        ep.timeout = std::time::Duration::from_secs(5);
        asked.spawn(async move { (i, NodeDriver.identify(&ep).await) });
    }
    while let Some(answer) = asked.join_next().await {
        let (i, id) = answer.unwrap();
        assert_eq!(id.unwrap().firmware, Some(i.to_string()));
    }
    assert_eq!(sign_ins(&broker), 1);
}

/// Anybody who may write to the broker can write these.
#[tokio::test]
async fn hostile_messages_harm_nothing() {
    let broker = open_broker().await;
    let _node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    NodeDriver.read_io(&ep, &[]).await.unwrap();
    let deep = format!(r#"{{"v":1,"seq":1,"full":true,"pins":{}"#, "[".repeat(7000));
    let many: Vec<String> = (0..65)
        .map(|i| format!(r#"{{"a":"P{i}","d":"in"}}"#))
        .collect();
    let many = format!(
        r#"{{"v":1,"seq":1,"full":true,"pins":[{}]}}"#,
        many.join(",")
    );
    let huge = r#"{"v":1,"seq":18446744073709551615,"full":true,"pins":[]}"#;
    let after = r#"{"v":1,"seq":0,"full":false,"pins":[]}"#;
    for payload in [&*deep, &many, "null", "\u{0}", huge, after] {
        broker.publish("otc/v1/dolum-1/pins", payload.as_bytes(), false);
        for i in 0..200 {
            let topic = format!("otc/v1/dolum-1/reply/{i}");
            broker.publish(&topic, payload.as_bytes(), false);
        }
    }
    broker.publish("otc/v1/dolum-1/pins", [0xFF; 9000], false);
    let trick =
        "{\"v\":1,\"online\":true,\"chip\":\"esp32\\u202e\\r\\nx\",\"project\":\"\\u0000\"}";
    broker.publish("otc/v1/dolum-1/status", trick.as_bytes(), false);
    // Arrives last, so afterwards everything before it has been digested.
    let mut id = NodeDriver.identify(&ep).await.unwrap();
    for _ in 0..50 {
        if id.name.is_none() {
            break;
        }
        pause(100).await;
        id = NodeDriver.identify(&ep).await.unwrap();
    }
    assert_eq!((id.model.as_deref(), id.name), (Some("esp32x"), None));
    let report = NodeDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(report.points.len(), 8);
    assert_eq!(sign_ins(&broker), 1);
}
