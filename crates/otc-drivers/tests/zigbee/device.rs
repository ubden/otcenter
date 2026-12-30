//! The driver for one device.

use otc_core::{Condition, Contact, Direction, Driver, DriverError, IoRange, IoSource};
use otc_drivers::mqtt::ZigbeeDeviceDriver;
use otc_sim::mqtt::*;
use serde_json::json;

use super::{network::*, plant::*};

#[tokio::test]
async fn it_is_found_by_its_address_whatever_its_name() {
    let broker = open_broker().await;
    let zigbee = network(&broker, still()).await;
    let ep = endpoint(&broker, "0x00158D0001020304");
    let door = ZigbeeDeviceDriver.identify(&ep).await.unwrap();
    assert_eq!(door.vendor.as_deref(), Some("Aqara"));
    assert_eq!(door.order_code.as_deref(), Some("MCCGQ11LM"));
    assert_eq!(door.model.as_deref(), Some("Door and window sensor"));
    assert_eq!(door.serial.as_deref(), Some(DOOR));
    assert_eq!(door.firmware.as_deref(), Some("3000-0001"));
    assert_eq!(door.name.as_deref(), Some("kapı/pano 1"));
    assert_eq!(door.extra["power_source"], "Battery");

    zigbee.set(|s| {
        s.rename("kapı/pano 1", "Yeni ad");
        s.hear("Yeni ad", json!({ "contact": false }));
    });
    let name = async || ZigbeeDeviceDriver.identify(&ep).await.unwrap().name;
    answer(name, |n| n.as_deref() == Some("Yeni ad")).await;
    until_heard(&zigbee, &ep, "Yeni ad", "contact", Some(0.0)).await;

    zigbee.set(|s| s.remove("Yeni ad"));
    let report = device_health(&ep, |r| codes(r) == ["zigbee.unlisted"]).await;
    assert_eq!(report.contact, Contact::Kept);
    let identity = ZigbeeDeviceDriver.identify(&ep).await;
    assert!(matches!(identity, Err(DriverError::Precondition(_))));
}

/// The old name must not leave a device behind that seems to be lost.
#[tokio::test]
async fn a_watched_device_stays_reachable_under_a_new_name() {
    let broker = open_broker().await;
    let zigbee = network(&broker, lively().with_availability()).await;
    let ep = endpoint(&broker, PLUG);
    device_health(&ep, |r| r.contact == Contact::Device).await;
    let old = format!("{BASE}/pres prizi/availability");
    assert!(broker.retained(&old).is_some());
    zigbee.set(|s| s.rename("pres prizi", "Pres 2"));
    until(|| broker.retained(&old).is_none()).await;
    let name = async || ZigbeeDeviceDriver.identify(&ep).await.unwrap().name;
    answer(name, |n| n.as_deref() == Some("Pres 2")).await;
    device_health(&ep, |r| r.contact == Contact::Device).await;

    // Another device takes the name that became free, and it is lost.
    zigbee.set(|s| {
        s.rename("Koridor", "pres prizi");
        s.member("pres prizi").online = false;
    });
    let corridor = endpoint(&broker, "0x0017880100000c01");
    let ask = async || ZigbeeDeviceDriver.health(&corridor).await;
    assert!(answer(ask, |r| r.is_err()).await.is_err());
    let report = ZigbeeDeviceDriver.health(&ep).await.unwrap();
    assert_eq!(report.contact, Contact::Device);

    // A removed one leaves its last word at the broker, and nobody takes it for news.
    zigbee.set(|s| s.remove("pres prizi"));
    let report = answer(ask, |r| r.is_ok()).await.unwrap();
    assert_eq!(codes(&report), ["zigbee.unlisted"]);
    assert!(broker.retained(&old).is_some());
}

/// A device speaks again and again until the driver has this value.
async fn until_heard(
    zigbee: &VirtualZigbee,
    ep: &otc_core::Endpoint,
    name: &str,
    address: &str,
    right: Option<f64>,
) -> otc_core::IoReport {
    let ask = async || {
        zigbee.set(|s| s.hear(name, json!({})));
        pause(30).await;
        ZigbeeDeviceDriver.read_io(ep, &[]).await.unwrap()
    };
    answer(ask, |r| value(r, address) == right).await
}

#[tokio::test]
async fn a_closed_contact_is_one_and_nothing_before_it_was_heard() {
    let broker = open_broker().await;
    let zigbee = network(&broker, still()).await;
    let ep = endpoint(&broker, DOOR);
    let first = ZigbeeDeviceDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(first.source, IoSource::Firmware);
    assert_eq!(first.points.len(), 1);
    assert_eq!(value(&first, "contact"), None);

    let closed = until_heard(&zigbee, &ep, "kapı/pano 1", "contact", Some(1.0)).await;
    assert_eq!(closed.points[0].direction, Direction::Input);
    assert_eq!(closed.points[0].label, "Contact");
    zigbee.set(|s| s.hear("kapı/pano 1", json!({ "contact": false })));
    until_heard(&zigbee, &ep, "kapı/pano 1", "contact", Some(0.0)).await;
    zigbee.set(|s| s.hear("kapı/pano 1", json!({ "contact": null })));
    until_heard(&zigbee, &ep, "kapı/pano 1", "contact", None).await;
}

#[tokio::test]
async fn relays_are_outputs_and_settings_are_no_points() {
    let broker = open_broker().await;
    let zigbee = network(&broker, still()).await;
    let ep = endpoint(&broker, RELAY);
    let report = until_heard(&zigbee, &ep, "röle kutusu", "state_l1", Some(1.0)).await;
    let points: Vec<_> = report
        .points
        .iter()
        .map(|p| (&*p.address, p.direction, p.value))
        .collect();
    assert_eq!(
        points,
        [
            ("state_l1", Direction::Output, Some(1.0)),
            ("state_l2", Direction::Output, Some(0.0)),
        ]
    );
    let read = async |start: &str, count| {
        let ranges = [IoRange::new(start, count)];
        let report = ZigbeeDeviceDriver.read_io(&ep, &ranges).await;
        report.map(|r| r.points.into_iter().map(|p| p.address).collect::<Vec<_>>())
    };
    assert_eq!(read("state_l2", 1).await.unwrap(), ["state_l2"]);
    assert_eq!(read("state_l1", 2).await.unwrap(), ["state_l1", "state_l2"]);
    for (start, count) in [("state_l2", 2), ("state", 1), ("action", 1), ("", 1)] {
        assert!(read(start, count).await.is_err(), "{start} {count}");
    }

    let plug = endpoint(&broker, PLUG);
    let plug = until_heard(&zigbee, &plug, "pres prizi", "state", Some(1.0)).await;
    assert_eq!(plug.points.len(), 1);
    let leak = endpoint(&broker, LEAK);
    let leak = until_heard(&zigbee, &leak, "kompresör su", "water_leak", Some(0.0)).await;
    assert_eq!(leak.points.len(), 2);
}

#[tokio::test]
async fn measured_values_carry_their_unit() {
    let broker = open_broker().await;
    let mut state = lively();
    state.member("pres prizi").retain = true;
    let _zigbee = network(&broker, state).await;
    let ep = endpoint(&broker, PLUG);
    let report = device_health(&ep, |r| metric(r, "power").is_some()).await;
    let of = |id: &str| {
        let m = metric(&report, id).unwrap();
        (m.value, &*m.unit, &*m.label.tr, &*m.label.en)
    };
    assert_eq!(of("power"), (412.0, "W", "Güç", "Power"));
    assert_eq!(of("current"), (1.83, "A", "Akım", "Current"));
    assert_eq!(of("energy"), (96.4, "kWh", "Enerji", "Energy"));
    assert_eq!(
        of("linkquality"),
        (160.0, "lqi", "Bağlantı kalitesi", "Linkquality")
    );
}

/// The way to the device is well, and yet it has never spoken.
#[tokio::test]
async fn a_listed_device_is_not_yet_heard() {
    let broker = open_broker().await;
    let zigbee = network(&broker, lively()).await;
    let ep = endpoint(&broker, DOOR);
    let report = device_health(&ep, |r| codes(r) == ["zigbee.not_heard"]).await;
    assert_eq!(
        (report.contact, report.condition),
        (Contact::Kept, Condition::Unknown)
    );
    // The counter in the regular report rises, although no value comes.
    let spoken = async || {
        zigbee.set(|s| s.whisper("kapı/pano 1"));
        pause(100).await;
        ZigbeeDeviceDriver.health(&ep).await.unwrap()
    };
    let report = answer(spoken, |r| r.contact == Contact::Device).await;
    assert_eq!((report.condition, codes(&report)), (Condition::Ok, vec![]));
    assert!(metric(&report, "last_heard").unwrap().value < 5.0);
}

/// Zigbee2MQTT repeats at its start what it had stored.
#[tokio::test]
async fn values_repeated_at_the_start_do_not_show_that_a_device_spoke() {
    let broker = open_broker().await;
    let ep = endpoint(&broker, DOOR);
    let first = network(&broker, lively()).await;
    device_health(&ep, |r| codes(r) == ["zigbee.not_heard"]).await;
    drop(first);
    device_health(&ep, |r| r.contact == Contact::WayLost).await;
    let _second = VirtualZigbee::start(broker.addr, BASE, None, lively());
    let report = device_health(&ep, |r| metric(r, "battery").is_some()).await;
    assert_eq!(report.contact, Contact::Kept, "{report:?}");
}

#[tokio::test]
async fn the_time_of_the_last_word_counts() {
    let broker = open_broker().await;
    let hours = |h| Some(jiff::Timestamp::now() - jiff::SignedDuration::from_hours(h));
    let mut state = lively();
    state.config["advanced"]["last_seen"] = "ISO_8601".into();
    state.devices.iter_mut().for_each(|d| d.retain = true);
    state.member("kapı/pano 1").seen = hours(20);
    state.member("Depo sıcaklığı").seen = hours(60);
    let _zigbee = network(&broker, state).await;

    // A door that nobody opens is silent for hours, and that is no finding.
    let door = device_health(&endpoint(&broker, DOOR), |r| r.contact == Contact::Device).await;
    assert_eq!((door.condition, codes(&door)), (Condition::Ok, vec![]));
    let age = metric(&door, "last_heard").unwrap().value;
    assert!((71_990.0..72_100.0).contains(&age), "{age}");

    let depot = endpoint(&broker, DEPOT);
    let depot = device_health(&depot, |r| codes(r) == ["zigbee.quiet"]).await;
    assert_eq!(
        (depot.contact, depot.condition),
        (Contact::Kept, Condition::Unknown)
    );
    let text = text_of(&depot, "zigbee.quiet");
    assert!(
        text.tr.starts_with("2 gün boyunca duyulmadı"),
        "{}",
        text.tr
    );
}

/// The demo plant lives on this: one message with its time is enough, and nobody waits for
/// the first report of the installation.
#[tokio::test]
async fn a_message_that_carries_its_time_counts_at_once() {
    let broker = open_broker().await;
    let state = ZigbeeState {
        health_every: None,
        ..ZigbeeState::plant()
    };
    let zigbee = network(&broker, state).await;
    let ep = endpoint(&broker, LEAK);
    ZigbeeDeviceDriver.health(&ep).await.unwrap();
    zigbee.set(|s| s.hear("kompresör su", json!({ "water_leak": true })));
    let report = device_health(&ep, |r| r.contact == Contact::Device).await;
    assert_eq!(
        (report.condition, codes(&report)),
        (Condition::Warning, vec!["zigbee.alarm.water_leak"])
    );
}

#[tokio::test]
async fn zigbee2mqtt_decides_only_about_devices_it_watches() {
    let broker = open_broker().await;
    let mut state = lively();
    state.config["devices"][PLUG]["availability"] = true.into();
    state.member("pres prizi").online = false;
    let zigbee = network(&broker, state).await;
    let ep = endpoint(&broker, PLUG);
    let ask = async || ZigbeeDeviceDriver.health(&ep).await;
    let gone = answer(ask, |r| r.is_err()).await.unwrap_err();
    assert!(
        matches!(&gone, DriverError::Unreachable(t) if t.contains("pres prizi")),
        "{gone}"
    );
    let io = ZigbeeDeviceDriver.read_io(&ep, &[]).await;
    assert!(matches!(io, Err(DriverError::Unreachable(_))));

    zigbee.set(|s| s.member("pres prizi").online = true);
    let back = answer(ask, |r| r.is_ok()).await.unwrap();
    assert_eq!(
        (back.contact, back.condition),
        (Contact::Device, Condition::Ok)
    );

    // The old word stays at the broker, but nobody stands behind it any more.
    zigbee.set(|s| s.member("pres prizi").online = false);
    assert!(answer(ask, |r| r.is_err()).await.is_err());
    zigbee.set(|s| s.config["devices"][PLUG]["availability"] = false.into());
    let report = answer(ask, |r| r.is_ok()).await.unwrap();
    assert_eq!(report.contact, Contact::Kept);
}

/// The computer may be gone for years: its last word about a device says nothing today.
#[tokio::test]
async fn an_old_word_about_a_device_does_not_make_it_unreachable() {
    let broker = open_broker().await;
    let mut state = still().with_availability();
    state.member("pres prizi").online = false;
    let zigbee = network(&broker, state).await;
    known(&broker, &format!("{BASE}/pres prizi/availability")).await;
    let ep = endpoint(&broker, PLUG);
    let report = ZigbeeDeviceDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&report), ["zigbee.not_live"]);
    assert_eq!(report.contact, Contact::Kept);
    // As soon as the installation is heard, its word counts.
    zigbee.set(|s| s.health_every = Some(std::time::Duration::from_millis(80)));
    let ask = async || ZigbeeDeviceDriver.health(&ep).await;
    assert!(answer(ask, |r| r.is_err()).await.is_err());
    // Zigbee2MQTT no longer watches a device that somebody has disabled.
    zigbee.set(|s| s.member("pres prizi").disabled = true);
    let report = answer(ask, |r| r.is_ok()).await.unwrap();
    assert_eq!(codes(&report), ["zigbee.disabled"]);
}

#[tokio::test]
async fn what_is_wrong_with_a_device_is_told() {
    let broker = open_broker().await;
    let mut state = lively();
    state.devices.iter_mut().for_each(|d| d.retain = true);
    state.hear("kapı/pano 1", json!({ "battery": 9 }));
    state.hear("kompresör su", json!({ "battery_low": true }));
    state.member("röle kutusu").interview = "FAILED";
    state.member("pres prizi").disabled = true;
    let zigbee = network(&broker, state).await;
    let of = async |ieee: &str, wanted: &[&str]| {
        let ep = endpoint(&broker, ieee);
        device_health(&ep, |r| {
            let codes = codes(r);
            wanted.iter().all(|w| codes.contains(w))
        })
        .await
    };
    let battery = of(DOOR, &["zigbee.battery"]).await;
    let text = text_of(&battery, "zigbee.battery");
    assert_eq!(
        text.tr,
        "Pil zayıf (%9). Pili değiştirin. Eski bir kayıt, yaşı bilinmiyor."
    );
    of(LEAK, &["zigbee.battery"]).await;
    zigbee.set(|s| s.hear("kompresör su", json!({ "water_leak": true })));
    let leak = of(LEAK, &["zigbee.alarm.water_leak"]).await;
    let text = text_of(&leak, "zigbee.alarm.water_leak");
    assert_eq!(text.tr, "Sensör su algıladı.");
    zigbee.set(|s| s.hear("kompresör su", json!({ "water_leak": false })));
    let ep = endpoint(&broker, LEAK);
    device_health(&ep, |r| !codes(r).contains(&"zigbee.alarm.water_leak")).await;
    of(RELAY, &["zigbee.interview"]).await;
    of(UNSUPPORTED, &["zigbee.unsupported"]).await;
    let disabled = of(PLUG, &["zigbee.disabled"]).await;
    assert_eq!(disabled.contact, Contact::Kept);

    zigbee.set(|s| s.config["advanced"]["output"] = "attribute".into());
    of(DOOR, &["zigbee.output"]).await;
    let io = ZigbeeDeviceDriver
        .read_io(&endpoint(&broker, DOOR), &[])
        .await;
    assert!(matches!(io, Err(DriverError::Unsupported(_))), "{io:?}");
}

#[tokio::test]
async fn an_address_is_needed() {
    let broker = open_broker().await;
    for wrong in [
        "",
        "Koridor",
        "0x12",
        "0x00158d000102030g",
        "+",
        "00158d0001020304",
    ] {
        let ep = endpoint(&broker, wrong);
        let answer = ZigbeeDeviceDriver.health(&ep).await;
        assert!(
            matches!(answer, Err(DriverError::Precondition(_))),
            "{wrong}"
        );
    }
    assert_eq!(broker.seen(), []);
}

/// All devices of both installations share one connection per broker.
#[tokio::test]
async fn many_devices_need_one_connection() {
    let broker = open_broker().await;
    let _zigbee = network(&broker, lively()).await;
    let _other = at(&broker, "depo", lively()).await;
    for base in [BASE, "depo"] {
        for ieee in [DOOR, DEPOT, LEAK, PLUG, RELAY] {
            let ep = endpoint(&broker, ieee).with_option("base_topic", base);
            ZigbeeDeviceDriver.identify(&ep).await.unwrap();
            ZigbeeDeviceDriver.read_io(&ep, &[]).await.unwrap();
        }
    }
    assert_eq!(sign_ins(&broker), 1);
}
