//! Devices that are silent, busy, cut short or somebody else, and peers that are none.

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinSet,
};

use otc_drivers::modbus_maps::MapClient;

use super::*;

/// Uses every function until one fails.
async fn everything(id: &str, ep: &Endpoint) -> DriverResult<()> {
    let d = driver(id);
    d.identify(ep).await?;
    d.health(ep).await?;
    if id != "fatek-fbs" {
        d.fingerprint(ep).await?;
    }
    if !d.0.terminals.is_empty() {
        d.read_io(ep, &[IoRange::new("Y0", 9)]).await?;
    }
    Ok(())
}

/// Runs cases side by side, because many of them wait for a timeout.
async fn together<F>(cases: impl IntoIterator<Item = F>)
where
    F: Future<Output = ()> + Send + 'static,
{
    let mut running: JoinSet<()> = cases.into_iter().collect();
    while let Some(result) = running.join_next().await {
        result.unwrap();
    }
}

#[tokio::test]
async fn a_misbehaving_device_is_an_error_of_the_right_kind() {
    together(PLANT.map(async |(device, id)| {
        let (sim, ep) = tcp(device()).await;
        let d = driver(id);
        for (behavior, kind) in [
            (Behavior::Silent, ErrorKind::Timeout),
            (Behavior::Truncated, ErrorKind::Protocol),
            (Behavior::Refusing, ErrorKind::Unreachable),
        ] {
            sim.set_behavior(behavior);
            let e = d.health(&ep).await.unwrap_err();
            assert_eq!(e.kind(), kind, "{id} {behavior:?}: {e:?}");
            let e = d.identify(&ep).await.unwrap_err();
            assert_eq!(e.kind(), kind, "{id} {behavior:?}: {e:?}");
        }
        sim.set_behavior(Behavior::Normal);
        everything(id, &ep).await.unwrap();
    }))
    .await;
}

#[tokio::test]
async fn a_refused_connection_names_the_two_usual_reasons() {
    let (sim, ep) = tcp(MapDevice::m221()).await;
    sim.set_behavior(Behavior::Refusing);
    let e = driver("schneider-m221").health(&ep).await;
    let Err(DriverError::Unreachable(why)) = e else {
        panic!("{e:?}");
    };
    assert!(why.contains("switched off") && why.contains("permitted addresses"));
}

#[tokio::test]
async fn a_device_that_ignores_function_43_is_asked_on_a_new_connection() {
    let (sim, ep) = tcp(MapDevice::m262()).await;
    sim.device.memory().naming = Naming::Ignored;
    let h = driver("schneider-m2x1").health(&ep).await.unwrap();
    assert_eq!((h.mode, h.condition), (RunMode::Run, Condition::Ok));
    assert_eq!(sim.requests(), 4, "one without an answer and three blocks");
}

#[tokio::test]
async fn another_unit_stays_silent_and_a_foreign_answer_is_refused() {
    let (sim, ep) = tcp(MapDevice::m241()).await;
    let m2x1 = driver("schneider-m2x1");
    let wrong = ep.clone().with_option("unit", "1");
    assert_eq!(m2x1.health(&wrong).await, Err(DriverError::Timeout));
    for unit in ["256", "x"] {
        let bad = ep.clone().with_option("unit", unit);
        let e = m2x1.health(&bad).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Precondition);
    }
    for (device, id) in PLANT {
        let (sim, ep) = tcp(device()).await;
        sim.device.memory().answers_as = Some(9);
        let e = driver(id).health(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Protocol, "{id}");
        assert_eq!(sim.requests(), 1, "{id}");
    }
    drop(sim);
}

#[tokio::test]
async fn late_and_short_answers_are_refused_and_pieces_are_joined() {
    for (device, id) in PLANT {
        let (sim, ep) = tcp(device()).await;
        sim.device.memory().late_reply = true;
        let e = driver(id).health(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Protocol, "{id}");
        assert_eq!(sim.requests(), 1, "{id}: nothing more on that connection");
        sim.device.memory().late_reply = false;

        sim.device.memory().too_short = true;
        let e = driver(id).health(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Protocol, "{id}");
        sim.device.memory().too_short = false;

        sim.device.memory().piece = Some(3);
        everything(id, &ep).await.unwrap();
    }
    // Eight coils too few.
    let (sim, ep) = tcp(MapDevice::dvp()).await;
    let mut c = MapClient::connect(&ep, driver("delta-dvp").0)
        .await
        .unwrap();
    sim.device.memory().too_short = true;
    let e = c.request(&bytes("010be8000a")).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Protocol);
    // The connection is gone, and nothing is sent any more.
    sim.device.memory().too_short = false;
    let e = c.request(&bytes("010be8000a")).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Protocol);
    assert_eq!(sim.requests(), 1);
}

#[tokio::test]
async fn exceptions_keep_their_meaning() {
    let dvp = driver("delta-dvp");
    let health = async |refusals: &[u8]| {
        let (sim, ep) = tcp(MapDevice::dvp()).await;
        sim.device.memory().refusals = refusals.to_vec();
        (dvp.health(&ep).await, sim.requests())
    };
    // Busy: once more, and not a third time.
    let (normal, requests) = health(&[]).await;
    assert_eq!(health(&[6]).await, (normal, requests + 1));
    let (e, requests) = health(&[6, 5, 6]).await;
    assert_eq!(e.unwrap_err().kind(), ErrorKind::Protocol);
    assert_eq!(requests, 2);
    for code in [3, 4, 8, 0x7F] {
        let (e, requests) = health(&[code]).await;
        assert_eq!(e.unwrap_err().kind(), ErrorKind::Protocol, "{code}");
        assert_eq!(requests, 1);
    }
    // A gateway has no device behind it; that is not the server being switched off.
    for code in [0x0A, 0x0B] {
        let (e, _) = health(&[code]).await;
        let Err(DriverError::Unreachable(why)) = e else {
            panic!("{e:?}");
        };
        assert!(why.starts_with("Modbus gateway") && !why.contains("switched off"));
    }
    // A missing area leaves the others readable.
    let (sim, ep) = tcp(MapDevice::dvp()).await;
    (sim.device.memory().registers).retain(|a, _| *a < 0x13F0);
    let h = dvp.health(&ep).await.unwrap();
    assert_eq!((h.mode, h.metrics.len()), (RunMode::Run, 0));
}

/// Answers each request with the next of these frames.
async fn scripted(replies: Vec<Vec<u8>>) -> Endpoint {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buf = [0; 256];
        for reply in replies {
            let _ = stream.read(&mut buf).await;
            let _ = stream.write_all(&reply).await;
        }
        // Stays open: the driver has to give up by itself.
        while stream.read(&mut buf).await.is_ok_and(|n| n > 0) {}
    });
    endpoint(port)
}

/// Asks a DVP for D1001 to D1003 and gets this frame.
async fn ask(reply: Vec<u8>) -> DriverResult<()> {
    let ep = scripted(vec![reply]).await;
    let mut c = MapClient::connect(&ep, driver("delta-dvp").0).await?;
    c.request(&bytes("0313e90003")).await.map(|_| ())
}

#[tokio::test]
async fn answers_that_do_not_keep_to_the_protocol_are_refused() {
    let good = bytes("00000000000901030688401ef0e110");
    let changed = |at: usize, value: u8| {
        let mut frame = good.clone();
        frame[at] = value;
        frame
    };
    assert_eq!(ask(good.clone()).await, Ok(()));
    let mut wrong = vec![
        ("another protocol", b"HTTP/1.1 400 Bad Request\r\n".to_vec()),
        ("another transaction", changed(1, 1)),
        ("another unit", changed(6, 2)),
        ("another function", changed(7, 4)),
        ("a writing function", changed(7, 6)),
        ("protocol number", changed(3, 1)),
        ("fewer bytes than counted", changed(8, 8)),
        ("more bytes than counted", changed(8, 4)),
        ("an odd number of bytes", changed(8, 5)),
        ("exception of another function", bytes("000000000003018102")),
        (
            "one register too many",
            bytes("00000000000b01030888401ef0e1100000"),
        ),
        ("no register", bytes("000000000003010300")),
    ];
    // Every way to cut it ends in an error, never in a value.
    wrong.extend((0..good.len()).map(|n| ("cut", good[..n].to_vec())));
    together(wrong.into_iter().map(async |(what, reply)| {
        let e = ask(reply.clone()).await.unwrap_err();
        let refused = [ErrorKind::Protocol, ErrorKind::Timeout].contains(&e.kind());
        assert!(refused, "{what} {reply:02X?}: {e:?}");
    }))
    .await;
}

#[tokio::test]
async fn a_list_of_names_without_an_end_is_left() {
    let page = |transaction: u8, object: u8, next: u8| {
        let body = [0xFF, 0x2B, 0x0E, 1, 1, 0xFF, next, 1, object, 1, b'x'];
        [&[0, transaction, 0, 0, 0, body.len() as u8][..], &body].concat()
    };
    // Points back to the beginning, or beyond the three basic objects.
    for replies in [
        vec![page(0, 0, 0)],
        vec![page(0, 0, 1), page(1, 1, 1)],
        vec![page(0, 0, 200)],
    ] {
        let ep = scripted(replies).await;
        let id = driver("schneider-m221").identify(&ep).await;
        // "x" is not the name of the vendor.
        assert_eq!(id.unwrap_err().kind(), ErrorKind::Unsupported);
    }
}

#[tokio::test]
async fn values_that_change_while_they_are_read_are_not_used() {
    // The two readings of the signature, from a server that answers by a script.
    let frame = |transaction: u8, body: &str| {
        let body = bytes(body);
        [
            &[0, transaction, 0, 0, 0, body.len() as u8 + 1, 0xFF][..],
            &body,
        ]
        .concat()
    };
    let name = "2b0e01010000 01010a544d32323143453136 52".replace(' ', "");
    let first = "030e91f3000000000000000000000000";
    let second = "030e91f4000000000000000000000000";
    for (last, kind) in [(second, Some(ErrorKind::Protocol)), (first, None)] {
        let ep = scripted(vec![
            frame(0, &name),
            frame(1, "03020003"),
            frame(2, first),
            frame(3, last),
        ])
        .await;
        let r = driver("schneider-m221").fingerprint(&ep).await;
        assert_eq!(r.err().map(|e| e.kind()), kind);
    }

    // The serial number, next to a mode that may well change.
    let name = "2b0e0101000002010a544d3234314345323454020b30352e30312e31322e3036";
    let plc = |serial: &str, mode: &str| {
        let version = "0105060c0105060c";
        format!("0320101a0701{serial}0000{version}0000000000000000{mode}ffff00000000")
    };
    for (again, serial) in [("303a", None), ("3039", Some("12345"))] {
        let ep = scripted(vec![
            frame(0, name),
            frame(1, &plc("3039", "0002")),
            frame(2, &plc(again, "0001")),
            frame(3, "8302"),
        ])
        .await;
        let id = driver("schneider-m2x1").identify(&ep).await.unwrap();
        assert_eq!(id.serial.as_deref(), serial);
    }
}
