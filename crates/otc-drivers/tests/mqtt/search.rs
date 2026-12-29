//! Listening for announcements.

use std::time::Duration;

use otc_core::{Driver, DriverError};
use otc_drivers::mqtt::{Kind, NodeDriver, TasmotaDriver, search};
use otc_sim::mqtt::*;

use super::plant::*;

const LISTEN: Duration = Duration::from_millis(300);

#[tokio::test]
async fn what_was_found_can_be_read_with_the_suggested_options() {
    let broker = open_broker().await;
    let _node = node(&broker, "dolum-1", NodeState::filling()).await;
    let _board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    for (topic, text) in [
        ("shellies/shelly1-AABBCC/online", "true"),
        (
            "shellies/announce",
            r#"{"id":"shelly1-AABBCC","model":"SHSW-1","ip":"10.0.0.9","fw_ver":"v1.14.0"}"#,
        ),
        ("shellyplus1-a8032abe54dc/online", "true"),
        (
            "homeassistant/sensor/depo/nem/config",
            r#"{"dev":{"ids":["depo"],"name":"Depo"}}"#,
        ),
        (
            "homeassistant/sensor/depo/isi/config",
            r#"{"dev":{"ids":["depo"],"name":"Depo","mf":"Espressif"}}"#,
        ),
        ("homeassistant/sensor/bozuk/config", "{{{"),
    ] {
        broker.publish(topic, text.as_bytes(), true);
    }
    let ep = endpoint(&broker, "");
    let found = search(&ep, LISTEN).await.unwrap();
    assert!(!found.truncated && found.closed.is_empty());
    let kinds: Vec<Kind> = found.claims.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        [
            Kind::Node,
            Kind::Tasmota,
            Kind::ShellyGen1,
            Kind::ShellyGen2,
            Kind::HomeAssistant
        ]
    );
    let [node, board, gen1, _, depo] = &found.claims[..] else {
        unreachable!()
    };
    assert_eq!((&*gen1.model, &*gen1.address), ("SHSW-1", "10.0.0.9"));
    assert_eq!(depo.maker, "Espressif");
    assert_eq!((&*board.name, &*board.version), ("Pompa", "16.1.0"));

    let drivers: [(&dyn Driver, _); 2] = [(&NodeDriver, node), (&TasmotaDriver, board)];
    for (driver, claim) in drivers {
        assert_eq!(claim.driver, Some(driver.info().id));
        let mut ep = ep.clone();
        ep.options = claim.options.clone();
        driver.identify(&ep).await.unwrap();
    }
}

#[tokio::test]
async fn a_search_only_listens_and_leaves() {
    let broker = open_broker().await;
    search(&endpoint(&broker, ""), LISTEN).await.unwrap();
    assert_eq!(published(&broker), []);
    assert_eq!(sign_ins(&broker), 1);
    until(|| broker.clients().is_empty()).await;
}

#[tokio::test]
async fn a_flood_of_announcements_is_cut() {
    let broker = open_broker().await;
    for i in 0..700 {
        let text = format!(r#"{{"dev":{{"ids":["{i}"],"name":"n{i}"}}}}"#);
        let topic = format!("homeassistant/sensor/n{i}/config");
        broker.publish(&topic, text.as_bytes(), true);
    }
    let found = search(&endpoint(&broker, ""), Duration::from_secs(2)).await;
    let found = found.unwrap();
    assert_eq!((found.claims.len(), found.truncated), (500, true));
}

#[tokio::test]
async fn closed_topics_are_named() {
    let closed = vec!["homeassistant/+/+/config".to_string()];
    let rules = Rules {
        closed: closed.clone(),
        ..Rules::default()
    };
    let one = broker(rules).await;
    let found = search(&endpoint(&one, ""), LISTEN).await.unwrap();
    assert_eq!(found.closed, closed);

    let all = [
        "otc/v1/+/status",
        "homeassistant/+/+/config",
        "homeassistant/+/+/+/config",
        "tasmota/discovery/+/config",
        "shellies/announce",
        "shellies/+/online",
        "+/online",
    ];
    let rules = Rules {
        closed: all.map(String::from).to_vec(),
        ..Rules::default()
    };
    let shut = broker(rules).await;
    let found = search(&endpoint(&shut, ""), LISTEN).await;
    assert!(matches!(found, Err(DriverError::Protected(_))), "{found:?}");
}
