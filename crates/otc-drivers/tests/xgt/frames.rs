//! The example frames of section 8 of docs/protokol/ls-xgt.md, byte by byte.

use otc_sim::Wire;

use super::*;

const STATUS: &str =
    "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 01 00 06 00 00 35 B0 00 00 00 00 00";
const STATUS_RUN: &str = "4C 53 49 53 2D 58 47 54 00 00 01 01 A0 11 01 00 24 00 00 33 \
    B1 00 00 00 00 00 00 00 00 00 18 00 00 00 00 00 01 A0 00 00 01 00 00 00 \
    00 00 00 00 20 00 00 00 50 03 00 00";
const STATUS_FAULT: &str = "4C 53 49 53 2D 58 47 54 00 00 81 06 A0 11 01 00 24 00 00 B8 \
    B1 00 00 00 00 00 00 00 00 00 18 00 00 00 00 00 01 A0 00 00 06 00 00 00 \
    02 00 00 00 00 00 00 00 50 03 00 00";
const FLAGS: &str = "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 02 00 10 00 00 40 \
    54 00 14 00 00 00 01 00 04 00 25 46 42 30 0C 00";
const FLAGS_RUN: &str = "4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 02 00 18 00 00 37 \
    55 00 14 00 00 00 00 00 01 00 0C 00 01 00 00 00 00 00 00 00 00 00 00 00";
const F44: &str = "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 03 00 11 00 00 42 \
    54 00 14 00 00 00 01 00 05 00 25 46 42 38 38 1A 00";
const F140: &str = "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 04 00 12 00 00 44 \
    54 00 14 00 00 00 01 00 06 00 25 46 42 32 38 30 10 00";
const REFUSED_SHORT: &str =
    "4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 04 00 09 00 00 2A 55 00 14 00 00 00 FF FF 04";
const REFUSED_LONG: &str =
    "4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 04 00 0A 00 00 2B 55 00 14 00 00 00 FF FF 04 00";
/// Not in the note: the short refusal with invoke ID 3, so that F44 has an answer too.
const REFUSED_THIRD: &str =
    "4C 53 49 53 2D 58 47 54 00 00 00 01 B0 11 03 00 09 00 00 29 55 00 14 00 00 00 FF FF 04";

#[tokio::test]
async fn the_driver_sends_and_understands_the_documented_frames() {
    let run = CpuInfo {
        code: 0xA0,
        word: 0x0101,
    };
    let faulty = CpuInfo {
        code: 0xA0,
        word: 0x0681,
    };
    let status = |state, errors, warnings| Status {
        cpu_type: 0xA001,
        flags: Flags {
            state,
            errors,
            warnings,
        },
        version: 0x0350,
    };
    for last in [REFUSED_SHORT, REFUSED_LONG] {
        let (peer, ep) = scripted(&[
            (STATUS, STATUS_RUN),
            (FLAGS, FLAGS_RUN),
            (F44, REFUSED_THIRD),
            (F140, last),
        ])
        .await;
        let mut c = XgtClient::connect(&xgt(ep, "xgk")).await.unwrap();
        assert_eq!(c.status().await, Ok((run, Ok(status(1, 0, 0x20)))));
        let flags = c.read("%FB0", 12).await.unwrap();
        assert_eq!((flags.cpu.code, flags.cpu.word), (0xB0, 0x0100));
        assert_eq!(
            flags.data.unwrap(),
            hex("01 00 00 00 00 00 00 00 00 00 00 00")
        );
        for (name, bytes) in [("%FB88", 26), ("%FB280", 16)] {
            let refused = c.read(name, bytes).await.unwrap();
            assert_eq!(refused.cpu, flags.cpu, "the mode comes with a refusal too");
            let e = refused.data.unwrap_err();
            assert_eq!(e.kind(), ErrorKind::Unsupported);
            assert!(e.to_string().contains("0004"), "{e}");
        }
        drop(c);
        peer.await.unwrap();
    }

    let (peer, ep) = scripted(&[(STATUS, STATUS_FAULT)]).await;
    let mut c = XgtClient::connect(&xgt(ep, "xgk")).await.unwrap();
    assert_eq!(c.status().await, Ok((faulty, Ok(status(6, 2, 0)))));
    drop(c);
    peer.await.unwrap();
}

/// The simulator is held against the same frames, and against the two of the
/// manufacturer, which read data and are none of our business otherwise.
#[test]
fn the_simulator_answers_like_the_documents() {
    let answer = |plc: &XgtPlc, request: &str| plc.reply(&mut (), &hex(request)).concat();

    let mut plc = XgtPlc::xgk_cpuh();
    plc.state.get_mut().unwrap().warnings = 0x20;
    assert_eq!(answer(&plc, STATUS), hex(STATUS_RUN));
    let mut plc = XgtPlc::xgk_cpuh();
    let s = plc.state.get_mut().unwrap();
    (s.mode, s.errors) = (6, 2);
    assert_eq!(answer(&plc, STATUS), hex(STATUS_FAULT));

    let mut plc = XgtPlc::xbc();
    assert_eq!(answer(&plc, FLAGS), hex(FLAGS_RUN));
    // An address behind the end of the F area brings the documented refusal.
    let outside = "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 04 00 13 00 00 45 \
        54 00 14 00 00 00 01 00 07 00 25 46 42 39 39 39 39 10 00";
    assert_eq!(answer(&plc, outside), hex(REFUSED_LONG));
    plc.state.get_mut().unwrap().short_errors = true;
    assert_eq!(answer(&plc, outside), hex(REFUSED_SHORT));

    let mut plc = XgtPlc::xgk_cpuh();
    (plc.cpu_kind, plc.position, plc.reserved) = (0x11, 3, 0x0108);
    assert_eq!(
        answer(
            &plc,
            "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 00 00 0E 00 00 3C \
             54 00 02 00 00 00 01 00 04 00 25 4D 57 30"
        ),
        hex(
            "4C 53 49 53 2D 58 47 54 00 00 11 01 A0 11 00 00 0E 00 03 2F \
             55 00 02 00 08 01 00 00 01 00 02 00 00 00"
        )
    );
    let mut plc = XgtPlc::xgk_cpuh();
    (plc.cpu_kind, plc.position) = (2, 1);
    plc.state.get_mut().unwrap().mode = 8;
    assert_eq!(
        answer(
            &plc,
            "4C 53 49 53 2D 58 47 54 00 00 00 00 A0 33 00 01 10 00 00 3F \
             54 00 14 00 00 00 01 00 04 00 25 4D 42 30 02 00"
        ),
        hex(
            "4C 53 49 53 2D 58 47 54 00 00 02 08 A0 11 00 01 0E 00 01 26 \
             55 00 14 00 00 00 00 00 01 00 02 00 00 00"
        )
    );
}

/// `change` spoils one byte of a good answer; the checksum is left at zero, which some
/// modules do, so that only the field in question can be the reason.
fn spoiled(answer: &str, change: &[(usize, u8)]) -> String {
    let mut bytes = hex(answer);
    bytes[19] = 0;
    for (at, value) in change {
        bytes[*at] = *value;
    }
    bytes.iter().map(|b| format!("{b:02X} ")).collect()
}

#[tokio::test]
async fn foreign_answers_are_refused_and_close_the_connection() {
    let extra = format!("{STATUS_RUN} 4C");
    for (why, answer) in [
        ("company", spoiled(STATUS_RUN, &[(7, 0x55)])),
        ("a request comes back", spoiled(STATUS_RUN, &[(13, 0x33)])),
        ("invoke ID", spoiled(STATUS_RUN, &[(14, 2)])),
        ("invoke ID, high byte", spoiled(STATUS_RUN, &[(15, 1)])),
        ("checksum", spoiled(STATUS_RUN, &[(19, 0x34)])),
        ("command", spoiled(STATUS_RUN, &[(20, 0x55)])),
        ("command, high byte", spoiled(STATUS_RUN, &[(21, 1)])),
        ("data size", spoiled(STATUS_RUN, &[(30, 0x17)])),
        ("shorter than announced", spoiled(STATUS_RUN, &[(16, 0x25)])),
        ("longer than announced", spoiled(STATUS_RUN, &[(16, 0x23)])),
        ("no body", spoiled(STATUS_RUN, &[(16, 0)])),
        ("endless", spoiled(STATUS_RUN, &[(17, 0xFF)])),
        ("one more byte", extra),
        // Refused, but nothing says why.
        ("refusal", spoiled(STATUS_RUN, &[(26, 0xFF), (27, 0xFF)])),
    ] {
        let (peer, ep) = scripted(&[(STATUS, &answer)]).await;
        let mut c = XgtClient::connect(&xgt(ep, "xgk")).await.unwrap();
        let e = c.status().await.unwrap_err();
        let waits = why == "shorter than announced";
        let kind = if waits {
            ErrorKind::Timeout
        } else {
            ErrorKind::Protocol
        };
        assert_eq!(e.kind(), kind, "{why}: {e}");
        // The client is still alive here, yet the peer sees the connection end.
        peer.await.unwrap();
        assert_eq!(c.status().await.unwrap_err().kind(), ErrorKind::Protocol);
    }
}

/// A frame of the note as the first one of a connection.
fn first(frame: &str) -> String {
    let mut bytes = hex(frame);
    bytes[14] = 1;
    bytes[19] -= 1;
    bytes.iter().map(|b| format!("{b:02X} ")).collect()
}

/// RUN stands in the flags, something else in the header in front of them.
#[tokio::test]
async fn a_contradictory_mode_is_unknown() {
    for high in [2, 8, 0x11] {
        let answer = spoiled(&first(FLAGS_RUN), &[(11, high)]);
        let (peer, ep) = scripted(&[(&first(FLAGS), &answer)]).await;
        let h = XgtDriver.health(&xgt(ep, "xgb")).await.unwrap();
        assert_eq!(h.condition, Condition::Unknown);
        assert_eq!(h.mode, RunMode::Unknown);
        assert_eq!(codes(&h), ["PLC info mode"]);
        let word = format!("PLC info {high:02X}00");
        assert!(h.diagnostics[0].text.en.contains(&word));
        peer.await.unwrap();
    }
}

#[tokio::test]
async fn a_read_must_bring_what_was_asked_for() {
    let (request, good) = (first(FLAGS), first(FLAGS_RUN));
    for (change, passes) in [
        (vec![], true),
        // "Don't care" in the manual.
        (vec![(24, 8), (25, 1)], true),
        (vec![(22, 0x02)], false),
        (vec![(28, 2)], false),
        (vec![(30, 0x0B)], false),
        // Ten bytes that are consistent in themselves.
        (vec![(16, 0x16), (30, 0x0A)], false),
    ] {
        let mut answer = hex(&spoiled(&good, &change));
        answer.truncate(20 + usize::from(answer[16]));
        let answer: String = answer.iter().map(|b| format!("{b:02X} ")).collect();
        let (peer, ep) = scripted(&[(&request, &answer)]).await;
        let mut c = XgtClient::connect(&xgt(ep, "xgb")).await.unwrap();
        let r = c.read("%FB0", 12).await;
        assert_eq!(r.is_ok(), passes, "{change:?} {r:?}");
        drop(c);
        peer.await.unwrap();
    }
}

/// Each half comes in time, the whole does not.
#[tokio::test]
async fn one_timeout_covers_the_whole_answer() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = xgt(endpoint(listener.local_addr().unwrap().port()), "xgb");
    let pause = ep.timeout * 2 / 3;
    tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        for half in hex(&first(FLAGS_RUN)).chunks(22) {
            tokio::time::sleep(pause).await;
            let _ = stream.write_all(half).await;
        }
    });
    let mut c = XgtClient::connect(&ep).await.unwrap();
    assert_eq!(c.read("%FB0", 12).await, Err(DriverError::Timeout));
}

#[tokio::test]
async fn a_late_answer_is_never_taken_for_the_next_one() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut ep = xgt(endpoint(listener.local_addr().unwrap().port()), "xgk");
    ep.timeout = Duration::from_millis(100);
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        stream.read_exact(&mut [0; 26]).await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        let _ = stream.write_all(&hex(STATUS_RUN)).await;
    });
    let mut c = XgtClient::connect(&ep).await.unwrap();
    assert_eq!(c.status().await, Err(DriverError::Timeout));
    peer.await.unwrap();
    assert!(matches!(c.status().await, Err(DriverError::Protocol(_))));
}
