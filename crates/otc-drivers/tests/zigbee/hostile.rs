//! Whoever may write to the broker can write anything.

use std::time::Duration;

use otc_core::{Contact, Driver};
use otc_drivers::mqtt::{Kind, NodeDriver, ZigbeeDeviceDriver, search};
use otc_sim::mqtt::*;
use serde_json::{Value, json};

use super::{network::*, plant::*};

/// A real list of 250 devices is longer than what the connection of the boards takes.
#[tokio::test]
async fn a_huge_list_does_not_cut_off_the_boards() {
    let broker = open_broker().await;
    let _node = node(&broker, "dolum-1", NodeState::filling()).await;
    let board = endpoint(&broker, "dolum-1");
    NodeDriver.identify(&board).await.unwrap();

    let mut state = lively();
    for i in 0..600 {
        let mut one = ZigbeeMember::temperature(&format!("0x{i:016x}"), &format!("oda {i}/ısı"));
        one.description = "x".repeat(3000);
        state.devices.push(one);
    }
    let _zigbee = network(&broker, state).await;
    let length = broker.retained("zigbee2mqtt/bridge/devices").unwrap().len();
    assert!(length > 2 << 20, "{length}");
    let ep = bridge(&broker);
    let report = answer(
        async || heard(&ep).await,
        |r| metric(r, "devices").is_some(),
    )
    .await;
    assert_eq!(metric(&report, "devices").unwrap().value, 500.0);
    assert!(codes(&report).contains(&"zigbee.list"));
    let found = search(&ep, Duration::from_millis(1500)).await.unwrap();
    assert!(found.truncated && found.claims.len() == 500);
    let first = found.claims.iter().filter(|c| c.kind == Kind::Zigbee2mqtt);
    assert_eq!(first.count(), 1);

    NodeDriver.identify(&board).await.unwrap();
    NodeDriver.read_io(&board, &[]).await.unwrap();
    // The boards, Zigbee, and the search.
    assert_eq!(sign_ins(&broker), 3);
}

/// The largest network that is looked at, with every device of it added and watched. One of
/// them has never spoken, and nobody waits for it.
#[tokio::test]
async fn a_full_network_is_read_side_by_side() {
    const MEMBERS: usize = 500;
    let broker = open_broker().await;
    let mut state = lively().with_availability();
    state.devices = (0..MEMBERS)
        .map(|i| {
            let mut one = ZigbeeMember::plug(&format!("0x{i:016x}"), &format!("priz {i}"));
            one.retain = i != 7;
            one
        })
        .collect();
    let _zigbee = network(&broker, state).await;
    known(
        &broker,
        &format!("{BASE}/priz {}/availability", MEMBERS - 1),
    )
    .await;
    let ep = bridge(&broker);
    assert_eq!(metric(&heard(&ep).await, "devices").unwrap().value, 500.0);
    let mut all = tokio::task::JoinSet::new();
    for i in 0..MEMBERS {
        let mut ep = endpoint(&broker, &format!("0x{i:016x}"));
        ep.timeout = Duration::from_secs(4);
        all.spawn(async move { (i, ZigbeeDeviceDriver.read_io(&ep, &[]).await) });
    }
    let begin = std::time::Instant::now();
    let mut slowest = None;
    while let Some(done) = all.join_next().await {
        let (i, report) = done.unwrap();
        let spoke = value(&report.unwrap(), "state").is_some();
        assert_eq!(spoke, i != 7, "{i}");
        slowest = Some(i);
        assert!(i == 7 || begin.elapsed() < Duration::from_secs(4), "{i}");
    }
    assert_eq!(slowest, Some(7));
    assert_eq!(sign_ins(&broker), 1);
}

/// Everything the installation writes, replaced by something of another shape.
#[tokio::test]
async fn wrong_types_change_nothing() {
    let broker = open_broker().await;
    let mut state = lively();
    state.devices.iter_mut().for_each(|d| d.retain = true);
    let _zigbee = network(&broker, state).await;
    let ep = bridge(&broker);
    let door = endpoint(&broker, DOOR);
    heard(&ep).await;
    let read = async || ZigbeeDeviceDriver.read_io(&door, &[]).await.unwrap();
    let before = answer(read, |r| value(r, "contact") == Some(1.0)).await;
    let identity = driver().identify(&ep).await.unwrap();
    let odd = [
        json!(null),
        json!(5),
        json!("offline "),
        json!([[], {}, 5]),
        json!({ "state": 5, "version": [], "coordinator": 1, "devices": 5, "process": [] }),
        json!({ "contact": { "a": 1 }, "battery": [1], "linkquality": "viel" }),
    ];
    for payload in odd
        .iter()
        .map(Value::to_string)
        .chain(["{".into(), "\u{0}\u{1b}".into()])
    {
        for topic in ["state", "info", "health"] {
            let topic = format!("{BASE}/bridge/{topic}");
            broker.publish(&topic, payload.as_bytes(), false);
        }
        broker.publish(&format!("{BASE}/kapı/pano 1"), payload.as_bytes(), false);
    }
    broker.publish(&format!("{BASE}/kapı/pano 1"), [0xff, 0xfe], false);
    broker.publish(&format!("{BASE}/kapı/pano 1"), vec![b'['; 100_000], false);
    broker.publish(&format!("{BASE}/kapı/pano 1"), br#"{"battery":55}"#, false);
    let health = device_health(&door, |r| {
        metric(r, "battery").is_some_and(|m| m.value == 55.0)
    });
    health.await;
    assert_eq!(read().await, before);
    assert_eq!(driver().identify(&ep).await.unwrap(), identity);
    assert_eq!(heard(&ep).await.contact, Contact::Device);
}

/// Names are free: they may look like topics, orders or another line of text.
#[tokio::test]
async fn strange_names_neither_widen_nor_mix_up_anything() {
    let broker = open_broker().await;
    let mut state = lively().with_availability();
    let names = [
        "bridge/info",
        "+/#",
        "a\u{0}b",
        "satır\nsatır",
        "/x/",
        "Koridor/availability",
        "a/b/c/d/e/f/g/h",
    ];
    for (i, name) in names.iter().enumerate() {
        // The broker would refuse the installation itself for a wrong topic.
        let mut one = ZigbeeMember::contact(&format!("0x{i:016x}"), name);
        one.disabled = true;
        state.devices.push(one);
    }
    state.member("Koridor").online = false;
    let list = {
        let devices = state.devices.iter().map(|d| {
            json!({ "ieee_address": d.ieee, "friendly_name": d.name, "interview_state": "SUCCESSFUL",
                "definition": { "exposes": d.exposes } })
        });
        Value::Array(devices.collect()).to_string()
    };
    state.devices.retain(|d| !names[..5].contains(&&*d.name));
    let _zigbee = network(&broker, state).await;
    let ep = bridge(&broker);
    heard(&ep).await;
    broker.publish(&format!("{BASE}/bridge/devices"), list.as_bytes(), true);
    let all = async || heard(&ep).await;
    answer(all, |r| {
        metric(r, "devices").is_some_and(|m| m.value == 15.0)
    })
    .await;

    for (i, name) in names.iter().enumerate() {
        let device = endpoint(&broker, &format!("0x{i:016x}"));
        let report = ZigbeeDeviceDriver.health(&device).await.unwrap();
        assert_eq!(codes(&report).contains(&"zigbee.name"), i < 5, "{name:?}");
        let identity = ZigbeeDeviceDriver.identify(&device).await.unwrap();
        assert!(!identity.name.unwrap().contains(['\n', '\0']));
        assert_eq!(
            ZigbeeDeviceDriver.read_io(&device, &[]).await.is_err(),
            i < 5
        );
    }
    // The topic of this one is also where Zigbee2MQTT says that `Koridor` is gone.
    let twin = endpoint(&broker, "0x0000000000000005");
    let io = ZigbeeDeviceDriver.read_io(&twin, &[]).await.unwrap();
    assert_eq!(io.points.len(), 1);
    let corridor = endpoint(&broker, "0x0017880100000c01");
    assert!(ZigbeeDeviceDriver.health(&corridor).await.is_err());
    for seen in ours(&broker) {
        if let Seen::Subscribe { filter, .. } = seen {
            assert!(!filter.contains(['+', '#', '\n']), "{filter}");
        }
    }
}

#[tokio::test]
async fn a_flood_does_not_hold_up_the_answers() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, lively()).await;
    let ep = endpoint(&broker, DOOR);
    ZigbeeDeviceDriver.read_io(&ep, &[]).await.unwrap();
    for i in 0..3000 {
        let text = format!(r#"{{"wert{i}":{i},"contact":true}}"#);
        broker.publish(&format!("{BASE}/kapı/pano 1"), text.as_bytes(), false);
    }
    let begin = std::time::Instant::now();
    let read = async || ZigbeeDeviceDriver.read_io(&ep, &[]).await.unwrap();
    let report = answer(read, |r| value(r, "contact") == Some(1.0)).await;
    assert_eq!(report.points.len(), 1);
    assert!(begin.elapsed() < Duration::from_secs(4));
}
