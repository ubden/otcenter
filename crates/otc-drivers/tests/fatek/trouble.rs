use std::time::Duration;

use otc_drivers::fatek::{FatekClient, Framing};
use otc_sim::Behavior;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use super::*;
use crate::common::endpoint;
use frames::{bytes, scripted};

const STATUS: &str = "0140C7";
const M_STATUS: &str = "51 10 00 02 01 40 A1 84 55 AA";

#[tokio::test]
async fn error_codes_become_the_right_errors() {
    use ErrorKind::*;
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    for (sim, ep) in [fbs, m_series().await] {
        for (code, kind) in [
            (0x2, Io),
            (0x4, Unsupported),
            (0x5, Protocol),
            (0x7, Protocol),
            (0x9, Unsupported),
            (0xA, Unsupported),
        ] {
            let before = sim.requests();
            sim.device.state.lock().unwrap().refusals = vec![(0x40, code)];
            let e = FatekDriver.health(&ep).await.unwrap_err();
            assert_eq!(e.kind(), kind, "{code:X} {e:?}");
            assert_eq!(sim.requests(), before + 1, "asked again after a refusal");
        }
    }
}

#[tokio::test]
async fn bad_connections_fail_cleanly() {
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    for (sim, ep) in [fbs, m_series().await] {
        sim.set_behavior(Behavior::Silent);
        assert_eq!(FatekDriver.identify(&ep).await, Err(DriverError::Timeout));
        assert_eq!(sim.requests(), 1);
        for behavior in [Behavior::Truncated, Behavior::Refusing] {
            sim.set_behavior(behavior);
            let e = FatekDriver.identify(&ep).await.unwrap_err();
            assert!(
                matches!(e, DriverError::Protocol(_) | DriverError::Unreachable(_)),
                "{e:?}"
            );
        }
        drop(sim);
        let e = FatekDriver.identify(&ep).await.unwrap_err();
        assert!(
            matches!(e, DriverError::Unreachable(_) | DriverError::Timeout),
            "{e:?}"
        );
    }
}

#[tokio::test]
async fn options_are_checked_before_anything_is_sent() {
    let (sim, ep) = tcp(FatekPlc::fbs_20mc()).await;
    for (key, value) in [
        ("station", "0"),
        ("station", "255"),
        ("station", "256"),
        ("station", "x"),
        ("series", "fx"),
    ] {
        let e = FatekDriver
            .health(&ep.clone().with_option(key, value))
            .await;
        assert!(matches!(e, Err(DriverError::Precondition(_))), "{value}");
    }
    assert_eq!(sim.requests(), 0);

    // No document names a port of the M series, and 500 is not simply tried.
    let mut without_port = ep.with_option("series", "m");
    without_port.port = None;
    let e = FatekDriver.health(&without_port).await;
    assert!(matches!(e, Err(DriverError::Precondition(_))), "{e:?}");
}

#[tokio::test]
async fn only_the_addressed_station_is_believed() {
    let mut plc = FatekPlc::fbs_20mc();
    plc.station = 200;
    let (sim, ep) = tcp(plc).await;
    let e = FatekDriver.health(&ep).await;
    assert_eq!(e, Err(DriverError::Timeout));
    let addressed = ep.with_option("station", "200");
    assert!(FatekDriver.health(&addressed).await.is_ok());

    let m = m_series().await;
    for (sim, ep) in [(sim, addressed), m] {
        sim.device.state.lock().unwrap().answers_as = Some(9);
        let e = FatekDriver.health(&ep).await.unwrap_err();
        assert!(matches!(e, DriverError::Protocol(_)), "{e:?}");
    }
}

#[tokio::test]
async fn the_wrong_series_is_met_with_silence() {
    let (_sim, ep) = tcp(FatekPlc::m_series()).await;
    let e = FatekDriver.health(&ep).await;
    assert_eq!(e, Err(DriverError::Timeout));
}

#[tokio::test]
async fn foreign_answers_are_refused_and_close_the_connection() {
    for (framing, request, answer) in [
        // Station 02, command 41, wrong checksum, no error code, not hexadecimal.
        (Framing::Ascii, STATUS, "0240001000019"),
        (Framing::Ascii, STATUS, "0141001000019"),
        (Framing::Ascii, STATUS, "0140001000019"),
        (Framing::Ascii, STATUS, "0140C7"),
        (Framing::Ascii, STATUS, "01400G100002F"),
        // Too short, too long, data behind an error code, two answers at once.
        (Framing::Ascii, STATUS, "0140001000E8"),
        (Framing::Ascii, STATUS, "014000100000078"),
        (Framing::Ascii, STATUS, "014040100001C"),
        (Framing::Ascii, STATUS, "0140001000018\x03\x020140001000018"),
        // Binary: station 02, the request coming back, the CRC as misprinted in the
        // manual, a length that is too large.
        (
            Framing::Binary,
            M_STATUS,
            "52 10 00 06 02 40 00 01 00 00 77 E6 55 AA",
        ),
        (Framing::Binary, M_STATUS, M_STATUS),
        (
            Framing::Binary,
            M_STATUS,
            "52 10 00 06 01 40 00 01 00 00 D5 55 55 AA",
        ),
        (Framing::Binary, M_STATUS, "52 10 FF FF 01 40"),
        // The other protocol.
        (Framing::Binary, M_STATUS, "0140001000018"),
    ] {
        let (peer, ep) = scripted(&[(request, answer)], 4096).await;
        let mut c = FatekClient::connect(&ep, framing).await.unwrap();
        let e = c.status().await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Protocol, "{answer} {e:?}");
        // The client is still alive here, yet the peer sees the connection end.
        peer.await.unwrap();
        assert_eq!(c.status().await.unwrap_err().kind(), ErrorKind::Protocol);
    }
}

#[tokio::test]
async fn an_impossible_state_of_an_input_is_not_a_value() {
    let (peer, ep) = scripted(&[("014401X000044", "0144022D")], 64).await;
    let mut c = FatekClient::connect(&ep, Framing::Ascii).await.unwrap();
    let r = c.points(b'X', 0, 1).await;
    assert!(matches!(r, Err(DriverError::Protocol(_))), "{r:?}");
    peer.await.unwrap();
}

/// Two requests for as many points differ only in the address, which no answer repeats.
#[tokio::test]
async fn an_answer_that_comes_twice_is_not_taken_for_the_next_one() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        stream.set_nodelay(true).unwrap();
        stream.read_exact(&mut [0; 15]).await.unwrap();
        for _ in 0..2 {
            let answer = bytes("0144012C");
            stream.write_all(&answer).await.unwrap();
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        // Nothing may follow: the second question would get the inputs as outputs.
        assert_eq!(stream.read(&mut [0; 64]).await.unwrap_or(0), 0);
    });
    let mut c = FatekClient::connect(&ep, Framing::Ascii).await.unwrap();
    assert_eq!(c.points(b'X', 0, 1).await, Ok(vec![true]));
    tokio::time::sleep(Duration::from_millis(100)).await;
    let r = c.points(b'Y', 0, 1).await;
    assert!(matches!(r, Err(DriverError::Protocol(_))), "{r:?}");
    peer.await.unwrap();
}

#[tokio::test]
async fn a_late_answer_is_never_taken_for_the_next_one() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut ep = endpoint(listener.local_addr().unwrap().port());
    ep.timeout = Duration::from_millis(100);
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        stream.read_exact(&mut [0; 8]).await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        let _ = stream.write_all(&bytes("0140001000018")).await;
    });
    let mut c = FatekClient::connect(&ep, Framing::Ascii).await.unwrap();
    assert_eq!(c.status().await, Err(DriverError::Timeout));
    peer.await.unwrap();
    assert!(c.status().await.is_err());
}
