//! The driver for Zigbee2MQTT itself.

use otc_core::{Condition, Contact, Driver, DriverError, Endpoint, Fingerprint, Severity};
use otc_drivers::mqtt::ZigbeeDeviceDriver;
use otc_sim::mqtt::*;

use super::{network::*, plant::*};

#[tokio::test]
async fn it_tells_its_version_and_its_stick() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, still()).await;
    let identity = driver().identify(&bridge(&broker)).await.unwrap();
    assert_eq!(identity.model.as_deref(), Some("Zigbee2MQTT"));
    assert_eq!(identity.firmware.as_deref(), Some("2.14.4"));
    assert_eq!(identity.serial.as_deref(), Some("0x00124b0012345678"));
    assert_eq!(identity.vendor, None);
    let extra = |key: &str| identity.extra.get(key).map(String::as_str);
    assert_eq!(extra("coordinator"), Some("zStack3x0"));
    assert_eq!(extra("coordinator_firmware"), Some("20210319"));
    assert_eq!(
        (extra("channel"), extra("pan_id")),
        (Some("11"), Some("6754"))
    );
}

#[tokio::test]
async fn a_healthy_installation() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, lively().with_availability()).await;
    let report = heard(&bridge(&broker)).await;
    assert_eq!(report.condition, Condition::Ok);
    assert_eq!(codes(&report), ["zigbee.unsupported"]);
    let value = |id| metric(&report, id).map(|m| m.value);
    assert_eq!(value("devices"), Some(8.0));
    assert_eq!(value("devices_offline"), Some(0.0));
    assert_eq!(value("memory_used"), Some(148.2));
    assert!(value("uptime").unwrap() >= 86_412.0);
}

/// The broker repeats `online` for years after the computer was thrown away.
#[tokio::test]
async fn a_stored_online_is_not_contact() {
    let broker = open_broker().await;
    let zigbee = network(&broker, still()).await;
    let report = driver().health(&bridge(&broker)).await.unwrap();
    assert_eq!(report.contact, Contact::Kept);
    assert!(codes(&report).contains(&"zigbee.not_live"), "{report:?}");
    // Any word from it is enough.
    zigbee.set(|s| s.restart_required = true);
    let report = heard(&bridge(&broker)).await;
    assert_eq!(codes(&report), ["zigbee.restart", "zigbee.unsupported"]);
}

#[tokio::test]
async fn when_it_stops_its_devices_are_unknown_and_not_broken() {
    let broker = open_broker().await;
    let zigbee = network(&broker, lively().with_availability()).await;
    let ep = bridge(&broker);
    heard(&ep).await;
    drop(zigbee);
    let gone = answer(async || driver().health(&ep).await, |r| r.is_err()).await;
    assert!(matches!(gone, Err(DriverError::Unreachable(_))), "{gone:?}");
    // Its own word about the devices still stands at the broker.
    assert!(
        broker
            .retained("zigbee2mqtt/Koridor/availability")
            .is_some()
    );
    let mut findings = Vec::new();
    for ieee in [DOOR, PLUG] {
        let ep = endpoint(&broker, ieee);
        let report = ZigbeeDeviceDriver.health(&ep).await.unwrap();
        is_broker_trouble(&report, "zigbee.bridge_offline");
        findings.push(report.diagnostics);
        let io = ZigbeeDeviceDriver.read_io(&ep, &[]).await;
        assert!(matches!(io, Err(DriverError::Unreachable(_))));
    }
    // The same words, so they become one alarm.
    assert_eq!(findings[0], findings[1]);
}

#[tokio::test]
async fn nothing_under_the_base_topic_is_no_verdict() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, lively()).await;
    let ep = bridge(&broker).with_option("base_topic", "zigbee");
    let report = driver().health(&ep).await.unwrap();
    assert_eq!(
        (report.contact, report.condition),
        (Contact::Kept, Condition::Unknown)
    );
    assert_eq!(codes(&report), ["zigbee.no_bridge"]);
    let identity = driver().identify(&ep).await;
    assert!(matches!(identity, Err(DriverError::Unreachable(_))));

    let device = endpoint(&broker, DOOR).with_option("base_topic", "zigbee");
    let report = ZigbeeDeviceDriver.health(&device).await.unwrap();
    assert_eq!(codes(&report), ["zigbee.no_bridge"]);

    for wrong in ["#", "a/+", "/a", "a//b", "zigbee2mqtt/bridge", "a\u{0}"] {
        let ep = bridge(&broker).with_option("base_topic", wrong);
        let answer = driver().health(&ep).await;
        assert!(
            matches!(answer, Err(DriverError::Precondition(_))),
            "{wrong:?}"
        );
    }
}

/// Without stored messages nothing comes until somebody speaks.
#[tokio::test]
async fn an_installation_that_stores_nothing_is_heard_when_it_speaks() {
    let broker = open_broker().await;
    let zigbee = VirtualZigbee::start(
        broker.addr,
        BASE,
        None,
        ZigbeeState {
            retains: false,
            ..still()
        },
    );
    let ep = bridge(&broker);
    until(|| broker.clients().len() == 1).await;
    let report = driver().health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["zigbee.no_bridge"]);
    // It connects again and introduces itself again.
    drop(zigbee);
    let state = ZigbeeState {
        retains: false,
        ..lively()
    };
    let _zigbee = VirtualZigbee::start(broker.addr, BASE, None, state);
    assert_eq!(heard(&ep).await.condition, Condition::Ok);
}

#[tokio::test]
async fn every_device_has_findings_of_its_own() {
    let broker = open_broker().await;
    let mut state = lively().with_availability();
    for name in ["Koridor", "Depo sıcaklığı"] {
        state.member(name).online = false;
    }
    state.devices[6].interview = "FAILED";
    let interview = format!("zigbee.interview.{}", state.devices[6].ieee);
    state.devices[7].disabled = true;
    state.pairing = true;
    let _zigbee = network(&broker, state).await;
    let report = heard(&bridge(&broker)).await;
    assert_eq!(report.condition, Condition::Warning);
    // One that comes back must not hide behind another that is gone.
    let depot = format!("zigbee.unreachable.{DEPOT}");
    let corridor = format!("zigbee.unreachable.{CORRIDOR}");
    assert_eq!(
        codes(&report),
        [
            &*depot,
            &*corridor,
            &*interview,
            "zigbee.pairing",
            "zigbee.unsupported"
        ]
    );
    let text = text_of(&report, &depot);
    assert_eq!(text.tr, "Zigbee2MQTT şu cihaza ulaşamıyor: Depo sıcaklığı.");
    assert!(text.en.ends_with("device: Depo sıcaklığı."), "{}", text.en);
    let pairing = report
        .diagnostics
        .iter()
        .find(|d| d.code == "zigbee.pairing");
    assert_eq!(pairing.unwrap().severity, Severity::Info);
    assert_eq!(metric(&report, "devices_offline").unwrap().value, 2.0);
}

/// A word from the time when it still watched the devices.
#[tokio::test]
async fn an_old_offline_counts_only_while_devices_are_watched() {
    let broker = open_broker().await;
    let mut state = lively().with_availability();
    state.member("Koridor").online = false;
    let zigbee = network(&broker, state).await;
    let ep = bridge(&broker);
    let report = heard(&ep).await;
    let gone = format!("zigbee.unreachable.{CORRIDOR}");
    assert!(codes(&report).contains(&&*gone));
    zigbee.set(|s| s.config["availability"]["enabled"] = false.into());
    let without = async || codes(&heard(&ep).await).join(" ");
    answer(without, |c| c == "zigbee.unsupported").await;
    assert!(
        broker
            .retained("zigbee2mqtt/Koridor/availability")
            .is_some()
    );
}

#[tokio::test]
async fn topics_that_are_closed_to_the_account_are_told() {
    let closed = |topic: &str| Rules {
        closed: vec![topic.into()],
        ..Rules::default()
    };
    let one = broker(closed("zigbee2mqtt/Koridor/availability")).await;
    let _zigbee = network(&one, lively().with_availability()).await;
    let report = heard(&bridge(&one)).await;
    assert_eq!(codes(&report), ["zigbee.hidden", "zigbee.unsupported"]);
    assert!(metric(&report, "devices_offline").is_none());

    let all = broker(closed("zigbee2mqtt/bridge/info")).await;
    let _zigbee = network(&all, lively()).await;
    let answer = driver().health(&bridge(&all)).await;
    assert!(
        matches!(answer, Err(DriverError::Protected(_))),
        "{answer:?}"
    );
}

#[tokio::test]
async fn an_old_release_and_a_base_topic_with_several_levels() {
    let broker = open_broker().await;
    let state = ZigbeeState {
        version: "1.42.0".into(),
        plain: true,
        ..lively().with_availability()
    };
    let _zigbee = at(&broker, "ev/zemin kat", state).await;
    let ep = bridge(&broker).with_option("base_topic", "ev/zemin kat");
    assert_eq!(heard(&ep).await.condition, Condition::Ok);
    let door = endpoint(&broker, DOOR).with_option("base_topic", "ev/zemin kat");
    device_health(&door, |r| r.contact == Contact::Device).await;
}

#[tokio::test]
async fn trouble_with_the_broker_is_not_trouble_with_zigbee() {
    let rules = Rules {
        accounts: vec![("otc".into(), "dogru".into())],
        ..Rules::default()
    };
    let broker = broker(rules).await;
    let ep = bridge(&broker);
    for wrong in [login(&ep, "otc", "yanlis"), ep.clone()] {
        let report = driver().health(&wrong).await.unwrap();
        is_broker_trouble(&report, "mqtt.login");
        assert_eq!(driver().identify(&wrong).await, Err(DriverError::Auth));
    }
    // The refused account is not tried again, not even for a device or a backup.
    let wrong = login(&endpoint(&broker, DOOR), "otc", "yanlis");
    let before = sign_ins(&broker);
    is_broker_trouble(
        &ZigbeeDeviceDriver.health(&wrong).await.unwrap(),
        "mqtt.login",
    );
    assert_eq!(sign_ins(&broker), before);

    let port = broker.addr.port();
    drop(broker);
    let mut ep = login(&Endpoint::new("127.0.0.1").with_port(port), "otc", "dogru");
    ep.timeout = std::time::Duration::from_secs(3);
    is_broker_trouble(&driver().health(&ep).await.unwrap(), "mqtt.broker");
}

#[tokio::test]
async fn the_fingerprint_follows_the_settings_and_not_the_day() {
    let broker = open_broker().await;
    let zigbee = network(&broker, lively()).await;
    let ep = bridge(&broker);
    let print = async || driver().fingerprint(&ep).await.unwrap();
    let first: Fingerprint = print().await;
    zigbee.set(|s| {
        s.hear("Koridor", serde_json::json!({ "occupancy": true }));
        s.pairing = true;
        s.restart_required = true;
        s.member("Koridor").interview = "PENDING";
        s.member("Koridor").network_address = 7;
        s.config["mqtt"]["user"] = "baska".into();
        s.config["my_extension"]["password"] = "baska".into();
    });
    answer(
        async || heard(&ep).await,
        |r| codes(r).contains(&"zigbee.pairing"),
    )
    .await;
    assert_eq!(print().await, first);

    let changed = async |wanted: &[&str], before: &Fingerprint| {
        let now = answer(print, |f| f.value != before.value).await;
        let differs = |name: &str| now.parts[name] != before.parts[name];
        let parts: Vec<&str> = ["devices", "installation", "settings"]
            .into_iter()
            .filter(|p| differs(p))
            .collect();
        assert_eq!(parts, wanted);
        now
    };
    zigbee.set(|s| s.config["advanced"]["channel"] = 25.into());
    let second = changed(&["settings"], &first).await;
    // The names stand in the settings as well.
    zigbee.set(|s| s.remove("Koridor"));
    changed(&["devices", "settings"], &second).await;
}
