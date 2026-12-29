use std::time::Instant;

use super::*;

/// The CIP messages that arrived since the last call.
fn asked(sim: &Sim<EnipDevice>) -> Vec<Vec<u8>> {
    std::mem::take(&mut *sim.device.seen.lock().unwrap())
}

#[tokio::test]
async fn a_locked_controller_is_reported_and_asked_once() {
    let (sim, ep) = tcp(audited()).await;
    sim.device.state.lock().unwrap().locked = true;
    // The tag would still be readable, but the lock is respected.
    let ep = ep.with_option("change_value", "OTC_Audit");
    let e = EnipDriver.fingerprint(&ep).await;
    assert!(matches!(e, Err(DriverError::Protected(_))), "{e:?}");
    let services: Vec<u8> = asked(&sim).iter().map(|m| m[0]).collect();
    assert_eq!(services, [0x01, 0x03]);
    assert_eq!(released(&sim).await, 1);
    assert!(EnipDriver.identify(&ep).await.is_ok());
    assert!(EnipDriver.health(&ep).await.is_ok());
}

#[tokio::test]
async fn refused_reads_of_old_processors_are_not_repeated() {
    for ((status, extended), kind) in [
        ((0x60, 0), ErrorKind::Protected),
        ((0xF0, 0x0B), ErrorKind::Protected),
        ((0xF0, 0x10), ErrorKind::Protected),
        ((0xF0, 0x1E), ErrorKind::Protected),
        ((0xF0, 0x1A), ErrorKind::Precondition),
        ((0xF0, 0x1B), ErrorKind::Precondition),
        ((0x70, 0), ErrorKind::Precondition),
        ((0x10, 0), ErrorKind::Unsupported),
        ((0xF0, 0x06), ErrorKind::Unsupported),
        ((0x30, 0), ErrorKind::Unreachable),
        ((0xF0, 0x1F), ErrorKind::Io),
        ((0x40, 0), ErrorKind::Io),
    ] {
        for device in [
            EnipDevice::slc(),
            EnipDevice::micrologix(),
            EnipDevice::plc5(),
        ] {
            device.legacy(|p| p.refusal = Some((status, extended)));
            let (sim, ep) = tcp(device).await;
            let e = EnipDriver.health(&ep).await.unwrap_err();
            assert_eq!(e.kind(), kind, "{status:02X} {extended:02X}: {e:?}");
            assert_eq!(asked(&sim).len(), 2, "the diagnosis and one refused read");
            assert_eq!(released(&sim).await, 1);
        }
    }
}

#[tokio::test]
async fn cip_errors_keep_their_meaning() {
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    for (answer, kind) in [
        ("81000100", ErrorKind::Unreachable),
        ("81000200", ErrorKind::Io),
        ("81000400", ErrorKind::Unsupported),
        ("81000500", ErrorKind::Unsupported),
        ("81000800", ErrorKind::Unsupported),
        ("81000f00", ErrorKind::Protected),
        ("81001000", ErrorKind::Precondition),
        ("8100ff010021", ErrorKind::Protected),
        ("8100ff010221", ErrorKind::Protected),
        ("8100ff010321", ErrorKind::Protected),
        ("8100ff010121", ErrorKind::Precondition),
        ("8100ff019999", ErrorKind::Protocol),
        ("81007700", ErrorKind::Protocol),
    ] {
        sim.device.state.lock().unwrap().refusals = vec![(0x01, bytes(answer))];
        let e = EnipDriver.health(&ep).await.unwrap_err();
        assert_eq!(e.kind(), kind, "{answer}: {e:?}");
    }
}

#[tokio::test]
async fn the_change_values_must_be_complete() {
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    sim.device.state.lock().unwrap().downloading = true;
    let e = EnipDriver.fingerprint(&ep).await;
    assert!(matches!(e, Err(DriverError::Precondition(_))), "{e:?}");
    sim.device.state.lock().unwrap().downloading = false;
    // Attribute 2 is refused, the others are there.
    let partly = "83000a0005000100000005000200140003000000 03b280c5";
    let short = "830000000500010000000500";
    for (answer, kind) in [
        (partly, ErrorKind::Unsupported),
        (short, ErrorKind::Unsupported),
        ("83000800", ErrorKind::Unsupported),
        ("83000f00", ErrorKind::Protected),
        ("83000000050002000000 0100", ErrorKind::Protocol),
    ] {
        sim.device.state.lock().unwrap().refusals = vec![(0x03, bytes(answer))];
        let e = EnipDriver.fingerprint(&ep).await.unwrap_err();
        assert_eq!(e.kind(), kind, "{answer}: {e:?}");
    }
    // The manual prints the count 2 in front of five records.
    let printed = "8300000002000100000005000200000001000300000003b280c50400000003b280c5
        0a000000f8de47b8";
    sim.device.state.lock().unwrap().refusals = vec![(0x03, bytes(printed))];
    assert!(EnipDriver.fingerprint(&ep).await.is_ok());
}

#[tokio::test]
async fn a_tag_that_does_not_fit_is_explained() {
    let (sim, ep) = tcp(audited()).await;
    let set = |kind, len| {
        let tag = (kind, vec![0; len]);
        sim.device.state.lock().unwrap().tags = [("OTC_Audit".into(), tag)].into();
    };
    let ep = ep.with_option("change_value", "OTC_Audit");
    // Missing, another type, one element only, and never filled by the program.
    sim.device.state.lock().unwrap().tags.clear();
    for next in [Some((0xC3, 8)), Some((DINT, 4)), Some((DINT, 8)), None] {
        let e = EnipDriver.fingerprint(&ep).await;
        let Err(DriverError::Precondition(text)) = e else {
            panic!("{e:?}");
        };
        assert!(!text.contains("CIP status"), "in plain words: {text}");
        if let Some((kind, len)) = next {
            set(kind, len);
        }
    }
    assert!(EnipDriver.health(&ep).await.is_ok());
}

/// An SLC 5/05 may insist on a connection, which this driver does not open, and behind a
/// 1761-NET-ENI may stand something else. Who answers is known all the same.
#[tokio::test]
async fn a_device_without_pccc_is_still_identified() {
    for answer in ["cb000800", "cb000500"] {
        let (sim, ep) = tcp(EnipDevice::slc()).await;
        let refuse = || {
            sim.device.state.lock().unwrap().refusals = vec![(0x4B, bytes(answer))];
        };
        refuse();
        let id = EnipDriver.identify(&ep).await.unwrap();
        assert_eq!(id.order_code.as_deref(), Some("1747-L551"));
        assert!(!id.extra.contains_key("processor"));
        refuse();
        let e = EnipDriver.health(&ep).await;
        assert!(matches!(e, Err(DriverError::Unsupported(_))), "{e:?}");
        assert_eq!(asked(&sim).len(), 2, "each function asks once");
        assert_eq!(released(&sim).await, 2);
    }
}

#[tokio::test]
async fn a_wrong_slot_is_named() {
    let (sim, ep) = tcp(EnipDevice::controllogix()).await;
    let input = ep.clone().with_option("slot", "1");
    for result in [
        EnipDriver.health(&input).await.map(|_| ()),
        EnipDriver.fingerprint(&input).await.map(|_| ()),
    ] {
        let Err(DriverError::Precondition(text)) = result else {
            panic!("{result:?}");
        };
        assert!(
            text.contains("slot 1") && text.contains("1756-IB16"),
            "{text}"
        );
    }
    let only_identity = asked(&sim).iter().all(|m| m == &bytes("010220012401"));
    assert!(only_identity, "an input module gets no other question");

    let e = EnipDriver.identify(&ep.with_option("slot", "9")).await;
    assert!(matches!(e, Err(DriverError::Unreachable(_))), "{e:?}");
    assert_eq!(released(&sim).await, 3);
}

#[tokio::test]
async fn every_way_of_relaying_an_answer_is_understood() {
    let (sim, ep) = tcp(audited()).await;
    let ep = ep.with_option("change_value", "OTC_Audit");
    let plain = EnipDriver.fingerprint(&ep).await.unwrap();
    for relay in [Relay::Renamed, Relay::Wrapped] {
        sim.device.state.lock().unwrap().relay = relay;
        assert_eq!(EnipDriver.fingerprint(&ep).await.unwrap(), plain);
        let h = EnipDriver.health(&ep).await.unwrap();
        assert_eq!(h.mode, RunMode::Monitor);
        sim.device.state.lock().unwrap().locked = true;
        let e = EnipDriver.fingerprint(&ep).await;
        assert!(matches!(e, Err(DriverError::Protected(_))), "{e:?}");
        sim.device.state.lock().unwrap().locked = false;
    }
}

#[tokio::test]
async fn wrong_options_are_refused_before_anything_is_sent() {
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    for (key, value) in [
        ("slot", "17"),
        ("slot", "-1"),
        ("slot", "x"),
        ("change_value", "N8:0"),
        ("change_value", "O:0"),
        ("change_value", "Program:Main.Audit"),
    ] {
        let ep = ep.clone().with_option(key, value);
        let e = EnipDriver.identify(&ep).await;
        assert!(
            matches!(e, Err(DriverError::Precondition(_))),
            "{value}: {e:?}"
        );
    }
    assert_eq!(sim.requests(), 0);
    // Right by itself, but for another family.
    for (device, value) in [
        (EnipDevice::compactlogix(), "N7:0"),
        (EnipDevice::slc(), "OTC_Audit"),
        (EnipDevice::plc5(), "N7:0"),
    ] {
        let (sim, ep) = tcp(device).await;
        let e = EnipDriver
            .fingerprint(&ep.with_option("change_value", value))
            .await;
        assert!(matches!(e, Err(DriverError::Precondition(_))), "{e:?}");
        assert_eq!(sim.requests(), 1);
    }
}

#[tokio::test]
async fn silent_cut_and_refused_connections_end_in_time() {
    for (device, slot, change) in every_device() {
        let (sim, ep) = tcp(device).await;
        let ep = ep
            .with_option("slot", slot)
            .with_option("change_value", change);
        sim.set_behavior(Behavior::Silent);
        let start = Instant::now();
        assert_eq!(EnipDriver.identify(&ep).await, Err(DriverError::Timeout));
        assert!(start.elapsed() < ep.timeout * 2);
        assert_eq!(sim.requests(), 1, "no second try");
        sim.set_behavior(Behavior::Truncated);
        let e = EnipDriver.health(&ep).await;
        assert!(matches!(e, Err(DriverError::Protocol(_))), "{e:?}");
        sim.set_behavior(Behavior::Refusing);
        let e = EnipDriver.health(&ep).await.unwrap_err();
        assert!(e.is_transient(), "{e:?}");
        sim.set_behavior(Behavior::Normal);
        assert!(
            EnipDriver.identify(&ep).await.is_ok(),
            "nothing is left behind"
        );
    }
}

#[tokio::test]
async fn a_processor_that_stops_answering_is_not_asked_again() {
    let (sim, ep) = tcp(EnipDevice::micrologix()).await;
    sim.device.legacy(|p| p.dead = true);
    assert_eq!(EnipDriver.health(&ep).await, Err(DriverError::Timeout));
    assert_eq!(asked(&sim).len(), 1);
}

#[tokio::test]
async fn the_session_is_released_by_every_function() {
    for (device, slot, change) in every_device() {
        let (sim, ep) = tcp(device).await;
        let ep = ep
            .with_option("slot", slot)
            .with_option("change_value", change);
        EnipDriver.identify(&ep).await.unwrap();
        EnipDriver.health(&ep).await.unwrap();
        let _ = EnipDriver.fingerprint(&ep).await;
        released(&sim).await;
    }
}
