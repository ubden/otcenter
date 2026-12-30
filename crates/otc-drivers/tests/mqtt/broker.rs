//! Trouble on the way to the broker and with the account.

use std::time::{Duration, Instant};

use otc_core::{Condition, Driver, DriverError, Endpoint};
use otc_drivers::mqtt::{NodeDriver, TasmotaDriver, forget_refusal, search};
use otc_sim::{Behavior, mqtt::*};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use super::plant::*;

const PASSWORD: &str = "gizli-parola-42";

fn accounts(users: &[&str]) -> Rules {
    let pair = |user: &&str| (user.to_string(), PASSWORD.to_string());
    Rules {
        accounts: users.iter().map(pair).collect(),
        ..Rules::default()
    }
}

#[tokio::test]
async fn a_lost_broker_is_one_finding_and_no_offline_device() {
    let broker = open_broker().await;
    let pace = NodePace {
        health: Duration::from_millis(200),
        ..NodePace::default()
    };
    let _node = VirtualNode::start(broker.addr, "dolum-1", None, NodeState::filling(), pace);
    known(&broker, "otc/v1/dolum-1/health").await;
    let _board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let (a, b) = (endpoint(&broker, "dolum-1"), endpoint(&broker, "pompa"));
    NodeDriver.health(&a).await.unwrap();
    TasmotaDriver.health(&b).await.unwrap();

    broker.set_behavior(Behavior::Refusing);
    broker.cut_connections();
    pause(200).await;
    let node = NodeDriver.health(&a).await.unwrap();
    let board = TasmotaDriver.health(&b).await.unwrap();
    is_broker_trouble(&node, "mqtt.broker");
    let told = &node.diagnostics[0].text.en;
    assert!(told.contains("closed the connection"), "{told}");
    assert_eq!(node, board, "the same words for every device behind it");
    let pins = NodeDriver.read_io(&a, &[]).await;
    assert!(
        matches!(&pins, Err(DriverError::Unreachable(why)) if why.contains("broker")),
        "{pins:?}"
    );

    broker.set_behavior(Behavior::Normal);
    let mut back = NodeDriver.health(&a).await.unwrap();
    for _ in 0..50 {
        if back.condition == Condition::Ok {
            break;
        }
        pause(100).await;
        back = NodeDriver.health(&a).await.unwrap_or_default();
    }
    assert_eq!(back.condition, Condition::Ok, "{back:?}");
}

#[tokio::test]
async fn whatever_a_broker_does_it_ends_in_time() {
    for behavior in [Behavior::Silent, Behavior::Truncated, Behavior::Refusing] {
        let broker = open_broker().await;
        broker.set_behavior(behavior);
        let ep = endpoint(&broker, "dolum-1");
        let start = Instant::now();
        let report = NodeDriver.health(&ep).await.unwrap();
        is_broker_trouble(&report, "mqtt.broker");
        let answer = NodeDriver.read_io(&ep, &[]).await;
        assert!(
            matches!(answer, Err(DriverError::Unreachable(_))),
            "{behavior:?}: {answer:?}"
        );
        let found = search(&ep, Duration::from_millis(100)).await;
        assert!(matches!(found, Err(DriverError::Unreachable(_))));
        assert!(start.elapsed() < Duration::from_secs(4), "{behavior:?}");
    }
}

#[tokio::test]
async fn nobody_or_a_stranger_at_the_address() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let web = tokio::spawn(async move {
        loop {
            let (mut s, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let _ = s.read(&mut [0u8; 512]).await;
                let page = format!("HTTP/1.1 400 Bad Request\r\n\r\n{}", "x".repeat(500));
                let _ = s.write_all(page.as_bytes()).await;
            });
        }
    });
    let mut ep = Endpoint::new("127.0.0.1")
        .with_port(port)
        .with_option("device", "dolum-1");
    ep.timeout = Duration::from_millis(800);
    let report = NodeDriver.health(&ep).await.unwrap();
    is_broker_trouble(&report, "mqtt.broker");
    assert!(report.diagnostics[0].text.en.contains("MQTT 3.1.1"));
    web.abort();

    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    ep.port = Some(closed.local_addr().unwrap().port());
    drop(closed);
    ep.timeout = Duration::from_secs(4);
    let report = NodeDriver.health(&ep).await.unwrap();
    is_broker_trouble(&report, "mqtt.broker");
}

#[tokio::test]
async fn a_refused_password_is_used_only_once() {
    let broker = broker(accounts(&["izleme"])).await;
    let plain = endpoint(&broker, "dolum-1");
    let wrong = login(&plain, "izleme", "yanlis-parola-7");
    for _ in 0..3 {
        for answer in [
            NodeDriver.identify(&wrong).await.map(drop),
            NodeDriver.read_io(&wrong, &[]).await.map(drop),
        ] {
            assert_eq!(answer, Err(DriverError::Auth));
        }
        // Nobody has heard the device, so this says nothing about it.
        for report in [
            NodeDriver.health(&wrong).await,
            TasmotaDriver.health(&wrong).await,
        ] {
            is_broker_trouble(&report.unwrap(), "mqtt.login");
        }
        // Longer than the first pause before a new attempt.
        pause(400).await;
    }
    assert_eq!(sign_ins(&broker), 1);

    // A person asks for one more attempt.
    forget_refusal(&wrong).unwrap();
    assert_eq!(NodeDriver.identify(&wrong).await, Err(DriverError::Auth));
    assert_eq!(NodeDriver.identify(&wrong).await, Err(DriverError::Auth));
    assert_eq!(sign_ins(&broker), 2);

    // Without an account it is refused as well, and the right one is another matter.
    assert_eq!(NodeDriver.identify(&plain).await, Err(DriverError::Auth));
    let right = login(&plain, "izleme", PASSWORD);
    let answer = NodeDriver.health(&right).await;
    assert!(matches!(answer, Err(DriverError::Unreachable(_))));
}

#[tokio::test]
async fn every_board_has_its_own_account() {
    let broker = broker(accounts(&["izleme", "dolum-1"])).await;
    let account = Some(("dolum-1".to_string(), PASSWORD.to_string()));
    let _node = VirtualNode::start(
        broker.addr,
        "dolum-1",
        account,
        NodeState::filling(),
        NodePace::default(),
    );
    known(&broker, "otc/v1/dolum-1/health").await;
    let ep = login(&endpoint(&broker, "dolum-1"), "izleme", PASSWORD);
    let report = NodeDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(report.points.len(), 8);
}

#[tokio::test]
async fn the_password_shows_up_nowhere() {
    let broker = broker(accounts(&["baska"])).await;
    let ep = login(&endpoint(&broker, "dolum-1"), "izleme", PASSWORD);
    let mut words = vec![format!("{ep:?}")];
    words.push(format!("{:?}", NodeDriver.health(&ep).await));
    words.push(format!("{:?}", search(&ep, Duration::ZERO).await));
    broker.set_behavior(Behavior::Truncated);
    forget_refusal(&ep).unwrap();
    words.push(format!("{:?}", NodeDriver.health(&ep).await));
    words.push(format!("{:?}", TasmotaDriver.identify(&ep).await));
    for text in words {
        assert!(!text.contains(PASSWORD), "{text}");
    }
}

#[tokio::test]
async fn missing_rights_are_reported() {
    let rules = Rules {
        closed: vec!["otc/v1/dolum-1/pins".into()],
        read_only: vec!["izleme".into()],
        ..accounts(&["izleme", "pano"])
    };
    let broker = broker(rules).await;
    let board = Some(("pano".to_string(), PASSWORD.to_string()));
    let _one = VirtualNode::start(
        broker.addr,
        "dolum-2",
        board.clone(),
        NodeState::filling(),
        NodePace::default(),
    );
    let _two = VirtualTasmota::start(
        broker.addr,
        "pompa",
        FULL_TOPIC,
        board,
        TasmotaState::relay_box(),
    );
    known(&broker, "otc/v1/dolum-2/health").await;
    known(&broker, "tele/pompa/LWT").await;
    let of = |device: &str| login(&endpoint(&broker, device), "izleme", PASSWORD);

    // May not read: said so, and not asked again with every question.
    for _ in 0..3 {
        let answer = NodeDriver.health(&of("dolum-1")).await;
        assert!(
            matches!(answer, Err(DriverError::Protected(_))),
            "{answer:?}"
        );
    }
    let closed =
        |s: &Seen| matches!(s, Seen::Subscribe { filter, .. } if filter == "otc/v1/dolum-1/pins");
    assert_eq!(ours(&broker).into_iter().filter(closed).count(), 1);

    // May not write: values that come by themselves are there, live ones are not.
    assert!(NodeDriver.identify(&of("dolum-2")).await.is_ok());
    let pins = NodeDriver.read_io(&of("dolum-2"), &[]).await;
    assert!(
        matches!(&pins, Err(DriverError::Precondition(why)) if why.contains("may not write")),
        "{pins:?}"
    );
    let health = TasmotaDriver.health(&of("pompa")).await.unwrap();
    assert_eq!(codes(&health), ["tasmota.no_answer"]);
}

#[tokio::test]
async fn one_giant_message_ends_the_connection_and_not_the_program() {
    let broker = open_broker().await;
    let _node = node(&broker, "dolum-1", NodeState::filling()).await;
    let ep = endpoint(&broker, "dolum-1");
    NodeDriver.identify(&ep).await.unwrap();
    broker.publish("otc/v1/dolum-1/reply/x", vec![b'x'; 2 << 20], false);
    pause(300).await;
    let report = NodeDriver.health(&ep).await.unwrap();
    is_broker_trouble(&report, "mqtt.broker");
    assert!(report.diagnostics[0].text.en.contains("above 1 MB"));
    pause(1200).await;
    assert!(NodeDriver.identify(&ep).await.is_ok(), "it recovers");
}

#[tokio::test]
async fn options_are_checked_before_anything_is_sent() {
    let broker = open_broker().await;
    let good = endpoint(&broker, "dolum-1");
    for ep in [
        endpoint(&broker, ""),
        endpoint(&broker, "#"),
        endpoint(&broker, "dolum-1/cmd"),
        good.clone().with_option("tls", "ja"),
        good.clone().with_option("tls_sha256", "ab".repeat(32)),
    ] {
        let answer = NodeDriver.health(&ep).await;
        assert!(matches!(answer, Err(DriverError::Precondition(_))));
    }
    assert_eq!(broker.seen(), []);
}
