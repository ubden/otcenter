//! Refusals, silence and answers that do not belong here.

use super::*;

/// A refusal is reported with its bytes. It is never called a password: nobody knows
/// what a protected PLC answers, and nothing else is tried.
#[tokio::test]
async fn a_refusal_is_reported_and_not_worked_around() {
    for (answer, kind, text) in [
        ("5A 00 FD A1 A1", ErrorKind::Protocol, "FD A1 A1"),
        ("5A 00 FD", ErrorKind::Protocol, "not documented"),
        (&frames::NO_UMAS[21..], ErrorKind::Unsupported, "UMAS"),
        ("DA 04", ErrorKind::Protocol, "exception 04"),
        ("DA 0B", ErrorKind::Protocol, "exception 0B"),
        (
            &frames::RESERVED[21..],
            ErrorKind::Precondition,
            "another computer has reserved the PLC",
        ),
    ] {
        let (sim, ep) = plc(ModiconCpu::m340()).await;
        for function in [0x02, 0x04, 0x02] {
            sim.device.answer_once(function, &hex(answer));
        }
        for e in [
            UmasDriver.identify(&ep).await.unwrap_err(),
            UmasDriver.health(&ep).await.unwrap_err(),
            UmasDriver.fingerprint(&ep).await.unwrap_err(),
        ] {
            assert_eq!(e.kind(), kind, "{e}");
            assert!(e.to_string().contains(text), "{e}");
        }
        assert_eq!(sim.seen(), [IDENT, STATUS, IDENT], "one try each");
    }
}

#[tokio::test]
async fn a_known_cpu_stays_known_when_it_refuses_the_rest() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    for function in [0x03, 0x04, 0x06] {
        sim.device.answer_once(function, &hex("5A 00 FD A1 A1"));
    }
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("BMX P34 20302"));
    assert_eq!(id.name, None);
    let keys: Vec<_> = id.extra.keys().collect();
    assert_eq!(keys, ["umas_02_bytes_12_19", "umas_03", "umas_04"]);
    assert!(id.extra["umas_04"].contains("FD A1 A1"));
    assert_eq!(sim.seen(), [IDENT, PROJECT, STATUS, CARD], "one try each");
    // A fingerprint without one of its halves would look like a change.
    for function in [0x03, 0x04] {
        sim.device.answer_once(function, &hex("5A 00 FD A1 A1"));
        assert!(UmasDriver.fingerprint(&ep).await.is_err());
    }
}

#[tokio::test]
async fn bad_connections_fail_cleanly() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    sim.set_behavior(Behavior::Silent);
    assert_eq!(UmasDriver.identify(&ep).await, Err(DriverError::Timeout));
    assert_eq!(sim.requests(), 1, "no second try");
    sim.set_behavior(Behavior::Truncated);
    let e = UmasDriver.health(&ep).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Protocol, "{e}");

    // An M580 in Enforced mode or a list of permitted computers: closed, or closed at once.
    sim.set_behavior(Behavior::Refusing);
    let hung_up = UmasDriver.health(&ep).await.unwrap_err();
    let port = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let closed = endpoint(port.local_addr().unwrap().port());
    drop(port);
    for e in [hung_up, UmasDriver.health(&closed).await.unwrap_err()] {
        assert_eq!(e.kind(), ErrorKind::Unreachable, "{e}");
        assert!(e.to_string().contains("Enforced"), "{e}");
    }
}

/// Whoever has answered did let us in: the hint at a lock would send the user astray.
#[tokio::test]
async fn a_later_hang_up_is_not_blamed_on_a_lock() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        stream.read_exact(&mut [0; 10]).await.unwrap();
        let answer = frames::numbered(1, frames::IDENT_ANSWER);
        stream.write_all(&answer).await.unwrap();
        stream.read_exact(&mut [0; 11]).await.unwrap();
    });
    let e = UmasDriver.identify(&ep).await.unwrap_err().to_string();
    assert!(e.contains("closed") && !e.contains("Enforced"), "{e}");
    peer.await.unwrap();
}

/// The time applies to the whole request, not to every byte that drips in.
#[tokio::test]
async fn a_dripping_answer_ends_in_time() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let pause = ep.timeout / 8;
    tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        for byte in frames::numbered(1, frames::STATUS_ANSWER) {
            let _ = stream.write_all(&[byte]).await;
            tokio::time::sleep(pause).await;
        }
    });
    let started = std::time::Instant::now();
    assert_eq!(UmasDriver.health(&ep).await, Err(DriverError::Timeout));
    // The answer needs ten times as long.
    assert!(started.elapsed() < ep.timeout * 3);
}

#[tokio::test]
async fn answers_that_do_not_fit_are_not_taken() {
    let request = frames::numbered(1, "00 00 00 00 00 04 00 5A 00 04");
    let good = frames::numbered(1, frames::STATUS_ANSWER);
    let changed = |at: usize, value: u8| {
        let mut f = good.clone();
        f[at] = value;
        f
    };
    for (what, answer) in [
        // An answer names no function, so a late one shows only by its number.
        ("late", changed(1, 0)),
        ("another protocol", changed(3, 1)),
        ("another unit", changed(6, 1)),
        ("another session", changed(8, 0x50)),
        ("another Modbus function", changed(7, 0x03)),
        ("neither success nor failure", changed(9, 0x00)),
        ("shorter than announced", changed(5, 0x45)),
        ("too short", vec![0, 1, 0, 0, 0, 2, 0, 0x5A]),
        ("too long", changed(4, 0x04)),
        ("two answers", good.repeat(2)),
        ("text", b"HTTP/1.1 400 Bad Request\r\n\r\n".to_vec()),
    ] {
        let (peer, ep) = scripted(&[(request.clone(), answer)]).await;
        let mut c = UmasClient::connect(&ep).await.unwrap();
        let e = c.request(STATUS).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Protocol, "{what}: {e}");
        // The connection is gone; what still arrives on it can deceive nobody.
        peer.await.unwrap();
        let e = c.request(STATUS).await.unwrap_err();
        assert!(
            e.to_string().contains("closed after a failure"),
            "{what}: {e}"
        );
    }
    // Longer than announced: the driver waits for the rest until its time is up.
    let (_peer, ep) = scripted(&[(request.clone(), changed(5, 0x47))]).await;
    assert_eq!(UmasDriver.health(&ep).await, Err(DriverError::Timeout));
    let (peer, ep) = scripted(&[(request, good)]).await;
    assert!(UmasDriver.health(&ep).await.is_ok());
    peer.await.unwrap();
}

/// Bytes that keep coming must neither hold the driver nor pass for an answer.
#[tokio::test]
async fn a_flooding_peer_does_not_hold_the_driver() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        let flood = frames::numbered(1, frames::STATUS_ANSWER).repeat(50);
        while stream.write_all(&flood).await.is_ok() {}
    });
    let e = UmasDriver.health(&ep).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Protocol, "{e}");
    // It ends only because the driver hung up.
    peer.await.unwrap();
}
