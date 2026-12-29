//! Answers that are cut, changed, foreign or late, and peers that speak something else.

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use super::*;

/// Whole answer to ListIdentity.
fn listed(plc: &EnipDevice) -> Vec<u8> {
    let list = [&[0x63][..], &[0; 23]].concat();
    plc.reply(&mut EnipSession::default(), &list).remove(0)
}

/// The CIP answers that a function has got from this device, in order.
async fn answers(device: EnipDevice, change: &str) -> Vec<(u8, Vec<u8>)> {
    let (sim, ep) = tcp(device).await;
    let ep = ep.with_option("change_value", change);
    EnipDriver.fingerprint(&ep).await.unwrap();
    let mut session = EnipSession::default();
    let frames = sim.device.frames.lock().unwrap().clone();
    let register = sim.device.reply(&mut session, &frames[1]).remove(0);
    let messages = frames.into_iter().filter(|f| f[0] == 0x6F);
    messages
        .map(|mut frame| {
            frame[4..8].copy_from_slice(&register[4..8]);
            let cip = sim.device.reply(&mut session, &frame).remove(0)[40..].to_vec();
            (cip[0] & 0x7F, cip)
        })
        .collect()
}

#[tokio::test]
async fn no_answer_is_taken_when_bytes_are_missing() {
    for (device, spare, change) in [
        (audited as fn() -> EnipDevice, audited(), "OTC_Audit"),
        (EnipDevice::plc5, EnipDevice::plc5(), ""),
    ] {
        let good = answers(spare, change).await;
        assert_eq!(good.len(), 3);
        let (sim, ep) = tcp(device()).await;
        let ep = ep.with_option("change_value", change);
        for i in 0..good.len() {
            // The last byte of the diagnosis of a PLC-5 has no use here.
            let spare = usize::from(good[i].1.len() == 51);
            for len in 0..good[i].1.len() - spare {
                let mut script = good.clone();
                script[i].1.truncate(len);
                sim.device.state.lock().unwrap().refusals = script;
                let e = EnipDriver.fingerprint(&ep).await.unwrap_err();
                let kind = e.kind();
                // A list that ends behind a whole record, and the shorter answer of
                // older PLC-5 processors, are possible but not enough.
                let known = matches!(kind, ErrorKind::Protocol | ErrorKind::Unsupported);
                assert!(known, "answer {i}, {len} bytes: {e:?}");
                assert!(len >= 6 || kind == ErrorKind::Protocol, "{i} {len}: {e:?}");
            }
        }
        sim.device.state.lock().unwrap().refusals = good;
        assert!(EnipDriver.fingerprint(&ep).await.is_ok());
    }
}

#[tokio::test]
async fn an_answer_to_another_request_is_refused() {
    // Service, reserved byte, and in PCCC requester, command and transaction number.
    let logix = answers(audited(), "").await;
    let slc = answers(EnipDevice::slc(), "").await;
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    let (old_sim, old_ep) = tcp(EnipDevice::slc()).await;
    for bit in 0..8 {
        for at in [0, 1] {
            let mut script = logix.clone();
            script[1].1[at] ^= 1 << bit;
            sim.device.state.lock().unwrap().refusals = script;
            let e = EnipDriver.fingerprint(&ep).await;
            assert!(
                matches!(e, Err(DriverError::Protocol(_))),
                "{at} {bit}: {e:?}"
            );
        }
        for at in [0, 1].into_iter().chain(4..12).chain(13..15) {
            let mut script = slc.clone();
            script[0].1[at] ^= 1 << bit;
            old_sim.device.state.lock().unwrap().refusals = script;
            let e = EnipDriver.fingerprint(&old_ep).await;
            assert!(
                matches!(e, Err(DriverError::Protocol(_))),
                "{at} {bit}: {e:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_foreign_frame_ends_the_connection() {
    for twist in [Twist::Context, Twist::Session, Twist::Command] {
        for (device, message) in [
            (EnipDevice::compactlogix(), "010220012401"),
            (EnipDevice::micro850(), "0e03200124013008"),
        ] {
            let (sim, ep) = tcp(device).await;
            let (mut client, _) = EnipClient::connect(&ep).await.unwrap();
            client.register().await.unwrap();
            sim.device.state.lock().unwrap().twist = Some(twist);
            // Nothing leaves any more, not even to give the session back.
            for _ in 0..2 {
                let e = client.message(&bytes(message)).await.map(|r| r.data);
                assert!(
                    matches!(e, Err(DriverError::Protocol(_))),
                    "{twist:?}: {e:?}"
                );
            }
            let last = client.finish(Err::<(), _>(DriverError::Timeout)).await;
            assert_eq!(last, Err(DriverError::Timeout));
            tokio::time::sleep(Duration::from_millis(20)).await;
            assert_eq!(*sim.device.commands.lock().unwrap(), [0x63, 0x65, 0x6F]);
        }
    }
}

#[tokio::test]
async fn header_errors_keep_their_meaning() {
    let (sim, ep) = tcp(EnipDevice::compactlogix()).await;
    for (status, kind) in [
        (0x01, ErrorKind::Unsupported),
        (0x02, ErrorKind::Unreachable),
        (0x03, ErrorKind::Protocol),
        (0x64, ErrorKind::Unreachable),
        (0x69, ErrorKind::Unsupported),
        (0x6A, ErrorKind::Protected),
        (0xFFFF_FFFF, ErrorKind::Protocol),
    ] {
        sim.device.state.lock().unwrap().twist = Some(Twist::Status(status));
        let before = sim.requests();
        let e = EnipDriver.identify(&ep).await.unwrap_err();
        assert_eq!(e.kind(), kind, "{status:X}: {e:?}");
        assert!(sim.requests() - before <= 4, "asked once");
    }
}

#[test]
fn a_damaged_identity_never_panics_and_is_never_read_short() {
    let good = listed(&EnipDevice::compactlogix())[24..].to_vec();
    assert!(CipIdentity::listed(&good).is_ok());
    for len in 0..good.len() {
        assert!(CipIdentity::listed(&good[..len]).is_err(), "{len}");
    }
    assert!(CipIdentity::listed(&[&good[..], &[0]].concat()).is_err());
    for at in 0..good.len() {
        let mut data = good.clone();
        for value in 0..=u8::MAX {
            data[at] = value;
            let _ = CipIdentity::listed(&data);
        }
    }
    // No item, and an item of another type.
    for other in ["0000", "0100000100 00"] {
        let e = CipIdentity::listed(&bytes(other));
        assert!(matches!(e, Err(DriverError::Unsupported(_))), "{e:?}");
    }
}

/// A server that answers each request with the next of these packets.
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

#[tokio::test]
async fn peers_that_do_not_keep_to_the_protocol_are_left() {
    let good = listed(&EnipDevice::compactlogix());
    let changed = |at: usize, value: u8| {
        let mut packet = good.clone();
        packet[at] = value;
        packet
    };
    for (what, reply) in [
        (
            "another protocol",
            b"HTTP/1.1 400 Bad Request\r\n\r\n".to_vec(),
        ),
        ("endless length", changed(3, 0xFF)),
        ("a request nobody has sent", changed(0, 0x70)),
        ("the answer to RegisterSession", changed(0, 0x65)),
        ("a session that does not exist", changed(4, 1)),
        ("an unknown status", changed(8, 0x77)),
        ("another context", changed(12, 1)),
    ] {
        let e = EnipDriver.identify(&scripted(vec![reply]).await).await;
        assert!(matches!(e, Err(DriverError::Protocol(_))), "{what}: {e:?}");
    }

    // A second answer arrives late and must not pass for the next one.
    let twice = [&good[..], &good].concat();
    let e = EnipDriver.identify(&scripted(vec![twice]).await).await;
    assert!(matches!(e, Err(DriverError::Protocol(_))), "{e:?}");
    // Session 0, and another version of the protocol.
    let mut register = bytes("65000400000000000000000000000000010000000000000001000000");
    for (session, version) in [(0, 1), (1, 2)] {
        (register[4], register[24]) = (session, version);
        let ep = scripted(vec![good.clone(), register.clone()]).await;
        let e = EnipDriver.identify(&ep).await;
        let Err(DriverError::Protocol(text)) = e else {
            panic!("{e:?}");
        };
        assert!(text.contains("no session"), "{text}");
    }
}

/// Answers without any sense. Whatever comes back, the driver asks each question once
/// and ends with a result.
#[tokio::test]
async fn random_answers_neither_panic_nor_cause_more_questions() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 33) as usize % below
    };
    for (device, slot, change) in every_device() {
        let (sim, ep) = tcp(device).await;
        let ep = ep
            .with_option("slot", slot)
            .with_option("change_value", change);
        for round in 0..150 {
            let script = [0x01u8, 0x03, 0x0E, 0x4B, 0x4B, 0x4C].map(|service| {
                // Often with a correct beginning, so that the later checks are reached.
                let mut cip = vec![service | 0x80, 0, 0, 0];
                if service == 0x4B && random(3) > 0 {
                    cip.extend([7, 9, 0x10, 9, 0x10, 0x19, 0x71]);
                }
                let known = random(cip.len() + 1);
                cip.truncate(known.max(if round % 2 == 0 { 4 } else { 0 }));
                cip.extend((0..random(60)).map(|_| random(256) as u8));
                (service, cip)
            });
            sim.device.state.lock().unwrap().refusals = script.into();
            let before = sim.requests();
            let _ = match round % 3 {
                0 => EnipDriver.identify(&ep).await.map(|_| ()),
                1 => EnipDriver.health(&ep).await.map(|_| ()),
                _ => EnipDriver.fingerprint(&ep).await.map(|_| ()),
            };
            let asked = sim.requests() - before;
            assert!(asked <= 6, "{asked} frames in one call");
        }
    }
}

/// The answer carries its length three times, and two items in a fixed order.
#[tokio::test]
async fn the_envelope_around_a_message_must_fit() {
    let plc = EnipDevice::micro850();
    let register = bytes("65000400010000000000000000000000010000000000000001000000");
    let cip = bytes("8e00000003");
    let packet = |data: &[u8]| {
        let mut out = vec![0x6F, 0, data.len() as u8, 0, 1, 0, 0, 0];
        out.resize(24, 0);
        out[16] = 2;
        [&out[..], data].concat()
    };
    let good = [&bytes("00000000000002000000 0000b2000500")[..], &cip].concat();
    let changed = |at: usize, value: u8| {
        let mut data = good.clone();
        data[at] = value;
        data
    };
    let ask = |data: Vec<u8>| {
        let replies = vec![listed(&plc), register.clone(), packet(&data)];
        async move {
            let (mut client, _) = EnipClient::connect(&scripted(replies).await).await?;
            client.register().await?;
            client.message(&bytes("0e03200124013008")).await
        }
    };
    assert_eq!(ask(good.clone()).await.unwrap().data, [3]);
    for (what, data) in [
        ("another interface", changed(0, 1)),
        ("three items", changed(6, 3)),
        ("an address of a connection", changed(8, 0xA1)),
        ("an address that is not empty", changed(10, 4)),
        ("data of a connection", changed(12, 0xB1)),
        ("a message that ends early", changed(14, 4)),
        ("a message that is too long", changed(14, 6)),
        ("something behind the message", [&good[..], &[0]].concat()),
        ("no message", good[..16].to_vec()),
        ("nothing", vec![]),
    ] {
        let e = ask(data).await.map(|r| r.data);
        assert!(matches!(e, Err(DriverError::Protocol(_))), "{what}: {e:?}");
    }
}
