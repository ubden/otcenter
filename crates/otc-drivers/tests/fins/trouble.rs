//! Refusals, silence and answers that do not belong here.

use super::*;

#[tokio::test]
async fn end_codes_become_the_right_errors() {
    use ErrorKind::*;
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    for (code, kind) in [
        (vec![0x04, 0x01], Unsupported),
        (vec![0x04, 0x42], Unsupported),
        (vec![0x22, 0x01], Precondition),
        (vec![0x30, 0x01], Precondition),
        (vec![0x10, 0x02], Io),
        (vec![0x21, 0x02], Io),
        (vec![0x82, 0x05, 0, 7], Io),
        (vec![0x82, 0x05], Protocol),
    ] {
        let refusal = ([6, 1], code.clone());
        sim.device.state.lock().unwrap().refusals.push(refusal);
        let e = FinsDriver.health(&ep).await.unwrap_err();
        assert_eq!(e.kind(), kind, "{code:02X?} {e:?}");
    }
    // A busy CPU is asked again, but not for ever.
    for (busy, works) in [(2, true), (3, false)] {
        sim.device.state.lock().unwrap().refusals = vec![([6, 1], vec![0x26, 0x05]); busy];
        assert_eq!(FinsDriver.health(&ep).await.is_ok(), works);
    }
}

#[tokio::test]
async fn bad_connections_fail_cleanly() {
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    sim.set_behavior(Behavior::Silent);
    assert_eq!(FinsDriver.identify(&ep).await, Err(DriverError::Timeout));
    sim.set_behavior(Behavior::Truncated);
    let e = FinsDriver.identify(&ep).await.unwrap_err();
    assert!(matches!(e, DriverError::Protocol(_)), "{e:?}");

    let (sim, ep) = over_tcp(FinsPlc::cp1l()).await;
    sim.set_behavior(Behavior::Silent);
    assert_eq!(FinsDriver.identify(&ep).await, Err(DriverError::Timeout));
    for behavior in [Behavior::Truncated, Behavior::Refusing] {
        sim.set_behavior(behavior);
        let e = FinsDriver.identify(&ep).await.unwrap_err();
        assert!(
            matches!(e, DriverError::Protocol(_) | DriverError::Unreachable(_)),
            "{e:?}"
        );
    }
    drop(sim);
    let e = FinsDriver.identify(&ep).await.unwrap_err();
    assert!(
        matches!(e, DriverError::Unreachable(_) | DriverError::Timeout),
        "{e:?}"
    );
}

#[tokio::test]
async fn answers_of_other_requests_and_stations_are_not_taken() {
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    sim.device.state.lock().unwrap().late_reply = true;
    // On UDP the late datagram is skipped, on a TCP stream it is an error.
    assert!(FinsDriver.identify(&ep).await.is_ok());
    let (sim, ep_tcp) = over_tcp(FinsPlc::cp1l()).await;
    sim.device.state.lock().unwrap().late_reply = true;
    let e = FinsDriver.identify(&ep_tcp).await.unwrap_err();
    assert!(matches!(e, DriverError::Protocol(_)), "{e:?}");

    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    let addressed = ep.clone().with_option("node", "200");
    assert!(FinsDriver.identify(&addressed).await.is_ok());
    let elsewhere = ep.clone().with_option("node", "5");
    let e = FinsDriver.identify(&elsewhere).await.unwrap_err();
    assert!(matches!(e, DriverError::Io(_)), "{e:?}");
    sim.device.state.lock().unwrap().answers_as = Some(9);
    let e = FinsDriver.identify(&addressed).await.unwrap_err();
    assert!(matches!(e, DriverError::Protocol(_)), "{e:?}");

    let before = sim.requests();
    for (key, value) in [("node", "255"), ("node", "x"), ("transport", "serial")] {
        let e = FinsDriver
            .identify(&ep.clone().with_option(key, value))
            .await;
        assert!(matches!(e, Err(DriverError::Precondition(_))), "{value}");
    }
    assert_eq!(sim.requests(), before);
}

#[tokio::test]
async fn the_tcp_stream_may_come_in_any_pieces() {
    let (sim, ep) = over_tcp(FinsPlc::cj2m()).await;
    sim.device.state.lock().unwrap().probes = true;
    assert!(FinsDriver.identify(&ep).await.is_ok());
    sim.device.state.lock().unwrap().piece = Some(7);
    let id = FinsDriver.identify(&ep).await.unwrap();
    assert_eq!(id.extra["unit_10"], "CJ2M-EIP21");
}

#[tokio::test]
async fn a_full_or_closed_tcp_server_is_named() {
    for (code, kind) in [
        (0x20, ErrorKind::Unreachable),
        (0x22, ErrorKind::Precondition),
        (0x03, ErrorKind::Protocol),
    ] {
        let (sim, ep) = over_tcp(FinsPlc::cp1l()).await;
        sim.device.state.lock().unwrap().tcp_error = Some(code);
        let e = FinsDriver.identify(&ep).await.unwrap_err();
        assert_eq!(e.kind(), kind, "{e:?}");
        assert_eq!(sim.requests(), 1);
    }
}
