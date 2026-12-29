use std::{sync::Mutex, time::Duration};

use otc_core::*;
use otc_drivers::slmp::{Device, SlmpClient, SlmpDriver};
use otc_sim::{
    Wire,
    slmp::{File, MelsecCpu},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

use crate::common::{endpoint, tcp};

fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect()
}

/// A peer that expects exact requests, gives fixed answers and wants silence afterwards.
async fn scripted(exchanges: &[(&str, &str)]) -> (JoinHandle<()>, Endpoint) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let exchanges: Vec<_> = exchanges.iter().map(|(q, a)| (hex(q), hex(a))).collect();
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        for (request, answer) in exchanges {
            let mut got = vec![0; request.len()];
            stream.read_exact(&mut got).await.unwrap();
            assert_eq!(got, request);
            stream.write_all(&answer).await.unwrap();
        }
        assert_eq!(stream.read(&mut [0; 64]).await.unwrap_or(0), 0);
    });
    (peer, ep)
}

const TYPE_NAME: &str = "50 00 00 FF FF 03 00 06 00 10 00 01 01 00 00";
const FX5U: &str = "D0 00 00 FF FF 03 00 14 00 00 00 \
    46 58 35 55 2D 33 32 4D 52 2F 45 53 20 20 20 20 21 4A";
const SD0: &str = "50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 00 00 00 A9 08 00";

/// Section 4 of docs/protokol/slmp.md.
#[tokio::test]
async fn documented_type_names() {
    let q02 = "D0 00 00 FF FF 03 00 14 00 00 00 \
        51 30 32 55 43 50 55 20 20 20 20 20 20 20 20 20 63 02";
    let refused = "D0 00 00 FF FF 03 00 0B 00 59 C0 00 FF FF 03 00 01 01 00 00";
    for (answer, expected) in [
        (FX5U, Some(("FX5U-32MR/ES".to_string(), 0x4A21))),
        (q02, Some(("Q02UCPU".to_string(), 0x0263))),
        (refused, None),
    ] {
        let (peer, ep) = scripted(&[(TYPE_NAME, answer)]).await;
        let mut c = SlmpClient::connect(&ep).await.unwrap();
        assert_eq!(c.type_name().await, Ok(expected));
        drop(c);
        peer.await.unwrap();
    }
}

#[tokio::test]
async fn documented_reads() {
    let zeros = |n: usize| {
        let len = format!("{:02X}", n * 2 + 2);
        format!("D0 00 00 FF FF 03 00 {len} 00 00 00{}", " 00".repeat(n * 2))
    };
    let (z16, z8) = (zeros(16), zeros(8));
    let (peer, ep) = scripted(&[
        (
            SD0,
            "D0 00 00 FF FF 03 00 12 00 00 00 40 06 12 26 07 29 30 15 00 00 00 00 00 00 00 00",
        ),
        (
            SD0,
            "D0 00 00 FF FF 03 00 12 00 00 00 90 10 EA 07 0C 00 1D 00 07 00 0F 00 1E 00 02 00",
        ),
        (
            "50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 C8 00 00 A9 04 00",
            "D0 00 00 FF FF 03 00 0A 00 00 00 00 00 00 00 00 00 23 00",
        ),
        (
            "50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 30 00 00 91 01 00",
            "D0 00 00 FF FF 03 00 04 00 00 00 18 00",
        ),
        (
            "50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 0A 00 00 A9 10 00",
            &z16,
        ),
        (
            "50 00 00 FF FF 03 00 0C 00 10 00 01 04 00 00 08 02 00 A9 08 00",
            &z8,
        ),
        (
            SD0,
            "D0 00 00 FF FF 03 00 0B 00 01 C2 00 FF FF 03 00 01 04 00 00",
        ),
    ])
    .await;
    let mut c = SlmpClient::connect(&ep).await.unwrap();
    let sd = Device::SpecialRegister;
    assert_eq!(
        c.read(sd, 0, 8).await.unwrap(),
        [1600, 0x2612, 0x2907, 0x1530, 0, 0, 0, 0]
    );
    assert_eq!(
        c.read(sd, 0, 8).await.unwrap(),
        [0x1090, 2026, 12, 29, 7, 15, 30, 2]
    );
    assert_eq!(c.read(sd, 200, 4).await.unwrap(), [0, 0, 0, 0x23]);
    assert_eq!(c.read(Device::SpecialRelay, 48, 1).await.unwrap(), [0x18]);
    assert_eq!(c.read(sd, 10, 16).await.unwrap(), [0; 16]);
    assert_eq!(c.read(sd, 520, 8).await.unwrap(), [0; 8]);
    assert!(matches!(
        c.read(sd, 0, 8).await,
        Err(DriverError::Protected(_))
    ));
    drop(c);
    peer.await.unwrap();
}

#[tokio::test]
async fn documented_file_list_of_the_iq_r() {
    let ask = |head: &str| {
        format!(
            "50 00 00 FF FF 03 00 24 00 10 00 10 18 40 00 00 00 00 00 04 00 {head} 00 00 00 24 00 \
             08 00 24 00 4D 00 45 00 4C 00 50 00 52 00 4A 00 24 00"
        )
    };
    let record = "08 00 4C 00 49 00 4E 00 45 00 2E 00 43 00 53 00 56 00 \
        01 00 00 00 00 00 00 00 00 00 00 FA 71 91 47 00 00 00 04 00 00";
    let page = format!("D0 00 00 FF FF 03 00 2F 00 00 00 01 00 05 00 00 00 {record}");
    let end = "D0 00 00 FF FF 03 00 04 00 00 00 FF FF";
    let (peer, ep) = scripted(&[(&ask("01"), &page), (&ask("06"), end)]).await;
    let mut c = SlmpClient::connect(&ep).await.unwrap();
    let files = c.project_files().await.unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].name, "LINE.CSV");
    assert_eq!(files[0].stamp, "2015-12-17 14:15:52, 1024 bytes");
    drop(c);
    peer.await.unwrap();
}

#[tokio::test]
async fn foreign_answers_are_refused_and_close_the_connection() {
    let extra = format!("{FX5U} D0");
    for (answer, kind) in [
        // Station 01 instead of FF, and a request coming back instead of an answer.
        (
            FX5U.replacen("00 FF FF 03", "00 01 FF 03", 1),
            ErrorKind::Protocol,
        ),
        (TYPE_NAME.to_string(), ErrorKind::Protocol),
        // The error of another command, and an answer of another size.
        (
            "D0 00 00 FF FF 03 00 0B 00 59 C0 00 FF FF 03 00 01 04 00 00".into(),
            ErrorKind::Protocol,
        ),
        (
            "D0 00 00 FF FF 03 00 04 00 00 00 18 00".into(),
            ErrorKind::Protocol,
        ),
        ("D0 00 00 FF FF 03 00 01 00 00".into(), ErrorKind::Protocol),
        (
            "D0 00 00 FF FF 03 00 FF FF 00 00".into(),
            ErrorKind::Protocol,
        ),
        (extra, ErrorKind::Protocol),
        // "D00000FF03": the port is set to ASCII.
        (
            "44 30 30 30 30 30 46 46 30 33".into(),
            ErrorKind::Precondition,
        ),
    ] {
        let (peer, ep) = scripted(&[(TYPE_NAME, &answer)]).await;
        let mut c = SlmpClient::connect(&ep).await.unwrap();
        assert_eq!(c.type_name().await.unwrap_err().kind(), kind, "{answer}");
        // The client is still alive here, yet the peer sees the connection end.
        peer.await.unwrap();
        assert_eq!(c.type_name().await.unwrap_err().kind(), ErrorKind::Protocol);
    }
}

#[tokio::test]
async fn a_late_answer_is_never_taken_for_the_next_one() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut ep = endpoint(listener.local_addr().unwrap().port());
    ep.timeout = Duration::from_millis(100);
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        stream.read_exact(&mut [0; 15]).await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;
        let _ = stream.write_all(&hex(FX5U)).await;
    });
    let mut c = SlmpClient::connect(&ep).await.unwrap();
    assert_eq!(c.type_name().await, Err(DriverError::Timeout));
    peer.await.unwrap();
    assert!(c.type_name().await.is_err());
}

/// A CPU that frames every answer correctly and fills it with what `content` returns.
struct Hostile<F> {
    code: u16,
    content: F,
}

impl<F: Fn(u16, &[u8]) -> Vec<u8> + Send + Sync + 'static> Wire for Hostile<F> {
    type Session = ();

    fn frame_len(buf: &[u8]) -> Option<usize> {
        MelsecCpu::frame_len(buf)
    }

    fn reply(&self, _: &mut (), frame: &[u8]) -> Vec<Vec<u8>> {
        let command = u16::from_le_bytes([frame[11], frame[12]]);
        let data = if command == 0x0101 {
            [b"FX5 or other CPU", &self.code.to_le_bytes()[..]].concat()
        } else {
            (self.content)(command, &frame[15..])
        };
        let mut out = hex("D0 00 00 FF FF 03 00");
        out.extend((data.len() as u16 + 2).to_le_bytes());
        out.extend([0, 0]);
        out.extend(data);
        vec![out]
    }
}

#[tokio::test]
async fn file_lists_that_never_end_or_run_backwards_are_given_up() {
    let record = [&[1, 0, b'A', 0][..], &[0; 21]].concat();
    let named = |last: u32| [&[1, 0], &last.to_le_bytes()[..], &record].concat();
    let empty = |last: u32| [&[0, 0], &last.to_le_bytes()[..]].concat();
    let fixed = [&[1, 0][..], b"MAIN    QPG", &[0; 21]].concat();
    for (code, page, limit) in [
        (0x4800, named(u32::MAX), 65),
        (0x4800, empty(u32::MAX), 65),
        (0x4800, named(5), 3),
        (0x4800, named(0), 2),
        (0x0263, fixed, 65),
    ] {
        let content = move |_, _: &[u8]| page.clone();
        let (sim, ep) = tcp(Hostile { code, content }).await;
        let e = SlmpDriver.fingerprint(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Protocol);
        assert_eq!(sim.requests(), limit);
    }
}

#[tokio::test]
async fn random_content_never_panics_or_widens_the_requests() {
    for code in [0x0263, 0x4800, 0x4A21, 0x4999] {
        let seed = Mutex::new(0x2545_F491_4F6C_DD1Du64);
        let content = move |command, ask: &[u8]| {
            let mut seed = seed.lock().unwrap();
            let mut next = || {
                *seed ^= *seed << 13;
                *seed ^= *seed >> 7;
                *seed ^= *seed << 17;
                (*seed >> 32) as u8
            };
            let len = match command {
                0x0401 => usize::from(ask[4]) * 2,
                _ => usize::from(next()),
            };
            let mut data: Vec<u8> = (0..len).map(|_| next()).collect();
            // A small count, so that some lists get as far as their records.
            if command == 0x1810 && len > 1 {
                data[..2].copy_from_slice(&[next() % 3, 0]);
            }
            data
        };
        let (sim, ep) = tcp(Hostile { code, content }).await;
        let io = [IoRange::new("X7", 20), IoRange::new("Y0", 1)];
        // Few rounds: every one costs local ports, which Windows keeps back for minutes.
        for _ in 0..5 {
            SlmpDriver.health(&ep).await.unwrap();
            let before = sim.requests();
            for e in [
                SlmpDriver.fingerprint(&ep).await.err(),
                SlmpDriver.read_io(&ep, &io).await.err(),
            ] {
                assert!(!matches!(e, Some(DriverError::Blocked(_))));
            }
            // At most 64 pages for each of two drives, two reads, two type names.
            assert!(sim.requests() - before <= 132);
        }
    }
}

/// Reading requests in the one shape each that may pass.
const READ_SD0: [u8; 6] = [0, 0, 0, 0xA9, 8, 0];
const LIST_Q: [u8; 12] = [0x30, 0x30, 0x30, 0x30, 0, 0, 1, 0, 36, 0, 0, 0];
const LIST_R: &[u8] = b"\0\0\0\0\x04\0\x01\0\0\0\x24\0\x08\0$\0M\0E\0L\0P\0R\0J\0$\0";

#[tokio::test]
async fn everything_outside_the_allow_list_is_blocked_before_the_wire() {
    let (sim, ep) = tcp(MelsecCpu::r04()).await;
    let mut c = SlmpClient::connect(&ep).await.unwrap();
    let mut refused = async |command: u16, sub: u16, data: &[u8]| {
        let r = c.request(command, sub, data, 0..=4096).await;
        assert!(
            matches!(r, Err(DriverError::Blocked(_))),
            "{command:04X}/{sub:04X} {data:02X?} passed"
        );
    };
    let shapes: [&[u8]; 4] = [&[], &READ_SD0, &LIST_Q, LIST_R];
    let allowed = |command, sub, shape: usize| {
        matches!(
            (command, sub, shape),
            (0x0101, 0, 0) | (0x0401, 0, 1) | (0x1810, 0, 2) | (0x1810, 0x40, 3)
        )
    };
    // Every command, and for the three that read also every subcommand.
    for command in 0..=u16::MAX {
        let reads = [0x0101, 0x0401, 0x1810].contains(&command);
        let subs = if reads { 0..=u16::MAX } else { 0..=0 };
        for sub in subs.chain([0x01, 0x40]) {
            for (i, data) in shapes.iter().enumerate() {
                if !allowed(command, sub, i) {
                    refused(command, sub, data).await;
                }
            }
        }
    }
    // Every other device, among them M, D, B, W, L, F, R and ZR.
    for device in (0..=u8::MAX).filter(|d| ![0x91, 0x9C, 0x9D, 0xA9].contains(d)) {
        refused(0x0401, 0, &[0, 0, 0, device, 1, 0]).await;
    }
    // Every count that is empty or large, relays off a word border, ends of the areas.
    for n in (0..=u16::MAX).filter(|n| !(1..=65).contains(n)) {
        let [a, b] = n.to_le_bytes();
        refused(0x0401, 0, &[0, 0, 0, 0x9C, a, b]).await;
    }
    for (device, start, words) in [
        (0x9C, 1, 1),
        (0x9D, 8, 1),
        (0x91, 203, 1),
        (0x9C, 0x3000, 1),
        (0x9D, 0x2FF0, 2),
        (0x91, 8512, 1),
        (0xA9, 8511, 2),
        (0xA9, 0xFF_FFFF, 65),
    ] {
        let [a, b, c, _] = u32::to_le_bytes(start);
        refused(0x0401, 0, &[a, b, c, device, words, 0]).await;
    }
    // Cut short, too long, or with any byte changed that is not a file number or count.
    for (command, sub, shape, free) in [
        (0x0101u16, 0u16, &[][..], &[][..]),
        (0x0401, 0, &READ_SD0, &[0, 1, 2, 3, 4, 5]),
        (0x1810, 0, &LIST_Q, &[4, 6, 7, 8]),
        (0x1810, 0x40, LIST_R, &[6, 7, 8, 9, 10]),
    ] {
        for len in 0..shape.len() {
            refused(command, sub, &shape[..len]).await;
        }
        refused(command, sub, &[shape, &[0]].concat()).await;
        for at in (0..shape.len()).filter(|at| !free.contains(at)) {
            for value in (0..=u8::MAX).filter(|v| *v != shape[at]) {
                let mut data = shape.to_vec();
                data[at] = value;
                refused(command, sub, &data).await;
            }
        }
    }
    for (at, value) in [(4, 1), (4, 2), (4, 3), (6, 0), (8, 0), (8, 37)] {
        let mut data = LIST_Q;
        data[at] = value;
        refused(0x1810, 0, &data).await;
    }
    // The connection is still usable, and the device has seen this one request only.
    assert!(c.type_name().await.unwrap().is_some());
    assert_eq!(*sim.device.seen.lock().unwrap(), [(0x0101, 0)]);
}

/// The simulator against the examples printed in the SLMP manual, pages 47 to 49 and
/// 165. The driver never sends the bit form or reads M; here the simulator is on trial.
#[test]
fn the_simulator_answers_the_printed_examples() {
    let ask = |cpu: &MelsecCpu, request: &str| {
        let data = hex(request);
        let mut frame = hex("50 00 00 FF FF 03 00 00 00 10 00");
        frame[7] = data.len() as u8 + 2;
        frame.extend(data);
        cpu.reply(&mut (), &frame).remove(0)[9..].to_vec()
    };
    let cpu = MelsecCpu::q_module();
    let set = |on: &[usize]| {
        let mut s = cpu.state.lock().unwrap();
        s.m.fill(false);
        on.iter().for_each(|n| s.m[*n] = true);
    };
    set(&[103, 106, 107]);
    let bits = ask(&cpu, "01 04 01 00 64 00 00 90 08 00");
    assert_eq!(bits, hex("00 00 00 01 00 11"));
    // 1234 from M100 and 0002 from M116.
    set(&[102, 104, 105, 109, 112, 117]);
    let words = ask(&cpu, "01 04 00 00 64 00 00 90 02 00");
    assert_eq!(words, hex("00 00 34 12 02 00"));

    cpu.state.lock().unwrap().files = vec![File {
        attribute: 1,
        changed: [2010, 4, 1, 20, 50, 58],
        ..File::new(0, "ABCDEFGH.QPG", 1024)
    }];
    let list = ask(&cpu, "10 18 00 00 30 30 30 30 00 00 01 00 03 00 00 00");
    let record = "41 42 43 44 45 46 47 48 51 50 47 01 00 00 00 00 00 00 00 00 00 00 \
        5D A6 81 3C 00 00 00 04 00 00";
    assert_eq!(list, hex(&format!("00 00 01 00 {record}")));
}
