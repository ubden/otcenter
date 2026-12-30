//! The one request: a copy of the folder `data`.

use std::{
    io::{Cursor, Read},
    time::{Duration, Instant},
};

use otc_core::{ArtifactClass, Capture, Driver, DriverError, DriverResult, Endpoint, Progress};
use otc_drivers::mqtt::ZigbeeDeviceDriver;
use otc_sim::mqtt::*;

use super::{network::*, plant::*};

fn allowed(broker: &MqttBroker) -> Endpoint {
    bridge(broker).with_option("backup", "on")
}

async fn capture(ep: &Endpoint) -> DriverResult<Capture> {
    driver().capture(ep, &Progress::silent()).await
}

/// A fresh plant whose backup ends like this. Also checks that it was asked only once.
async fn ends(backup: ZigbeeBackup) -> (DriverResult<Capture>, Option<Vec<u8>>) {
    let broker = open_broker().await;
    let state = ZigbeeState { backup, ..still() };
    let zigbee = network(&broker, state).await;
    let result = capture(&allowed(&broker)).await;
    assert_eq!(published(&broker).len(), 1, "{backup:?}");
    (result, zigbee.get(|s| s.sent.clone()))
}

/// All files in the archive, one after the other.
fn unpacked(zip: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
    let mut all = String::new();
    for i in 0..zip.len() {
        zip.by_index(i).unwrap().read_to_string(&mut all).unwrap();
    }
    all
}

fn shown(capture: &Capture) -> String {
    let texts = capture
        .missing
        .iter()
        .map(|t| format!("{}\n{}\n", t.tr, t.en));
    texts.collect()
}

#[tokio::test]
async fn the_archive_is_kept_as_it_came() {
    let (capture, sent) = ends(ZigbeeBackup::Whole).await;
    let capture = capture.unwrap();
    let [zip, text] = &capture.artifacts[..] else {
        panic!("{:?}", capture.included);
    };
    assert_eq!(
        (&*zip.path, zip.class),
        ("zigbee2mqtt.zip", ArtifactClass::SecurityMetadata)
    );
    assert_eq!(Some(&zip.bytes), sent.as_ref());
    assert_eq!(
        (&*text.path, text.class),
        ("zigbee2mqtt.txt", ArtifactClass::Configuration)
    );
    assert!(capture.restorable);
    assert_eq!(capture.identity.firmware.as_deref(), Some("2.14.4"));
    assert!(!shown(&capture).contains("alınamadı"));
    // More than the documentation says is not promised.
    assert!(shown(&capture).contains("gerçek çubukla denenmedi"));
    // The simulated connection is not encrypted, and that is said.
    assert!(shown(&capture).contains("şifreli değil"));

    let text = std::str::from_utf8(&text.bytes).unwrap();
    for line in [
        "version: 2.14.4",
        "coordinator: zStack3x0",
        "advanced.channel: 11",
        "mqtt.server: \"mqtt://localhost:1883\"",
        "my_extension.password: \"gizli\"",
        "0x00158d0001020304: \"kapı/pano 1\", maker \"Aqara\", model \"MCCGQ11LM\", software \"3000-0001\"",
    ] {
        assert!(
            text.lines().any(|l| l == line),
            "{line} is missing in\n{text}"
        );
    }
}

/// Whatever is readable goes into a history that is not encrypted.
#[tokio::test]
async fn no_secret_is_readable_anywhere() {
    let broker = open_broker().await;
    let zigbee = network(&broker, lively()).await;
    let ep = allowed(&broker);
    let capture = capture(&ep).await.unwrap();
    let zip = unpacked(&capture.artifacts[0].bytes);
    let mut seen = vec![
        String::from_utf8(capture.artifacts[1].bytes.clone()).unwrap(),
        format!("{:?} {}", capture.identity, shown(&capture)),
        format!("{:?}", driver().fingerprint(&ep).await.unwrap()),
        format!("{:?}", heard(&ep).await),
    ];
    for ieee in [DOOR, PLUG] {
        let ep = endpoint(&broker, ieee);
        seen.push(format!("{:?}", ZigbeeDeviceDriver.identify(&ep).await));
        seen.push(format!("{:?}", ZigbeeDeviceDriver.health(&ep).await));
        seen.push(format!("{:?}", ZigbeeDeviceDriver.read_io(&ep, &[]).await));
    }
    for backup in [
        ZigbeeBackup::Damaged,
        ZigbeeBackup::CutText,
        ZigbeeBackup::Refused,
    ] {
        zigbee.set(|s| s.backup = backup);
        let e = driver()
            .capture(&ep, &Progress::silent())
            .await
            .unwrap_err();
        seen.push(format!("{e} {e:?}"));
    }
    for secret in ZIGBEE_SECRETS {
        assert!(zip.contains(secret), "{secret} is not even in the archive");
        for text in &seen {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
    }
}

#[tokio::test]
async fn a_stick_that_was_not_saved_is_told() {
    for backup in [
        ZigbeeBackup::NoStick,
        ZigbeeBackup::OldStick,
        ZigbeeBackup::OtherStick,
    ] {
        let (capture, sent) = ends(backup).await;
        let capture = capture.unwrap();
        assert_eq!(Some(&capture.artifacts[0].bytes), sent.as_ref());
        assert!(!capture.restorable, "{backup:?}");
        let text = shown(&capture);
        assert!(
            text.contains("(zStack3x0) ağ yedeği alınamadı"),
            "{backup:?} {text}"
        );
    }
    // The documentation contradicts itself about this stick, so a copy proves nothing.
    let broker = open_broker().await;
    let state = ZigbeeState {
        stick_kind: "ConBee2/RaspBee2",
        ..still()
    };
    let _zigbee = network(&broker, state).await;
    assert!(!capture(&allowed(&broker)).await.unwrap().restorable);
}

#[tokio::test]
async fn nothing_is_kept_when_the_archive_is_not_whole() {
    for (backup, word) in [
        (ZigbeeBackup::CutText, "arrived damaged"),
        (ZigbeeBackup::CutZip, "no whole ZIP"),
        (ZigbeeBackup::Damaged, "damaged"),
        (ZigbeeBackup::NoDeviceList, "database.db is missing"),
        (ZigbeeBackup::Refused, "no space left on device, write[31m"),
    ] {
        let e = ends(backup).await.0.unwrap_err();
        assert!(
            matches!(&e, DriverError::Protocol(t) if t.contains(word)),
            "{backup:?} {e}"
        );
    }
}

/// These errors must not look like trouble that passes: the plan for backups would ask
/// again within the hour.
#[tokio::test]
async fn silence_ends_the_attempt_without_a_second_one() {
    for backup in [
        ZigbeeBackup::Silent,
        ZigbeeBackup::ForSomebodyElse,
        ZigbeeBackup::BrokenJson,
    ] {
        let begin = Instant::now();
        let e = ends(backup).await.0.unwrap_err();
        assert!(
            matches!(&e, DriverError::Precondition(t) if t.contains("no answer")),
            "{e}"
        );
        assert!(begin.elapsed() >= Duration::from_millis(1500), "{backup:?}");
    }
}

#[tokio::test]
async fn a_late_answer_is_still_taken() {
    let broker = open_broker().await;
    let state = ZigbeeState {
        backup_takes: Duration::from_millis(1000),
        ..still()
    };
    let zigbee = network(&broker, state).await;
    let ep = allowed(&broker);
    let first = tokio::spawn({
        let ep = ep.clone();
        async move { capture(&ep).await }
    });
    until(|| zigbee.get(|s| s.obeyed.len()) == 1).await;
    // Zigbee2MQTT has no lock of its own.
    let second = capture(&ep).await;
    assert!(matches!(&second, Err(DriverError::Precondition(t)) if t.contains("already running")));
    assert!(first.await.unwrap().unwrap().restorable);
    assert_eq!(zigbee.get(|s| s.obeyed.len()), 1);
    // The way is free again.
    assert!(capture(&ep).await.is_ok());
}

/// The broker cuts the connection of Zigbee2MQTT, not ours.
#[tokio::test]
async fn an_answer_too_large_for_the_broker_is_explained() {
    let broker = open_broker().await;
    let state = ZigbeeState {
        backup: ZigbeeBackup::TooLarge,
        ..still()
    };
    let _zigbee = network(&broker, state).await;
    let long = otc_drivers::mqtt::Zigbee2MqttDriver {
        patience: Duration::from_secs(30),
    };
    let begin = Instant::now();
    let e = long
        .capture(&allowed(&broker), &Progress::silent())
        .await
        .unwrap_err();
    assert!(
        matches!(&e, DriverError::Precondition(t) if t.contains("max_packet_size")),
        "{e}"
    );
    assert!(begin.elapsed() < Duration::from_secs(15));
}

/// Somebody has left an answer at the broker, with the right shape.
#[tokio::test]
async fn a_stored_answer_belongs_to_another_time() {
    let broker = open_broker().await;
    let state = ZigbeeState {
        backup: ZigbeeBackup::Silent,
        ..still()
    };
    let _zigbee = network(&broker, state).await;
    let fake = br#"{"data":{"zip":"UEs="},"status":"ok"}"#;
    broker.publish("zigbee2mqtt/bridge/response/backup", fake, true);
    let e = capture(&allowed(&broker)).await.unwrap_err();
    assert!(e.to_string().contains("no answer"), "{e}");
}

#[tokio::test]
async fn it_is_asked_only_when_somebody_allowed_it_and_somebody_is_there() {
    let broker = open_broker().await;
    let zigbee = network(&broker, still()).await;
    for ep in [
        bridge(&broker),
        bridge(&broker).with_option("backup", "off"),
    ] {
        let e = capture(&ep).await.unwrap_err();
        assert!(matches!(e, DriverError::Precondition(_)), "{e}");
    }
    assert!(ours(&broker).is_empty());
    drop(zigbee);
    until(|| broker.clients().is_empty()).await;
    let e = capture(&allowed(&broker)).await.unwrap_err();
    assert!(matches!(e, DriverError::Unreachable(_)), "{e}");
    assert_eq!(published(&broker), []);
}

#[tokio::test]
async fn a_closed_answer_is_found_out_before_asking() {
    let rules = Rules {
        closed: vec!["zigbee2mqtt/bridge/response/backup".into()],
        ..Rules::default()
    };
    let broker = broker(rules).await;
    let _zigbee = network(&broker, still()).await;
    let e = capture(&allowed(&broker)).await.unwrap_err();
    assert!(matches!(e, DriverError::Protected(_)), "{e}");
    assert_eq!(published(&broker), []);
}
