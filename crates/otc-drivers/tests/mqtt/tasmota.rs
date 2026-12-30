//! Boards with Tasmota.

use otc_core::{Condition, Contact, Direction, Driver, DriverError, IoRange};
use otc_drivers::mqtt::TasmotaDriver;
use otc_sim::mqtt::*;

use super::plant::*;

#[tokio::test]
async fn a_board_tells_who_it_is() {
    let broker = open_broker().await;
    let _board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    let id = TasmotaDriver.identify(&ep).await.unwrap();
    assert_eq!(
        id.firmware.as_deref(),
        Some("Tasmota 16.1.0(release-tasmota)")
    );
    assert_eq!(id.model.as_deref(), Some("ESP8266EX"));
    assert_eq!(id.serial.as_deref(), Some("5C:CF:7F:11:22:33"));
    assert_eq!(id.name.as_deref(), Some("Pompa"));
    assert_eq!(id.extra["ip"], "10.0.4.31");
    // Names of the Wi-Fi and of the broker account are nobody's business.
    let all = format!("{id:?}");
    assert!(!all.contains("Fabrika-IoT") && !all.contains("10.0.1.5"));
    assert!(matches!(
        TasmotaDriver.fingerprint(&ep).await,
        Err(DriverError::Unsupported(_))
    ));
}

#[tokio::test]
async fn pins_show_function_and_level() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    // Tasmota answers in two ways, depending on SetOption4.
    for own_topics in [false, true] {
        board.set(|s| s.own_topics = own_topics);
        board.set(|s| *s.levels.get_mut(&14).unwrap() = false);
        let report = TasmotaDriver.read_io(&ep, &[]).await.unwrap();
        assert_eq!(report.points.len(), 8);
        assert_eq!(value(&report, "GPIO12"), Some(1.0));
        assert_eq!(value(&report, "GPIO14"), Some(0.0));
        assert_eq!(value(&report, "GPIO15"), None, "a PWM pin has no level");
        assert_eq!(value(&report, "GPIO1"), None, "a free pin has no level");
        board.set(|s| *s.levels.get_mut(&14).unwrap() = true);
        let range = [IoRange::new("GPIO14", 1)];
        let report = TasmotaDriver.read_io(&ep, &range).await.unwrap();
        assert_eq!(report.points.len(), 1);
        assert_eq!(report.points[0].value, Some(1.0));
        assert_eq!(report.points[0].label, "Switch1");
        assert_eq!(report.points[0].direction, Direction::Input);
    }
    let asked = |what: &str| questions(&broker, what).len();
    assert_eq!((asked("GPIO"), asked("GPIORead")), (1, 4));
    assert_eq!(questions(&broker, "GPIO"), ["255"]);
}

fn questions(broker: &MqttBroker, command: &str) -> Vec<String> {
    let topic = format!("cmnd/pompa/{command}");
    let mut all = published(broker);
    all.retain(|(t, _)| *t == topic);
    all.into_iter().map(|(_, payload)| payload).collect()
}

/// `GPIO 255` would make relay 32 of pin 1 there and restart the board.
#[tokio::test]
async fn an_old_esp32_is_asked_in_a_way_that_changes_nothing() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::old_esp32()).await;
    let before = board.state.lock().unwrap().pins.clone();
    let ep = endpoint(&broker, "pompa");
    let report = TasmotaDriver.read_io(&ep, &[]).await.unwrap();
    assert_eq!(value(&report, "GPIO12"), Some(1.0));
    assert_eq!(value(&report, "GPIO14"), Some(0.0));
    let of = |address: &str| report.points.iter().find(|p| p.address == address);
    assert_eq!(of("GPIO12").unwrap().label, "Relay1");
    // The board does not tell what a pin fixed by its module does.
    let fixed = of("GPIO5").unwrap();
    assert_eq!((fixed.value, fixed.direction), (None, Direction::Other));
    TasmotaDriver.identify(&ep).await.unwrap();
    TasmotaDriver.health(&ep).await.unwrap();
    {
        let state = board.state.lock().unwrap();
        assert_eq!(state.obeyed, []);
        assert_eq!(state.pins, before);
    }
    assert_eq!(questions(&broker, "GPIO"), [""]);

    // The simulator can tell the difference: this is what the short way would have done.
    until(|| {
        broker.publish("cmnd/pompa/GPIO", b"255", false);
        !board.state.lock().unwrap().obeyed.is_empty()
    })
    .await;
    assert_eq!(board.state.lock().unwrap().pins[&1], (255, "Relay32"));
}

#[tokio::test]
async fn a_release_without_levels_is_not_asked_for_them() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    for version in ["13.2.0(tasmota)", "of my own"] {
        board.set(|s| s.version = version.into());
        let answer = TasmotaDriver.read_io(&ep, &[]).await;
        assert!(
            matches!(answer, Err(DriverError::Unsupported(_))),
            "{version}: {answer:?}"
        );
    }
    assert!(questions(&broker, "GPIORead").is_empty());
    assert!(questions(&broker, "GPIO").is_empty());
}

/// The options of one device must not end the connection of the others.
#[tokio::test]
async fn a_wrong_option_harms_no_other_device() {
    let broker = open_broker().await;
    let _board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    TasmotaDriver.identify(&ep).await.unwrap();
    for full in ["%prefix%-%topic%/", "otc/v1/%topic%/%prefix%/"] {
        let wrong = endpoint(&broker, "fan").with_option("full_topic", full);
        let answer = TasmotaDriver.health(&wrong).await;
        assert!(
            matches!(answer, Err(DriverError::Precondition(_))),
            "{full}: {answer:?}"
        );
    }
    pause(200).await;
    TasmotaDriver.identify(&ep).await.unwrap();
    assert_eq!(sign_ins(&broker), 1);
}

/// All that is known of this board is what the broker had stored.
#[tokio::test]
async fn a_stored_sign_of_life_is_not_contact() {
    let broker = open_broker().await;
    broker.publish("tele/pompa/LWT", b"Online", true);
    let report = TasmotaDriver.health(&endpoint(&broker, "pompa")).await;
    let report = report.unwrap();
    assert_eq!(codes(&report), ["tasmota.no_answer"]);
    assert_eq!(report.contact, Contact::Kept);
    assert!(report.metrics.is_empty());
}

/// The right name around values of the wrong kind.
#[tokio::test]
async fn an_answer_of_the_wrong_kind_is_not_called_silence() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    board.set(|s| s.trouble = TasmotaTrouble::Mute);
    let ep = endpoint(&broker, "pompa");
    let wrong = async {
        loop {
            let state = br#"{"StatusSTS":{"UptimeSec":"long","Heap":[]}}"#;
            broker.publish("stat/pompa/STATUS11", state, false);
            broker.publish(
                "stat/pompa/STATUS2",
                br#"{"StatusFWR":{"Version":5}}"#,
                false,
            );
            pause(50).await;
        }
    };
    let asked = async {
        let health = TasmotaDriver.health(&ep).await.map(drop);
        [health, TasmotaDriver.read_io(&ep, &[]).await.map(drop)]
    };
    let answers = tokio::select! {
        answers = asked => answers,
        () = wrong => unreachable!(),
    };
    for answer in answers {
        assert!(
            matches!(answer, Err(DriverError::Protocol(_))),
            "{answer:?}"
        );
    }
}

#[tokio::test]
async fn health_follows_the_fault_switch() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    let well = TasmotaDriver.health(&ep).await.unwrap();
    assert_eq!(well.condition, Condition::Ok, "{well:?}");
    assert_eq!(well.unjudged, [""; 0]);
    let metric = |id: &str| well.metrics.iter().find(|m| m.id == id).unwrap().value;
    assert_eq!(metric("wifi_signal"), -58.0);
    assert_eq!(metric("heap_free"), 25.0);

    board.set(TasmotaState::crash);
    let bad = TasmotaDriver.health(&ep).await.unwrap();
    assert_eq!(bad.condition, Condition::Warning);
    assert_eq!(codes(&bad), ["tasmota.reset", "tasmota.crash"]);

    board.set(|s| {
        s.recover();
        (s.heap, s.signal) = (4, -88);
    });
    let bad = TasmotaDriver.health(&ep).await.unwrap();
    assert_eq!(codes(&bad), ["tasmota.memory", "tasmota.wifi"]);
}

#[tokio::test]
async fn a_changed_full_topic_is_followed() {
    let broker = open_broker().await;
    let full = "fabrika/%topic%/%prefix%/";
    let state = TasmotaState::relay_box();
    let _board = VirtualTasmota::start(broker.addr, "pompa", full, None, state);
    known(&broker, "fabrika/pompa/tele/LWT").await;
    let ep = endpoint(&broker, "pompa").with_option("full_topic", full);
    assert!(TasmotaDriver.identify(&ep).await.is_ok());
}

#[tokio::test]
async fn a_pulled_plug_and_an_unknown_name() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    TasmotaDriver.health(&ep).await.unwrap();
    drop(board);
    pause(200).await;
    let gone = TasmotaDriver.health(&ep).await;
    assert!(
        matches!(&gone, Err(DriverError::Unreachable(why)) if why.contains("has lost")),
        "{gone:?}"
    );
    let unknown = TasmotaDriver.health(&endpoint(&broker, "yok")).await;
    assert!(
        matches!(&unknown, Err(DriverError::Unreachable(why)) if why.contains("no board")),
        "{unknown:?}"
    );
}

#[tokio::test]
async fn silence_and_nonsense_are_no_values() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    let ep = endpoint(&broker, "pompa");
    board.set(|s| s.trouble = TasmotaTrouble::Mute);
    let report = TasmotaDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Warning);
    assert_eq!(codes(&report), ["tasmota.no_answer"]);
    assert!(report.metrics.is_empty());
    // It speaks but does not tell everything, so what was wrong before is not over.
    let topic = "tele/pompa/STATE";
    broker.publish(topic, br#"{"UptimeSec":90000,"Heap":25}"#, false);
    let heard = async || TasmotaDriver.health(&ep).await.unwrap();
    let report = answer(heard, |h| h.contact == Contact::Device).await;
    assert_eq!(codes(&report), ["tasmota.no_answer"]);
    assert_eq!(report.unjudged, ["tasmota.wifi"]);
    let pins = TasmotaDriver.read_io(&ep, &[]).await;
    assert!(
        matches!(pins, Err(DriverError::Precondition(_))),
        "{pins:?}"
    );

    for trouble in [TasmotaTrouble::Garbage, TasmotaTrouble::Nonsense] {
        board.set(|s| s.trouble = trouble);
        for answer in [
            TasmotaDriver.health(&ep).await.map(drop),
            TasmotaDriver.identify(&ep).await.map(drop),
            TasmotaDriver.read_io(&ep, &[]).await.map(drop),
        ] {
            assert!(
                matches!(answer, Err(DriverError::Protocol(_))),
                "{trouble:?}: {answer:?}"
            );
        }
    }
}

/// Answers to somebody else must not pass for ours.
#[tokio::test]
async fn answers_that_were_stored_or_not_asked_for_are_not_used() {
    let broker = open_broker().await;
    let board = tasmota(&broker, "pompa", TasmotaState::relay_box()).await;
    board.set(|s| s.trouble = TasmotaTrouble::Mute);
    let old = br#"{"GPIORead":{"GPIO12":0}}"#;
    let functions = br#"{"GPIO0":{"None":0},"GPIO12":{"Relay1":224}}"#;
    broker.publish("stat/pompa/GPIO", functions, true);
    broker.publish("stat/pompa/GPIOREAD", old, true);
    let ep = endpoint(&broker, "pompa");
    let answer = TasmotaDriver.read_io(&ep, &[]).await;
    assert!(matches!(answer, Err(DriverError::Precondition(_))));
}
