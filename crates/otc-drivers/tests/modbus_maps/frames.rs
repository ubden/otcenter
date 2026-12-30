//! The example frames of the protocol note, section 8.1, byte by byte.

use super::*;

/// The answer of a device to a whole frame.
fn answer(device: &MapDevice, request: &str) -> String {
    let reply = device.reply(&mut (), &bytes(request)).concat();
    reply.iter().map(|b| format!("{b:02x}")).collect()
}

fn named(texts: [&str; 3], per_answer: usize) -> Naming {
    Naming::Objects((0..).zip(texts.map(Into::into)).collect(), per_answer)
}

#[test]
fn the_simulator_answers_as_documented() {
    let m241 = MapDevice::m241();
    // Registers 108 to 110 in the counting from 1.
    m241.set(107, &[0x022B, 0x0000, 0x0064]);
    m241.set(60_016, &[0xFFFD]);
    let m580 = MapDevice::m241();
    m580.memory().naming = named(["Schneider Electric", "BMEP584020", "v02.10"], 3);
    let m262 = MapDevice::m262();
    m262.memory().naming = named(["Schneider Electric", "TM262L20MESE8T", "05.01.12.06"], 2);
    let dvp = MapDevice::dvp();
    dvp.set_coil(0x0BE8, false);
    let (m221, fbs, panel) = (MapDevice::m221(), MapDevice::fbs(), MapDevice::weintek());
    fbs.set(4139, &[1]);
    for (device, request, expected) in [
        (
            &m241,
            "000b00000006ff03006b0003",
            "000b00000009ff0306022b00000064",
        ),
        (
            &m241,
            "000100000005ff2b0e0100",
            "000100000035ff2b0e010100000300125363686e656964657220456c656374726963010a544d3234314345323454020b30352e30312e31322e3036",
        ),
        (
            &m580,
            "000100000005ff2b0e0100",
            "000100000030ff2b0e010100000300125363686e656964657220456c656374726963010a424d455035383430323002067630322e3130",
        ),
        (
            &m262,
            "000200000005ff2b0e0100",
            "00020000002cff2b0e0101ff020200125363686e656964657220456c656374726963010e544d3236324c32304d4553453854",
        ),
        (
            &m262,
            "000300000005ff2b0e0102",
            "000300000015ff2b0e0101000001020b30352e30312e31322e3036",
        ),
        (&dvp, "000100000005012b0e0100", "00010000000301ab01"),
        (
            &m262,
            "000400000006ff03ea600010",
            "000400000023ff0320101a0810e24000010105060c0000000000000000000000000002ffff00040000",
        ),
        (
            &m241,
            "000500000006ff03ea700004",
            "00050000000bff0308fffdffffffffffff",
        ),
        (
            &m241,
            "000600000006ff03ea7c0008",
            "000600000013ff031011112222333344445555666677778888",
        ),
        (&m221, "000700000006ff03ea6c0001", "000700000005ff03020003"),
        (
            &m221,
            "000800000006ff03ea7c0007",
            "000800000011ff030e91f3000000000000000000000000",
        ),
        (
            &dvp,
            "000900000006010313e90003",
            "00090000000901030688401ef0e110",
        ),
        (&dvp, "000a0000000601010be80001", "000a0000000401010100"),
        (&dvp, "000b00000006010104000010", "000b00000003018102"),
        (&fbs, "000c000000060103102b0001", "000c000000050103020001"),
        (&fbs, "000d00000006010310470001", "000d000000050103020104"),
        (
            &panel,
            "000e00000006010323410004",
            "000e0000000b010308001107e80005000e",
        ),
    ] {
        assert_eq!(answer(device, request), expected, "{request}");
    }
}

/// What the driver sends to one device, as text and without the header.
async fn sent(device: MapDevice, id: &str) -> Vec<String> {
    let (sim, ep) = tcp(device).await;
    let d = driver(id);
    d.identify(&ep).await.unwrap();
    d.health(&ep).await.unwrap();
    let _ = d.fingerprint(&ep).await;
    let seen = sim.device.seen.lock().unwrap();
    (seen.iter())
        .map(|p| p.iter().map(|b| format!("{b:02x}")).collect())
        .collect()
}

#[tokio::test]
async fn the_driver_sends_the_documented_requests() {
    let two_answers = MapDevice::m262();
    two_answers.memory().naming = named(["Schneider Electric", "TM262L20MESE8T", "05.01.12.06"], 2);
    for (device, id, requests) in [
        (
            two_answers,
            "schneider-m2x1",
            &[
                "2b0e0100",
                "2b0e0102",
                "03ea600010",
                "03ea700004",
                "03ea7c0008",
            ][..],
        ),
        (
            MapDevice::m221(),
            "schneider-m221",
            &["2b0e0100", "03ea6c0001", "03ea7c0007"],
        ),
        (MapDevice::dvp(), "delta-dvp", &["2b0e0100", "0313e90003"]),
        (
            MapDevice::fbs(),
            "fatek-fbs",
            &["2b0e0100", "03102b0001", "0310470001"],
        ),
        (MapDevice::weintek(), "weintek", &["2b0e0100", "0323410004"]),
    ] {
        let sent = sent(device, id).await;
        for r in requests {
            assert!(sent.iter().any(|s| s == r), "{id} never sent {r}: {sent:?}");
        }
    }
}

/// The first request with its header, as it goes over the wire.
#[tokio::test]
async fn the_header_names_the_unit() {
    use std::time::Duration;
    use tokio::{io::AsyncReadExt, net::TcpListener, time::timeout};
    for (id, unit, expected) in [
        ("schneider-m2x1", None, "000000000005ff2b0e0100"),
        ("weintek", None, "000000000005012b0e0100"),
        ("weintek", Some("7"), "000000000005072b0e0100"),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut ep = endpoint(listener.local_addr().unwrap().port());
        if let Some(unit) = unit {
            ep = ep.with_option("unit", unit);
        }
        let device = async {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut frame = [0; 11];
            stream.read_exact(&mut frame).await.unwrap();
            frame
        };
        let d = driver(id);
        let device = timeout(Duration::from_secs(5), device);
        let (frame, result) = tokio::join!(device, d.identify(&ep));
        assert_eq!(frame.unwrap().to_vec(), bytes(expected));
        assert!(result.is_err());
    }
}
