//! Proof that Zigbee2MQTT and its devices are asked for one thing at most.

use otc_core::{Driver, DriverError, IoRange, Progress};
use otc_drivers::mqtt::{Packet, ZigbeeDeviceDriver, search, send};
use otc_sim::mqtt::*;
use serde_json::{Value, json};

use super::{network::*, plant::*};

/// Everything below the base topic that Zigbee2MQTT 2.14.4 obeys, after chapter 6 of
/// `docs/protokol/zigbee2mqtt.md`.
const REQUESTS: [&str; 43] = [
    "backup",
    "health_check",
    "coordinator_check",
    "networkmap",
    "restart",
    "permit_join",
    "install_code/add",
    "options",
    "action",
    "extension/save",
    "extension/remove",
    "converter/save",
    "converter/remove",
    "device/remove",
    "device/rename",
    "device/options",
    "device/interview",
    "device/configure",
    "device/bind",
    "device/unbind",
    "device/binds/clear",
    "device/reporting/configure",
    "device/configure_reporting",
    "device/reporting/read",
    "device/generate_external_definition",
    "device/ota_update/check",
    "device/ota_update/check/downgrade",
    "device/ota_update/update",
    "device/ota_update/update/downgrade",
    "device/ota_update/update/abort",
    "device/ota_update/schedule",
    "device/ota_update/schedule/downgrade",
    "device/ota_update/unschedule",
    "group/add",
    "group/remove",
    "group/rename",
    "group/options",
    "group/members/add",
    "group/members/remove",
    "group/members/remove_all",
    "touchlink/scan",
    "touchlink/identify",
    "touchlink/factory_reset",
];

fn publish(topic: String, payload: &str) -> Packet {
    Packet::Publish {
        topic,
        payload: payload.into(),
        qos: 0,
        retain: false,
    }
}

/// The door for single packets is open to everybody, so nothing about Zigbee passes it,
/// not even the request that the driver itself may send.
#[tokio::test]
async fn no_request_passes_from_outside() {
    let broker = open_broker().await;
    let ep = bridge(&broker);
    let mut all = Vec::new();
    for request in REQUESTS {
        for payload in ["", "{}", r#"{"transaction":"7f3a9c"}"#] {
            all.push(publish(format!("{BASE}/bridge/request/{request}"), payload));
        }
    }
    for topic in [
        "pres prizi/set",
        "pres prizi/get",
        "pres prizi/set/state",
        "röle/l1/set",
    ] {
        all.push(publish(format!("{BASE}/{topic}"), r#"{"state":"OFF"}"#));
    }
    for filter in [
        "#",
        "+",
        "bridge/#",
        "bridge/logging",
        "bridge/state",
        "Koridor",
    ] {
        all.push(Packet::Subscribe(vec![format!("{BASE}/{filter}")]));
    }
    for packet in all {
        let answer = send(&ep, packet.clone()).await;
        assert!(
            matches!(answer, Err(DriverError::Blocked(_))),
            "{packet:?} gave {answer:?}"
        );
    }
    assert_eq!(broker.seen(), []);
}

/// Every function of both drivers and the search, for every device.
#[tokio::test]
async fn a_full_run_publishes_the_request_for_a_backup_and_nothing_else() {
    let broker = open_broker().await;
    let zigbee = network(&broker, lively().with_availability()).await;
    let values = |z: &VirtualZigbee| {
        z.get(|s| {
            s.devices
                .iter()
                .map(|d| d.values.clone())
                .collect::<Vec<_>>()
        })
    };
    let before = values(&zigbee);
    let ep = bridge(&broker).with_option("backup", "on");
    driver().identify(&ep).await.unwrap();
    heard(&ep).await;
    driver().fingerprint(&ep).await.unwrap();
    assert!(driver().read_io(&ep, &[]).await.is_err());
    for ieee in [DOOR, DEPOT, LEAK, PLUG, RELAY, UNSUPPORTED] {
        let ep = endpoint(&broker, ieee);
        ZigbeeDeviceDriver.identify(&ep).await.unwrap();
        ZigbeeDeviceDriver.health(&ep).await.unwrap();
        ZigbeeDeviceDriver.read_io(&ep, &[]).await.unwrap();
        let _ = ZigbeeDeviceDriver
            .read_io(&ep, &[IoRange::new("state", 1)])
            .await;
        assert!(ZigbeeDeviceDriver.fingerprint(&ep).await.is_err());
        assert!(
            ZigbeeDeviceDriver
                .capture(&ep, &Progress::silent())
                .await
                .is_err()
        );
    }
    let listen = std::time::Duration::from_millis(300);
    assert!(!search(&ep, listen).await.unwrap().claims.is_empty());
    assert_eq!(published(&broker), []);
    driver().capture(&ep, &Progress::silent()).await.unwrap();

    let mut requests = 0;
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
                requests += 1;
                assert_eq!(topic, "zigbee2mqtt/bridge/request/backup");
                assert_eq!((qos, retain), (0, false));
                let content: Value = serde_json::from_slice(&payload).unwrap();
                let id = content["transaction"].as_str().unwrap();
                assert!(id.bytes().all(|b| b.is_ascii_hexdigit()) && id.len() == 16);
                assert_eq!(content, json!({ "transaction": id }));
            }
            Seen::Subscribe { filter, .. } | Seen::Unsubscribe { filter, .. } => {
                assert!(!filter.contains('#'), "{filter}");
                let of_zigbee = filter.starts_with(BASE);
                assert!(!of_zigbee || !filter.contains('+'), "{filter}");
            }
        }
    }
    assert_eq!(requests, 1);
    assert_eq!(zigbee.get(|s| s.obeyed.len()), 1);
    assert_eq!(values(&zigbee), before);
    assert_eq!(broker.retained("zigbee2mqtt/bridge/request/backup"), None);
}

/// The simulator itself must be able to tell: this is what a wrong word would do.
#[tokio::test]
async fn the_virtual_plug_would_have_switched() {
    let broker = open_broker().await;
    let zigbee = network(&broker, still()).await;
    let state = || zigbee.get(|s| s.devices[4].values["state"].clone());
    assert_eq!(state(), "ON");
    until(|| {
        // Said again until it listens.
        if zigbee.get(|s| s.obeyed.is_empty()) {
            broker.publish("zigbee2mqtt/pres prizi/set", br#"{"state":"OFF"}"#, false);
        }
        state() == "OFF"
    })
    .await;
}
