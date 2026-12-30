//! Installations and their devices found by listening at the broker.

use std::time::Duration;

use otc_core::Driver;
use otc_drivers::mqtt::{Claim, Found, Kind, ZigbeeDeviceDriver, search};

use super::{network::*, plant::*};

const LISTEN: Duration = Duration::from_millis(500);

fn of(found: &Found, kind: Kind) -> Vec<&Claim> {
    found.claims.iter().filter(|c| c.kind == kind).collect()
}

#[tokio::test]
async fn what_was_found_can_be_added_without_typing() {
    let broker = open_broker().await;
    let _first = network(&broker, still()).await;
    let _second = at(&broker, "depo", still()).await;
    let ep = bridge(&broker);
    let found = search(&ep, LISTEN).await.unwrap();
    assert!(!found.truncated && found.closed.is_empty());
    let installations = of(&found, Kind::Zigbee2mqtt);
    let names: Vec<&str> = installations.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["depo", BASE]);
    assert_eq!(
        (&*installations[0].model, &*installations[0].version),
        ("zStack3x0", "2.14.4")
    );
    for claim in &installations {
        assert_eq!(claim.driver, Some(driver().info().id));
        let mut ep = ep.clone();
        ep.options = claim.options.clone();
        driver().identify(&ep).await.unwrap();
    }
    // The same devices stand behind both, and the name says behind which.
    let devices = of(&found, Kind::ZigbeeDevice);
    assert_eq!(devices.len(), 16);
    for claim in devices {
        assert_eq!(claim.driver, Some(ZigbeeDeviceDriver.info().id));
        let mut ep = ep.clone();
        ep.options = claim.options.clone();
        let identity = ZigbeeDeviceDriver.identify(&ep).await.unwrap();
        assert_eq!(identity.serial.as_deref(), Some(&*claim.options["device"]));
        let name = identity.name.unwrap();
        assert_eq!(
            claim.name,
            format!("{name} ({})", claim.options["base_topic"])
        );
    }
    let door = found.claims.iter().find(|c| c.id.contains(DOOR)).unwrap();
    assert_eq!((&*door.maker, &*door.model), ("Aqara", "MCCGQ11LM"));
}

/// Whoever may write to the broker can repeat the whole list below a topic of his own.
#[tokio::test]
async fn a_stranger_does_not_take_over_the_devices_of_an_installation() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, still()).await;
    let alone = search(&bridge(&broker), LISTEN).await.unwrap();
    let names = |found: &Found| -> Vec<String> {
        let ours = |c: &&Claim| c.options.get("base_topic").is_some_and(|b| b == BASE);
        found
            .claims
            .iter()
            .filter(ours)
            .map(|c| c.id.clone())
            .collect()
    };
    assert_eq!(names(&alone).len(), 9);
    assert!(alone.claims.iter().any(|c| c.name == "kapı/pano 1"));
    for base in ["aaa", "zigbee2mqtt ", "zigbee2mqtt\u{200b}"] {
        for topic in ["state", "info", "devices"] {
            let content = broker.retained(&format!("{BASE}/bridge/{topic}")).unwrap();
            broker.publish(&format!("{base}/bridge/{topic}"), content, true);
        }
    }
    let found = search(&bridge(&broker), LISTEN).await.unwrap();
    assert_eq!(names(&found), names(&alone));
    let installations = of(&found, Kind::Zigbee2mqtt);
    let installations: Vec<&str> = installations.iter().map(|c| &*c.name).collect();
    // What only looks like another one is not offered at all.
    assert_eq!(installations, ["aaa", BASE]);
}

/// A wildcard for any number of levels would take in the values of every device.
#[tokio::test]
async fn a_base_topic_with_several_levels_has_to_be_given() {
    let broker = open_broker().await;
    let _zigbee = at(&broker, "ev/zigbee", still()).await;
    let ep = bridge(&broker);
    assert_eq!(search(&ep, LISTEN).await.unwrap().claims, []);
    let found = search(&ep.with_option("base_topic", "ev/zigbee"), LISTEN).await;
    let found = found.unwrap();
    assert_eq!(
        of(&found, Kind::Zigbee2mqtt)[0].options["base_topic"],
        "ev/zigbee"
    );
    assert_eq!(of(&found, Kind::ZigbeeDevice).len(), 8);
}

#[tokio::test]
async fn a_device_that_is_announced_twice_is_shown_once() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, still()).await;
    for (id, name) in [
        ("zigbee2mqtt_0x00158d0001020304", "kapı"),
        (
            "zigbee2mqtt_bridge_0x00124b0012345678",
            "Zigbee2MQTT Bridge",
        ),
        ("depo", "Depo"),
    ] {
        let text = format!(r#"{{"dev":{{"ids":["{id}"],"name":"{name}"}}}}"#);
        let topic = format!("homeassistant/sensor/{id}/config");
        broker.publish(&topic, text.as_bytes(), true);
    }
    let found = search(&bridge(&broker), LISTEN).await.unwrap();
    let names: Vec<&str> = of(&found, Kind::HomeAssistant)
        .iter()
        .map(|c| &*c.name)
        .collect();
    assert_eq!(names, ["Depo"]);
}

#[tokio::test]
async fn somebody_elses_bridge_is_no_installation() {
    let broker = open_broker().await;
    for (topic, text) in [
        ("kapi/bridge/state", "online"),
        ("isik/bridge/state", "online"),
        ("isik/bridge/info", r#"{"version":"1.0"}"#),
        (
            "isik/bridge/devices",
            r#"[{"ieee_address":"0x00158d0001020304","friendly_name":"a"}]"#,
        ),
        ("klima/bridge/state", "ON"),
        (
            "klima/bridge/info",
            r#"{"version":"2.0.0","coordinator":{}}"#,
        ),
    ] {
        broker.publish(topic, text.as_bytes(), true);
    }
    assert_eq!(search(&bridge(&broker), LISTEN).await.unwrap().claims, []);
    assert_eq!(published(&broker), []);
}

#[tokio::test]
async fn a_device_that_cannot_be_read_is_shown_but_not_offered() {
    let broker = open_broker().await;
    let mut state = still();
    state.member("Koridor").name = "bridge/state/x".into();
    let _zigbee = network(&broker, state).await;
    let found = search(&bridge(&broker), LISTEN).await.unwrap();
    let odd = found
        .claims
        .iter()
        .find(|c| c.name == "bridge/state/x")
        .unwrap();
    assert!(odd.driver.is_none() && odd.options.is_empty());
}
