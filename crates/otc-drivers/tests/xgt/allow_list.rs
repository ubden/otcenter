//! Nothing but the permitted requests may reach the wire.

use super::*;

const FAMILIES: [&str; 5] = ["xgk", "xgi", "xgr", "xgb", "xec"];

fn read(kind: u16, blocks: u16, name: &[u8], count: u16) -> Vec<u8> {
    let mut body = vec![0x54, 0];
    body.extend(kind.to_le_bytes());
    body.extend([0, 0]);
    body.extend(blocks.to_le_bytes());
    body.extend((name.len() as u16).to_le_bytes());
    body.extend(name);
    body.extend(count.to_le_bytes());
    body
}

async fn assert_blocked(c: &mut XgtClient, body: &[u8]) {
    let r = c.request(body).await;
    assert!(
        matches!(r, Err(DriverError::Blocked(_))),
        "{body:02X?} {r:?}"
    );
}

#[tokio::test]
async fn the_whole_range_of_commands_is_blocked() {
    for family in FAMILIES {
        let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
        let mut c = XgtClient::connect(&xgt(ep, family)).await.unwrap();
        let has_status = !matches!(family, "xgb" | "xec");
        for command in 0..=0xFFFFu16 {
            let [low, high] = command.to_le_bytes();
            let mut long = read(0x14, 1, b"%FB0", 2);
            (long[0], long[1]) = (low, high);
            if command != 0x0054 {
                assert_blocked(&mut c, &long).await;
            }
            if command != 0x00B0 || !has_status {
                assert_blocked(&mut c, &[low, high, 0, 0, 0, 0]).await;
            }
            assert_blocked(&mut c, &[low, high]).await;
        }
        assert_blocked(&mut c, &[]).await;
        assert_blocked(&mut c, &[0x54]).await;
        assert_eq!(sim.requests(), 0, "{family}");
        // Blocking costs nothing: the connection still works.
        assert!(c.read("%FB0", 12).await.unwrap().data.is_ok());
        assert_eq!(*sim.device.seen.lock().unwrap(), [0x54]);
    }
}

#[tokio::test]
async fn permitted_commands_are_blocked_in_any_other_form() {
    let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
    let mut c = XgtClient::connect(&xgt(ep, "xgk")).await.unwrap();
    for good in [
        read(0x14, 1, b"%FB280", 16),
        read(0x14, 1, b"%PB18", 4),
        vec![0xB0, 0, 0, 0, 0, 0],
    ] {
        for len in 0..good.len() {
            assert_blocked(&mut c, &good[..len]).await;
        }
        assert_blocked(&mut c, &[&good[..], &[0]].concat()).await;
    }
    // Reserved words, other data types, more blocks, and a block behind the block.
    for at in 1..6 {
        assert_blocked(&mut c, &{
            let mut b = vec![0xB0, 0, 0, 0, 0, 0];
            b[at] = 1;
            b
        })
        .await;
    }
    for kind in (0..=0xFFFF).filter(|k| *k != 0x14) {
        assert_blocked(&mut c, &read(kind, 1, b"%FB0", 2)).await;
    }
    for blocks in (0..=0xFFFF).filter(|n| *n != 1) {
        assert_blocked(&mut c, &read(0x14, blocks, b"%FB0", 2)).await;
    }
    let mut two = read(0x14, 1, b"%FB0", 2);
    two.extend([4, 0, b'%', b'M', b'B', b'0', 2, 0]);
    assert_blocked(&mut c, &two).await;
    // A length that does not belong to the name.
    let mut wrong = read(0x14, 1, b"%FB10", 2);
    wrong[8] = 4;
    assert_blocked(&mut c, &wrong).await;
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn only_flags_inputs_and_outputs_can_be_named() {
    for family in FAMILIES {
        let has_p = matches!(family, "xgk" | "xgb");
        let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
        let mut c = XgtClient::connect(&xgt(ep, family)).await.unwrap();
        for area in 0..=255u8 {
            for kind in 0..=255u8 {
                let flat = kind == b'B' && (area == b'F' || area == b'P' && has_p);
                if !flat {
                    assert_blocked(&mut c, &read(0x14, 1, &[b'%', area, kind, b'0'], 8)).await;
                }
                let slots = kind == b'B' && matches!(area, b'I' | b'Q') && !has_p;
                if !slots {
                    let name = [&[b'%', area, kind][..], b"0.0.0"].concat();
                    assert_blocked(&mut c, &read(0x14, 1, &name, 8)).await;
                }
            }
        }
        assert_eq!(sim.requests(), 0, "{family}");
    }
}

/// The limits written down a second time, from section 9 of the protocol note.
#[tokio::test]
async fn areas_end_where_the_note_ends_them() {
    for (family, most, p_end, bases) in [
        ("xgk", 256, 8192, 0),
        ("xgb", 128, 2048, 0),
        ("xgi", 256, 0, 128),
        ("xgr", 256, 0, 128),
        ("xec", 128, 0, 16),
    ] {
        let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
        let mut c = XgtClient::connect(&xgt(ep, family)).await.unwrap();
        for (area, end) in [("F", 400u32), ("P", p_end)] {
            for start in (0..=500).chain([2046, 2048, 8190, 8192, 65534, 65536, 100_000]) {
                for count in [
                    0, 1, 2, 3, 12, 127, 128, 129, 130, 255, 256, 257, 258, 65534,
                ] {
                    let ok = start % 2 == 0
                        && count % 2 == 0
                        && count > 0
                        && count <= most
                        && start + u32::from(count) <= end;
                    if !ok {
                        let name = format!("%{area}B{start}");
                        assert_blocked(&mut c, &read(0x14, 1, name.as_bytes(), count)).await;
                    }
                }
            }
        }
        for base in [0, 1, 15, 16, 127, 128, 999] {
            for slot in [0, 15, 16, 99] {
                for (byte, count) in [(0, 0), (0, 2), (0, 8), (0, 9), (0, 16), (1, 8), (8, 8)] {
                    let ok = base < bases && slot < 16 && byte == 0 && count == 8;
                    if !ok {
                        let name = format!("%QB{base}.{slot}.{byte}");
                        assert_blocked(&mut c, &read(0x14, 1, name.as_bytes(), count)).await;
                    }
                }
            }
        }
        for name in [
            "%FB",
            "%FB00",
            "%FB+2",
            "%FB-2",
            "%FB 2",
            "%FB2 ",
            "%FB2A",
            "%FB0.0.0",
            "%fb0",
            "FB0",
            "%IB0",
            "%IB0.0",
            "%IB0.0.0.0",
            "%IB00.0.0",
            "%IB0..0",
            "%IB.0.0",
            "%IB0.0.00",
            "%QB0.0.",
            "%PB08",
            "%FB\u{661}",
            "%FW0",
            "%FX0",
        ] {
            assert_blocked(&mut c, &read(0x14, 1, name.as_bytes(), 8)).await;
        }
        assert_eq!(sim.requests(), 0, "{family}");
    }
}

#[tokio::test]
async fn all_functions_together_only_read() {
    for (plc, family, range) in [
        (XgtPlc::xgk_cpuh(), "xgk", "P0009F"),
        (XgtPlc::xgi_cpuu(), "xgi", "%IX0.0.60"),
        (XgtPlc::xgr_cpuh(), "xgr", "%QX0.0.60"),
        (XgtPlc::xbc(), "xgb", "P0009F"),
        (XgtPlc::xec(), "xec", "%IX0.0.60"),
    ] {
        let (sim, ep) = tcp(plc).await;
        let ep = xgt(ep, family);
        XgtDriver.identify(&ep).await.unwrap();
        XgtDriver.health(&ep).await.unwrap();
        XgtDriver.fingerprint(&ep).await.unwrap();
        let ranges = [IoRange::new(range, 100)];
        XgtDriver.read_io(&ep, &ranges).await.unwrap();
        let _ = XgtDriver.capture(&ep, &Progress::silent()).await;

        let compact = matches!(family, "xgb" | "xec");
        let seen = sim.device.seen.lock().unwrap();
        assert!(seen.len() < 16, "{family}: {} requests", seen.len());
        for command in seen.iter() {
            assert!(
                *command == 0x54 || *command == 0xB0 && !compact,
                "{command:04X}"
            );
        }
        for (kind, name, bytes) in sim.device.reads.lock().unwrap().iter() {
            assert_eq!(*kind, 0x14);
            assert!(["%FB", "%PB", "%IB", "%QB"].contains(&&name[..3]), "{name}");
            assert!(*bytes <= if compact { 128 } else { 256 }, "{name} {bytes}");
        }
    }
}
