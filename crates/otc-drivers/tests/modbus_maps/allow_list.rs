//! Nothing but the permitted requests may reach the wire.

use otc_drivers::modbus_maps::{MapClient, Profile};

use super::*;

/// The allow-list written down a second time, from sections 3 to 5 of the protocol note.
fn allowed(id: &str, pdu: &[u8]) -> bool {
    let (function, first, count) = match *pdu {
        [0x2B, 0x0E, 1, object] => return object <= 2,
        [f, a, b, n, m] => (f, u16::from_be_bytes([a, b]), u16::from_be_bytes([n, m])),
        _ => return false,
    };
    // Terminals: function, first address and the one after the last.
    let (blocks, terminals): (&[_], &[_]) = match id {
        "schneider-m2x1" => (
            &[
                (3, 60_000, 16),
                (3, 60_016, 4),
                (3, 60_020, 4),
                (3, 60_024, 3),
                (3, 60_025, 2),
                (3, 60_028, 8),
                (3, 60_056, 11),
            ],
            &[],
        ),
        "schneider-m221" => (&[(3, 60_012, 1), (3, 60_028, 7)], &[]),
        "delta-dvp" => (
            &[
                (1, 0x0BE8, 10),
                (1, 0x0C28, 5),
                (1, 0x0C33, 1),
                (3, 0x13E9, 3),
                (3, 0x13EA, 2),
                (3, 0x13EC, 1),
                (3, 0x13F2, 3),
                (3, 0x142B, 2),
                (3, 0x1474, 1),
                (3, 0x1476, 2),
            ],
            &[(2, 0x0400, 0x0500), (1, 0x0500, 0x0600)],
        ),
        "weintek" => (
            &[
                (1, 9033, 1),
                (1, 9035, 4),
                (3, 9025, 4),
                (3, 9054, 2),
                (3, 9072, 6),
                (3, 9100, 14),
                (3, 9116, 9),
            ],
            &[],
        ),
        "fatek-fbs" => (
            &[
                (3, 3968, 1),
                (3, 4049, 1),
                (3, 4055, 1),
                (3, 4136, 3),
                (3, 4139, 1),
                (3, 4167, 1),
            ],
            &[(1, 0, 256), (1, 1000, 1256)],
        ),
        _ => panic!("{id}"),
    };
    let (start, end) = (u32::from(first), u32::from(first) + u32::from(count));
    blocks.contains(&(function, first, count))
        || (1..=255).contains(&count)
            && (terminals.iter())
                .any(|t: &(u8, u32, u32)| t.0 == function && t.1 <= start && end <= t.2)
}

async fn must_be_blocked(c: &mut MapClient, profile: &Profile, pdu: &[u8]) {
    let r = c.request(pdu).await;
    assert!(
        matches!(r, Err(DriverError::Blocked(_))),
        "{} {pdu:02X?} {r:?}",
        profile.id
    );
}

#[tokio::test]
async fn every_function_outside_the_allow_list_is_blocked_before_the_wire() {
    // Forms of requests that are allowed or that some device would carry out.
    let data = [
        "",
        "00",
        "0e",
        "0d",
        "0e00",
        "0e0100",
        "0e0103",
        "0e0200",
        "0e0300",
        "0e0400",
        "0e010000",
        "0d0100",
        "00000001",
        "ea600010",
        "ea6c0001",
        "ea7c0007",
        "f2300001",
        "0be8000a",
        "0c30ff00",
        "0c300000",
        "13e90003",
        "23410004",
        "2349ff00",
        "10470001",
        "0fd1a55a",
        "04000008",
        "05000008",
        "0fd1000102a55a",
        "0c3000010101",
        "0000000100000001020000",
    ]
    .map(bytes);
    for profile in ALL {
        let (sim, ep) = tcp(MapDevice::dvp()).await;
        let mut c = MapClient::connect(&ep, profile).await.unwrap();
        for function in 0..=u8::MAX {
            for data in &data {
                let pdu = [&[function], &data[..]].concat();
                if !allowed(profile.id, &pdu) {
                    must_be_blocked(&mut c, profile, &pdu).await;
                }
            }
        }
        must_be_blocked(&mut c, profile, &[]).await;
        assert_eq!(sim.requests(), 0);
    }
}

#[tokio::test]
async fn permitted_requests_are_blocked_in_any_other_form() {
    let good = [
        ("schneider-m2x1", "03ea600010"),
        ("schneider-m2x1", "03ea780003"),
        ("schneider-m221", "03ea6c0001"),
        ("delta-dvp", "010be8000a"),
        ("delta-dvp", "01050000ff"),
        ("delta-dvp", "0204000010"),
        ("delta-dvp", "0313e90003"),
        ("weintek", "0323410004"),
        ("weintek", "0123490001"),
        ("fatek-fbs", "0310470001"),
        ("fatek-fbs", "0104e70001"),
    ];
    for (id, hex) in good.into_iter().chain(ALL.map(|p| (p.id, "2b0e0100"))) {
        let good = bytes(hex);
        assert!(allowed(id, &good), "{id} {hex}");
        // Cut short, too long, and every value of every byte.
        let mut wrong: Vec<_> = (0..good.len()).map(|n| good[..n].to_vec()).collect();
        wrong.push([&good[..], &[0]].concat());
        for at in 0..good.len() {
            wrong.extend((0..=u8::MAX).map(|v| {
                let mut pdu = good.clone();
                pdu[at] = v;
                pdu
            }));
        }
        wrong.retain(|pdu| !allowed(id, pdu));
        assert!(wrong.len() > 700, "{id} {hex}: {}", wrong.len());
        let (sim, ep) = tcp(MapDevice::dvp()).await;
        let profile = driver(id).0;
        let mut c = MapClient::connect(&ep, profile).await.unwrap();
        for pdu in wrong {
            must_be_blocked(&mut c, profile, &pdu).await;
        }
        assert_eq!(sim.requests(), 0);
    }
}

/// The simulator carries these out, so a leak would show.
#[tokio::test]
async fn frames_that_change_a_machine_work_on_the_simulator_and_never_leave_the_driver() {
    let dvp = MapDevice::dvp();
    dvp.memory().coils.insert(0x0C30, true);
    let stop = bytes("000100000006 01050c300000".replace(' ', "").as_str());
    assert_eq!(dvp.reply(&mut (), &stop), std::slice::from_ref(&stop));
    assert!(!dvp.memory().coils[&0x0BE8], "the program has stopped");

    let fbs = MapDevice::fbs();
    fbs.set(4139, &[0]);
    let run = bytes("00010000000601060fd1a55a");
    assert_eq!(fbs.reply(&mut (), &run), std::slice::from_ref(&run));
    assert_eq!(fbs.memory().registers[&4139], 1, "forced to RUN");

    for (device, id, frame) in [(dvp, "delta-dvp", stop), (fbs, "fatek-fbs", run)] {
        let (sim, ep) = tcp(device).await;
        let profile = driver(id).0;
        let mut c = MapClient::connect(&ep, profile).await.unwrap();
        must_be_blocked(&mut c, profile, &frame[7..]).await;
        assert_eq!(sim.requests(), 0);
    }
}

#[tokio::test]
async fn all_functions_together_send_only_permitted_requests() {
    for (device, id) in PLANT {
        let (sim, ep) = tcp(device()).await;
        // With faults, so that the registers with their details are read as well.
        match id {
            "schneider-m2x1" => sim.device.set(60_024, &[3]),
            "delta-dvp" => [0x0BEC, 0x0C2B]
                .map(|c| sim.device.set_coil(c, true))
                .into_iter()
                .collect(),
            "fatek-fbs" => sim.device.set(4167, &[0]),
            _ => {}
        }
        let before = {
            let memory = sim.device.memory();
            (memory.registers.clone(), memory.coils.clone())
        };
        let d = driver(id);
        d.identify(&ep).await.unwrap();
        d.health(&ep).await.unwrap();
        if id == "fatek-fbs" {
            sim.device.set(4139, &[0]);
            d.health(&ep).await.unwrap();
            sim.device.set(4139, &[1]);
        }
        let _ = d.fingerprint(&ep).await;
        for start in ["X0", "Y0"] {
            let _ = d.read_io(&ep, &[IoRange::new(start, 256)]).await;
        }
        let _ = d.capture(&ep, &Progress::silent()).await;
        let seen = sim.device.seen.lock().unwrap();
        for pdu in seen.iter() {
            assert!(allowed(id, pdu), "{id} {pdu:02X?}");
        }
        // Every entry of the list is there because something needs it. Only an M251 has
        // one block in place of two others.
        let unused = (driver(id).0.blocks.iter())
            .filter(|b| !seen.iter().any(|pdu| pdu[..] == b.request()))
            .count();
        let expected = match sim.device.memory().registers.contains_key(&60_020) {
            _ if id != "schneider-m2x1" => 0,
            true => 1,
            false => 2,
        };
        assert_eq!(unused, expected, "{id}");
        let memory = sim.device.memory();
        assert_eq!((&memory.registers, &memory.coils), (&before.0, &before.1));
    }
}
