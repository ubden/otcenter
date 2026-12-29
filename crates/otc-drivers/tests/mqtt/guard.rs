//! Proof that nothing but the allowed questions reaches a broker.

use otc_core::{Driver, DriverError, IoRange, Progress};
use otc_drivers::mqtt::{NodeDriver, Packet, TasmotaDriver, search, send};
use otc_sim::mqtt::*;

use super::plant::*;

const LIVE: &str = r#"{"v":1,"id":"7f3a","every_ms":1000,"for_s":20}"#;

fn publish(topic: &str, payload: &str, qos: u8, retain: bool) -> Packet {
    Packet::Publish {
        topic: topic.into(),
        payload: payload.into(),
        qos,
        retain,
    }
}

fn neighbours() -> Vec<Packet> {
    let mut all = Vec::new();
    // Our own boards: loading, restarting, confirming, other places, other contents.
    for topic in [
        "otc/v1/dolum-1/cmd/load",
        "otc/v1/dolum-1/cmd/restart",
        "otc/v1/dolum-1/cmd/confirm",
        "otc/v1/dolum-1/cmd/pin",
        "otc/v1/dolum-1/cmd/pins/",
        "otc/v1/dolum-1/cmd/pins/set",
        "otc/v1/dolum-1/cmd",
        "otc/v1/dolum-1/pins",
        "otc/v1/dolum-1/status",
        "otc/v1/dolum-1/health",
        "otc/v1/dolum-1/reply/7f3a",
        "otc/v1/a/b/cmd/pins",
        "otc/v1/+/cmd/pins",
        "otc/v1//cmd/pins",
        "otc/v1/DOLUM/cmd/pins",
        "otc/v2/dolum-1/cmd/pins",
        "/otc/v1/dolum-1/cmd/pins",
        "",
    ] {
        all.push(publish(topic, LIVE, 1, false));
    }
    let pins = "otc/v1/dolum-1/cmd/pins";
    for payload in [
        "",
        "{}",
        r#"{"v":2,"id":"7f3a","every_ms":1000,"for_s":20}"#,
        r#"{"v":1,"id":"7f3a","every_ms":199,"for_s":20}"#,
        r#"{"v":1,"id":"7f3a","every_ms":1000,"for_s":61}"#,
        r#"{"v":1,"id":"7f3a","every_ms":1000,"for_s":0}"#,
        r#"{"v":1,"id":"","every_ms":1000,"for_s":20}"#,
        r#"{"v":1,"id":"a/b","every_ms":1000,"for_s":20}"#,
        r#"{"v":1,"id":"7f3a","every_ms":1000,"for_s":20,"set":{"GPIO25":1}}"#,
    ] {
        all.push(publish(pins, payload, 1, false));
    }
    all.push(publish(pins, LIVE, 0, false));
    all.push(publish(pins, LIVE, 2, false));
    all.push(publish(pins, LIVE, 1, true));

    // Tasmota: switching, configuring, restarting, and the harmless words with a value.
    for (command, payload) in [
        ("Power", ""),
        ("Power", "ON"),
        ("POWER1", "TOGGLE"),
        ("Backlog", "Status 0; Power ON"),
        ("Backlog0", "Status 0"),
        ("GPIO", "0"),
        ("GPIO", "1"),
        ("GPIO", "17"),
        ("GPIO", "250"),
        // An order to some boards, so it only leaves with a proof nobody else can make.
        ("GPIO", "255"),
        ("GPIO", "256"),
        ("GPIO", r#"{"GPIO":[32,0]}"#),
        ("GPIO4", "255"),
        ("GPIO12", "224"),
        ("GPIO255", ""),
        ("GPIOs", "255"),
        ("GPIORead", "1"),
        ("GPIORead1", ""),
        ("Template", ""),
        ("Template", "255"),
        ("Module", ""),
        ("Module", "1"),
        ("Restart", "1"),
        ("Reset", "1"),
        ("Upgrade", "1"),
        ("OtaUrl", "http://10.0.0.1/x.bin"),
        ("Status", ""),
        ("Status", "0 "),
        ("Status", "00"),
        ("Status", "3"),
        ("Status", "6"),
        ("Status", "14"),
        ("Status", "44"),
        ("Status0", ""),
        ("Status1", "1"),
        ("status", "0"),
        ("State", ""),
        ("Rule1", "ON"),
        ("Password", "x"),
        ("MqttPassword", "x"),
        ("Topic", "x"),
        ("SetOption4", "1"),
    ] {
        all.push(publish(&format!("cmnd/pompa/{command}"), payload, 0, false));
    }
    all.push(publish("cmnd/pompa/Status", "0", 0, true));
    all.push(publish("cmnd/pompa/Status", "0", 1, false));
    for topic in [
        "stat/pompa/Status",
        "tele/pompa/Status",
        "cmnd/tasmotas/Status",
        "cmnd/+/Status",
        "cmnd/Status",
        "cmnd/cmnd/Status",
        "cmnd//Status",
        "Status",
        "homeassistant/status",
        "shellies/command",
        "shellies/shelly1-AABBCC/relay/0/command",
        "shellypro4pm-f008d1d8b8b8/rpc",
        "$SYS/broker",
    ] {
        all.push(publish(topic, "0", 0, false));
    }

    for filter in [
        "#",
        "+/#",
        "+",
        "$SYS/#",
        "otc/#",
        "otc/v1/#",
        "otc/v1/+/health",
        "otc/v1/dolum-1/#",
        "otc/v1/dolum-1/cmd/#",
        "otc/v1/dolum-1/cmd/pins",
        "stat/#",
        "stat/+/RESULT",
        "stat/pompa/#",
        "stat/pompa/+",
        "stat/pompa/STATUS6",
        "cmnd/pompa/STATUS",
        "tele/STATE",
        "homeassistant/#",
        "+/+/online",
        "",
    ] {
        all.push(Packet::Subscribe(vec![
            "otc/v1/dolum-1/status".into(),
            filter.into(),
        ]));
        all.push(Packet::Unsubscribe(vec![filter.into()]));
    }
    all
}

#[tokio::test]
async fn neighbours_of_the_allowed_packets_are_blocked_before_a_connection() {
    let broker = open_broker().await;
    let ep = endpoint(&broker, "dolum-1");
    for packet in neighbours() {
        let answer = send(&ep, packet.clone()).await;
        assert!(
            matches!(answer, Err(DriverError::Blocked(_))),
            "{packet:?} gave {answer:?}"
        );
    }
    assert_eq!(broker.seen(), []);
}

#[tokio::test]
async fn the_allowed_packets_pass() {
    let broker = open_broker().await;
    let ep = endpoint(&broker, "dolum-1");
    send(&ep, publish("otc/v1/dolum-1/cmd/pins", LIVE, 1, false))
        .await
        .unwrap();
    for (command, payload) in [("Status", "0"), ("GPIO", ""), ("GPIORead", "")] {
        let topic = format!("cmnd/pompa/{command}");
        send(&ep, publish(&topic, payload, 0, false)).await.unwrap();
    }
    until(|| published(&broker).len() == 4).await;
}

/// Every function of both drivers and the search, with boards that would obey.
#[tokio::test]
async fn a_full_run_sends_nothing_else() {
    let broker = open_broker().await;
    let _node = node(&broker, "dolum-1", NodeState::filling()).await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let before = board.state.lock().unwrap().levels.clone();
    let ranges = [IoRange::new("GPIO4", 2)];
    let drivers: [(&dyn Driver, &str); 2] = [(&NodeDriver, "dolum-1"), (&TasmotaDriver, "pompa")];
    for (driver, device) in drivers {
        let ep = endpoint(&broker, device);
        driver.identify(&ep).await.unwrap();
        driver.health(&ep).await.unwrap();
        let _ = driver.fingerprint(&ep).await;
        driver.read_io(&ep, &[]).await.unwrap();
        driver.read_io(&ep, &ranges).await.unwrap();
        assert!(driver.capture(&ep, &Progress::silent()).await.is_err());
    }
    let ep = endpoint(&broker, "");
    search(&ep, std::time::Duration::from_millis(200))
        .await
        .unwrap();

    let questions = [
        ("Status", "0"),
        ("Status", "1"),
        ("Status", "2"),
        ("Status", "12"),
        ("Status", "11"),
        ("GPIO", "255"),
        ("GPIORead", ""),
    ];
    let mut asked = 0;
    for seen in ours(&broker) {
        match seen {
            Seen::Connect { has_will, .. } => assert!(!has_will),
            Seen::Publish {
                topic,
                payload,
                qos,
                retain,
                ..
            } => {
                asked += 1;
                assert!(!retain, "{topic}");
                let text = String::from_utf8(payload).unwrap();
                if topic == "otc/v1/dolum-1/cmd/pins" {
                    let ask: serde_json::Value = serde_json::from_str(&text).unwrap();
                    assert_eq!(ask.as_object().unwrap().len(), 4);
                    assert_eq!((&ask["v"], qos), (&1.into(), 1));
                    assert_eq!(
                        (&ask["every_ms"], &ask["for_s"]),
                        (&1000.into(), &20.into())
                    );
                } else {
                    let command = topic.strip_prefix("cmnd/pompa/").unwrap();
                    assert!(questions.contains(&(command, &*text)), "{topic} {text}");
                    assert_eq!(qos, 0);
                }
            }
            Seen::Subscribe { filter, .. } | Seen::Unsubscribe { filter, .. } => {
                assert!(
                    !filter.contains('#') && !filter.contains("cmnd"),
                    "{filter}"
                );
            }
        }
    }
    assert!(asked >= 6);
    let state = board.state.lock().unwrap();
    assert_eq!(state.obeyed, []);
    assert_eq!(state.levels, before);
    assert_eq!(broker.retained("otc/v1/dolum-1/cmd/pins"), None);
}

/// The simulator itself must be able to tell: this is what a wrong word would do.
#[tokio::test]
async fn the_virtual_board_would_have_switched() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let on = || board.state.lock().unwrap().levels[&12];
    assert!(on());
    until(|| {
        // Said again until the board listens; an answer to one word is enough.
        if board.state.lock().unwrap().obeyed.is_empty() {
            broker.publish("cmnd/pompa/Power", b"OFF", false);
        }
        !on()
    })
    .await;
    assert!(!board.state.lock().unwrap().levels[&12]);
}
