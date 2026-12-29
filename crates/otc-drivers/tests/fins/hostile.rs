//! Answers that are cut, padded, shifted or endless, and peers that are no PLC.

use std::time::Instant;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, UdpSocket},
};

use super::*;

/// What the simulator answers to a request, from the end code on.
fn answer(plc: &FinsPlc, command: [u8; 2], data: &[u8]) -> Vec<u8> {
    let head = [0x80, 0, 2, 0, 0, 0, 0, 0x63, 0, 1];
    let frame = [&head[..], &command, data].concat();
    plc.reply(&mut FinsSession::default(), &frame)[0][12..].to_vec()
}

/// Uses every function until one fails.
async fn everything(ep: &Endpoint) -> DriverResult<Capture> {
    FinsDriver.identify(ep).await?;
    FinsDriver.health(ep).await?;
    FinsDriver.fingerprint(ep).await?;
    FinsDriver.read_io(ep, &[IoRange::new("0.00", 1)]).await?;
    FinsDriver.capture(ep, &Progress::silent()).await
}

/// Small enough that a backup takes one block, so that many can be tried.
fn small() -> FinsPlc {
    let plc = FinsPlc::cj2m();
    plc.state.lock().unwrap().program = (1..=12).collect();
    plc
}

#[tokio::test]
async fn no_answer_is_taken_at_another_length() {
    let (sim, ep) = udp(small()).await;
    for (command, data) in [
        ([5, 1], "00"),
        ([5, 2], "0019"),
        ([6, 1], ""),
        ([6, 0x20], "01"),
        ([1, 1], "b3005a00000a"),
        ([3, 6], "ffff0000000003e0"),
        ([2, 1], "8010000001f2"),
    ] {
        let full = answer(&sim.device, command, &bytes(data));
        let cut = (0..full.len()).filter(|n| *n < 32 || n + 3 > full.len());
        let mut wrong: Vec<_> = cut.map(|n| full[..n].to_vec()).collect();
        wrong.push([&full[..], &[0]].concat());
        for reply in wrong {
            let len = reply.len();
            sim.device.state.lock().unwrap().refusals = vec![(command, reply)];
            let e = everything(&ep).await.unwrap_err();
            assert_eq!(e.kind(), ErrorKind::Protocol, "{command:?} {len}: {e:?}");
        }
    }
    // Forced status doubles the length; an answer without it must not pass.
    sim.device.state.lock().unwrap().refusals = vec![([1, 1], vec![0, 0, 0xFF, 0xFF])];
    let e = FinsDriver.read_io(&ep, &[IoRange::new("0.00", 1)]).await;
    assert!(matches!(e, Err(DriverError::Protocol(_))), "{e:?}");
}

#[tokio::test]
async fn a_block_from_another_place_is_not_saved() {
    let (sim, ep) = udp(small()).await;
    for (command, data, echo, last_flag) in [
        ([3, 6], "ffff0000000003e0", 2..10, 8),
        ([2, 1], "8010000001f2", 2..8, 6),
    ] {
        let good = answer(&sim.device, command, &bytes(data));
        for (at, bit) in echo.flat_map(|at| (0..8).map(move |bit| (at, bit))) {
            if (at, bit) == (last_flag, 7) {
                continue;
            }
            let mut reply = good.clone();
            reply[at] ^= 1 << bit;
            sim.device.state.lock().unwrap().refusals = vec![(command, reply)];
            let e = FinsDriver.capture(&ep, &Progress::silent()).await;
            assert!(
                matches!(e, Err(DriverError::Protocol(_))),
                "{command:?} byte {at} bit {bit}: {e:?}"
            );
        }
    }
    // Fewer bytes than asked for are only right at the end of the program.
    let short = [&bytes("0000ffff000000000008")[..], &[1; 8]].concat();
    sim.device.state.lock().unwrap().refusals = vec![([3, 6], short)];
    let e = FinsDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(e, Err(DriverError::Protocol(_))), "{e:?}");
    // An area that ends early is missing from the backup instead of being cut short,
    // also when the CPU sends its data together with "address range exceeded".
    let mut early = answer(&sim.device, [2, 1], &bytes("8010000001f2"));
    early[6] |= 0x80;
    let mut exceeded = early.clone();
    exceeded[..2].copy_from_slice(&[0x11, 0x04]);
    for reply in [early, exceeded] {
        sim.device.state.lock().unwrap().refusals = vec![([2, 1], reply)];
        let capture = FinsDriver.capture(&ep, &Progress::silent()).await.unwrap();
        assert!(capture.artifacts.iter().all(|a| a.path != "plc-setup.bin"));
        assert!(capture.missing.iter().any(|t| t.en.contains("PLC setup")));
    }
}

#[tokio::test]
async fn lists_without_an_end_are_given_up() {
    let mut plc = FinsPlc::cp1l();
    plc.program_size = 1;
    plc.state.lock().unwrap().program = vec![0; 10_000];
    let (sim, ep) = udp(plc).await;
    let e = FinsDriver.capture(&ep, &Progress::silent()).await;
    assert!(matches!(e, Err(DriverError::Protocol(_))), "{e:?}");
    assert_eq!(
        sim.requests(),
        5,
        "identity, dates and 2048 bytes in blocks"
    );

    let (sim, ep) = udp(FinsPlc::cj2m()).await;
    let same_unit = [&[0, 0, 1, 0x10][..], &[b'X'; 20]].concat();
    sim.device.state.lock().unwrap().refusals = vec![([5, 2], same_unit); 9];
    let e = FinsDriver.identify(&ep).await;
    assert!(matches!(e, Err(DriverError::Protocol(_))), "{e:?}");
    assert_eq!(sim.requests(), 3);
}

#[tokio::test]
async fn a_flood_of_foreign_datagrams_ends_in_time() {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(socket.local_addr().unwrap().port());
    let flood = tokio::spawn(async move {
        let mut buf = [0; 64];
        let (_, peer) = socket.recv_from(&mut buf).await.unwrap();
        loop {
            let _ = socket.send_to(&[0xC0; 40], peer).await;
            tokio::task::yield_now().await;
        }
    });
    let start = Instant::now();
    assert_eq!(FinsDriver.identify(&ep).await, Err(DriverError::Timeout));
    assert!(start.elapsed() < ep.timeout * 2);
    flood.abort();
}

/// A TCP server that answers each request with the next of these packets.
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
    endpoint(port).with_option("transport", "tcp")
}

#[tokio::test]
async fn tcp_peers_that_do_not_keep_to_the_protocol_are_left() {
    let nodes = bytes("46494e53000000100000000100000000000000fb000000c8");
    let probe = bytes("46494e53000000080000000600000000");
    let changed = |packet: &[u8], at: usize, value: u8| {
        let mut p = packet.to_vec();
        p[at] = value;
        p
    };
    let first = [
        ("another protocol", b"HTTP/1.1 400 Bad Request\r\n".to_vec()),
        ("endless length", bytes("46494e53ffffffff0000000100000000")),
        (
            "length too small",
            bytes("46494e53000000070000000100000000"),
        ),
        ("probes only", probe.repeat(9)),
        ("not the node answer", changed(&nodes, 11, 2)),
        ("client node 0", changed(&nodes, 19, 0)),
        ("client node 507", changed(&nodes, 18, 1)),
        ("PLC node 255", changed(&nodes, 23, 0xFF)),
        (
            "one node only",
            [&bytes("46494e530000000c")[..], &nodes[8..20]].concat(),
        ),
    ];
    for (what, reply) in first {
        let e = FinsDriver.identify(&scripted(vec![reply]).await).await;
        assert!(matches!(e, Err(DriverError::Protocol(_))), "{what}: {e:?}");
    }

    // The answer of the public recording, with the first sequence number of the driver.
    let mut good = bytes("46494e53000000720000000200000000c0000200fb0000c800010501");
    good.extend(answer(&FinsPlc::cp1l(), [5, 1], &[0]));
    let ep = scripted(vec![nodes.clone(), good.clone()]).await;
    assert!(FinsDriver.identify(&ep).await.is_ok());
    for (what, at, value) in [
        ("a request instead of an answer", 16, 0x80),
        ("for another client", 20, 0xFA),
        ("from another PLC", 23, 0xC7),
        ("from a unit on the rack", 24, 0x10),
        ("to another request", 25, 2),
        ("to another command", 26, 6),
        ("to another subcommand", 27, 2),
        ("no frame inside", 11, 1),
    ] {
        let ep = scripted(vec![nodes.clone(), changed(&good, at, value)]).await;
        let e = FinsDriver.identify(&ep).await;
        assert!(matches!(e, Err(DriverError::Protocol(_))), "{what}: {e:?}");
    }
}
