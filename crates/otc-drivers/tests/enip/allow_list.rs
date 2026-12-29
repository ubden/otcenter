//! Nothing but the requests of section 5 of `docs/protokol/ethernet-ip.md` may leave.
//! The list stands here a second time, taken from the note and not from the driver.

use super::*;

const SEND: u16 = 0x6F;

/// The data of SendRRData around a CIP message.
fn send(message: &[u8]) -> Vec<u8> {
    let head = [
        0,
        0,
        0,
        0,
        5,
        0,
        2,
        0,
        0,
        0,
        0,
        0,
        0xB2,
        0,
        message.len() as u8,
        0,
    ];
    [&head, message].concat()
}

/// Unconnected Send to a slot.
fn routed(inner: &[u8], slot: u8) -> Vec<u8> {
    let head = [0x52, 2, 0x20, 6, 0x24, 1, 0x0A, 5, inner.len() as u8, 0];
    [&head, inner, &[1, 0, 1, slot]].concat()
}

/// A PCCC request from command to data, with the transaction number 0.
fn pccc(command: u8, function: u8, data: &[u8]) -> Vec<u8> {
    let head = bytes("4b02206724010709100910197 1");
    [&head[..], &[command, 0, 0, 0, function], data].concat()
}

/// Every message that each device may get.
fn allowed(family: Family) -> Vec<Vec<u8>> {
    let identity = bytes("010220012401");
    match family {
        Family::Logix => {
            let changes = bytes("030320ac25000100050001000200030004000a00");
            let tag = bytes("4c0691094f54435f41756469740002 00");
            [identity, changes, tag].map(|m| routed(&m, 0)).into()
        }
        Family::Micro800 => vec![identity, bytes("0e03200124013008")],
        Family::Slc => vec![
            pccc(0x06, 0x03, &[]),
            pccc(0x0F, 0xA2, &[0x20, 2, 0x84, 0, 0]),
            pccc(0x0F, 0xA2, &[2, 7, 0x89, 0, 0]),
        ],
        Family::Plc5 => vec![
            pccc(0x06, 0x03, &[]),
            pccc(0x0F, 0x01, &[0, 0, 15, 0, 6, 2, 0, 30]),
            pccc(0x0F, 0x01, &[0, 0, 1, 0, 6, 2, 57, 2]),
        ],
        Family::Other => vec![],
    }
}

/// One open session with a device of each family.
async fn clients() -> Vec<(Family, Sim<EnipDevice>, EnipClient)> {
    let mut all = Vec::new();
    for (family, device, change) in [
        (Family::Logix, audited(), "OTC_Audit"),
        (Family::Micro800, EnipDevice::micro850(), ""),
        (Family::Slc, EnipDevice::slc(), "N7:0"),
        (Family::Plc5, EnipDevice::plc5(), ""),
        (Family::Other, EnipDevice::other(47, 0x0C, "NJ501-1300"), ""),
    ] {
        let (sim, ep) = tcp(device).await;
        let ep = ep.with_option("change_value", change);
        let (mut client, device) = EnipClient::connect(&ep).await.unwrap();
        assert_eq!(device.family(), family);
        client.register().await.unwrap();
        all.push((family, sim, client));
    }
    all
}

/// Connecting takes two frames; whatever is blocked adds none.
async fn nothing_was_sent(sim: &Sim<EnipDevice>) {
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(sim.requests(), 2);
}

async fn blocked(client: &mut EnipClient, command: u16, data: &[u8]) {
    let result = client.exchange(command, data).await;
    assert!(
        matches!(result, Err(DriverError::Blocked(_))),
        "{command:04X} {data:02X?}: {result:?}"
    );
}

#[tokio::test]
async fn every_other_encapsulation_command_is_blocked() {
    // This layer is the same for every family.
    let (family, sim, mut client) = clients().await.remove(0);
    let good = send(&allowed(family)[0]);
    for command in 0..=u16::MAX {
        // UnRegisterSession, sent by `finish`.
        if command != 0x66 {
            blocked(&mut client, command, &[]).await;
        }
        // A second session on the same connection is refused as well.
        blocked(&mut client, command, &[1, 0, 0, 0]).await;
        if command != SEND {
            blocked(&mut client, command, &good).await;
        }
    }
    nothing_was_sent(&sim).await;
}

#[tokio::test]
async fn without_a_session_nothing_can_be_asked() {
    let (sim, ep) = tcp(EnipDevice::slc()).await;
    let (mut client, _) = EnipClient::connect(&ep).await.unwrap();
    for message in allowed(Family::Slc) {
        blocked(&mut client, SEND, &send(&message)).await;
    }
    blocked(&mut client, 0x66, &[]).await;
    blocked(&mut client, 0x63, &[0]).await;
    for version in [
        &[][..],
        &[1, 0],
        &[1, 0, 1, 0],
        &[2, 0, 0, 0],
        &[1, 0, 0, 0, 0],
    ] {
        blocked(&mut client, 0x65, version).await;
    }
    assert_eq!(sim.requests(), 1);
}

#[tokio::test]
async fn every_other_service_and_class_is_blocked() {
    for (family, sim, mut client) in clients().await {
        let listed = allowed(family);
        let wrap = |inner: &[u8]| match family {
            Family::Logix => routed(inner, 0),
            _ => inner.to_vec(),
        };
        for code in 0..=u16::MAX {
            let [service, class] = code.to_be_bytes();
            let message = wrap(&[service, 2, 0x20, class, 0x24, 1]);
            if !listed.contains(&message) {
                blocked(&mut client, SEND, &send(&message)).await;
            }
        }
        if !matches!(family, Family::Logix | Family::Micro800) {
            nothing_was_sent(&sim).await;
            continue;
        }
        // Classes in the long form, among them the file transfer of the panels (04FD).
        for class in 0..=u16::MAX {
            let [low, high] = class.to_le_bytes();
            let service = if class % 2 == 0 { 0x01 } else { 0x4B };
            let message = wrap(&[service, 3, 0x21, 0, low, high, 0x24, 1]);
            blocked(&mut client, SEND, &send(&message)).await;
        }
        for (service, attribute) in (0..=u16::MAX).map(|n| n.to_be_bytes().into()) {
            let message = wrap(&[service, 3, 0x20, 1, 0x24, 1, 0x30, attribute]);
            if !listed.contains(&message) {
                blocked(&mut client, SEND, &send(&message)).await;
            }
        }
        nothing_was_sent(&sim).await;
    }
}

#[tokio::test]
async fn every_other_pccc_command_is_blocked() {
    for (family, sim, mut client) in clients().await {
        let listed = allowed(family);
        let shapes: &[&[u8]] = match family {
            Family::Slc => &[&[], &[0x20, 2, 0x84, 0, 0]],
            Family::Plc5 => &[&[], &[0, 0, 1, 0, 6, 2, 57, 2]],
            _ => &[&[]],
        };
        for code in 0..=u16::MAX {
            let [command, function] = code.to_be_bytes();
            for data in shapes {
                let message = pccc(command, function, data);
                if !listed.contains(&message) {
                    blocked(&mut client, SEND, &send(&message)).await;
                }
            }
        }
        // Every file with every type: a wrong pair has stopped a MicroLogix.
        let files = if family == Family::Slc { u16::MAX } else { 0 };
        for code in 0..=files {
            let [file, kind] = code.to_be_bytes();
            for size in [2, 0x20] {
                let message = pccc(0x0F, 0xA2, &[size, file, kind, 0, 0]);
                if !listed.contains(&message) {
                    blocked(&mut client, SEND, &send(&message)).await;
                }
            }
        }
        nothing_was_sent(&sim).await;
    }
}

#[tokio::test]
async fn one_changed_missing_or_added_byte_blocks_a_request() {
    /// Where the transaction number stands in a PCCC request; it may have any value.
    const TRANSACTION: std::ops::Range<usize> = 31..33;
    for (family, sim, mut client) in clients().await {
        for message in allowed(family) {
            let good = send(&message);
            let is_pccc = message[0] == 0x4B;
            for at in 0..good.len() {
                if is_pccc && TRANSACTION.contains(&at) {
                    continue;
                }
                let mut data = good.clone();
                for value in (0..=u8::MAX).filter(|v| *v != good[at]) {
                    data[at] = value;
                    blocked(&mut client, SEND, &data).await;
                }
            }
            for len in 0..good.len() {
                blocked(&mut client, SEND, &good[..len]).await;
                // Cut, but with lengths that fit.
                if len < message.len() {
                    blocked(&mut client, SEND, &send(&message[..len])).await;
                }
            }
            for extra in [&[0][..], &[1], &[0, 0], &[1, 0, 1, 0]] {
                blocked(&mut client, SEND, &[&good, extra].concat()).await;
                blocked(&mut client, SEND, &send(&[&message, extra].concat())).await;
            }
        }
        nothing_was_sent(&sim).await;
    }
}

#[tokio::test]
async fn requests_of_one_family_are_blocked_on_the_others() {
    let families = [Family::Logix, Family::Micro800, Family::Slc, Family::Plc5];
    for (family, sim, mut client) in clients().await {
        for other in families.into_iter().filter(|f| *f != family) {
            for message in allowed(other) {
                if !allowed(family).contains(&message) {
                    blocked(&mut client, SEND, &send(&message)).await;
                }
            }
        }
        nothing_was_sent(&sim).await;
    }
}

#[tokio::test]
async fn no_way_leads_further_than_the_slot() {
    let (_, sim, mut client) = clients().await.remove(0);
    let identity = bytes("010220012401");
    let nested = routed(&routed(&identity, 0), 0);
    // Recorded: a request that a module passes on to another network.
    let recorded =
        bytes("5202200624010 7e906000102200124010a000104120f3133302e3135312e3133322e31323500");
    let two_hops = [
        &routed(&identity, 0)[..10 + identity.len()],
        &[2, 0, 1, 0, 2, 5],
    ]
    .concat();
    for message in [nested, recorded, two_hops, identity] {
        blocked(&mut client, SEND, &send(&message)).await;
    }
    // Tags that nobody has named, also as part of a name.
    for name in ["OTC_Audi", "otc_audit", "Motor_On", "OTC_Audit2"] {
        let mut path = [&[0x91, name.len() as u8], name.as_bytes()].concat();
        path.resize(path.len().next_multiple_of(2), 0);
        let read = [&[0x4C, (path.len() / 2) as u8], &path[..], &[2, 0]].concat();
        blocked(&mut client, SEND, &send(&routed(&read, 0))).await;
    }
    nothing_was_sent(&sim).await;
}

/// Whether the note allows this message, in any family.
fn is_a_read(message: &[u8]) -> bool {
    let place = match message {
        [0x4B, _, 0x20, 0x67, 0x24, 1, 7, _, _, _, _, _, _, rest @ ..] => rest,
        [0x01, 2, 0x20, 1, 0x24, 1] | [0x0E, 3, 0x20, 1, 0x24, 1, 0x30, 8] => return true,
        [0x03, 3, 0x20, 0xAC, 0x25, 0, 1, 0, 5, 0, attributes @ ..] => {
            return attributes == [1, 0, 2, 0, 3, 0, 4, 0, 10, 0];
        }
        [0x4C, _, 0x91, _, .., 2, 0] => {
            return message[4..].starts_with(b"OTC_Audit") || message[4..].starts_with(b"Audit");
        }
        _ => return false,
    };
    matches!(
        place,
        [0x06, 0, _, _, 0x03]
            | [0x0F, 0, _, _, 0xA2, 0x20, 2, 0x84, 0, 0]
            | [0x0F, 0, _, _, 0xA2, 2, 7, 0x89, 0, 0]
            | [
                0x0F,
                0,
                _,
                _,
                0xA2,
                2,
                0xFF,
                0xFF,
                0,
                0x89,
                0xFF,
                0xFF,
                0,
                0
            ]
            | [0x0F, 0, _, _, 0x01, 0, 0, _, 0, 6, 2, _, 0..=0x52]
    )
}

#[tokio::test]
async fn all_functions_together_only_read() {
    for (device, slot, change) in every_device() {
        let name = device.state.lock().unwrap().port.name.clone();
        let (sim, ep) = tcp(device).await;
        let ep = ep
            .with_option("slot", slot)
            .with_option("change_value", change);
        EnipDriver.identify(&ep).await.unwrap();
        EnipDriver.health(&ep).await.unwrap();
        let print = EnipDriver.fingerprint(&ep).await;
        let watched = !matches!(name.as_str(), "2080-L50E-24QBB" | "NJ501-1300");
        assert_eq!(print.is_ok(), watched, "{name}: {print:?}");
        let _ = EnipDriver.read_io(&ep, &[IoRange::new("0", 8)]).await;
        let _ = EnipDriver.capture(&ep, &Progress::silent()).await;

        for command in sim.device.commands.lock().unwrap().iter() {
            assert!(
                matches!(command, 0x63 | 0x65 | 0x66 | 0x6F),
                "{command:04X}"
            );
        }
        for message in sim.device.seen.lock().unwrap().iter() {
            assert!(is_a_read(message), "{name}: {message:02X?}");
        }
        assert!(sim.requests() <= 16, "{name}: {}", sim.requests());
        if let Some(plc) = &sim.device.state.lock().unwrap().legacy {
            assert!(plc.written == 0 && !plc.dead, "{name}");
        }
    }
}

/// The neighbours of the allowed requests do harm, in the simulator as in the manuals.
#[test]
fn the_simulator_carries_out_what_the_driver_must_not_send() {
    let ask = |plc: &EnipDevice, message: &[u8]| {
        let mut session = EnipSession::default();
        let register = bytes("65000400000000000000000000000000000000000000000001000000");
        let opened = plc.reply(&mut session, &register).remove(0);
        let data = send(message);
        let mut frame = vec![0x6F, 0, data.len() as u8, 0];
        frame.extend(&opened[4..8]);
        frame.resize(24, 0);
        frame.extend(data);
        plc.reply(&mut session, &frame)
    };
    let logix = audited();
    let write = bytes("4d0691094f54435f417564697400c4000100ffffffff");
    ask(&logix, &routed(&write, 0));
    let tags = logix.state.lock().unwrap().tags["OTC_Audit"].1.clone();
    assert_eq!(tags[..4], [0xFF; 4], "one bit away from the read");

    let micrologix = EnipDevice::micrologix();
    ask(&micrologix, &pccc(0x0F, 0xAA, &[2, 7, 0x89, 0, 0, 1, 0]));
    assert_eq!(micrologix.legacy(|p| p.written), 1);
    let answers = ask(&micrologix, &pccc(0x0F, 0xA2, &[2, 2, 0x47, 0, 0]));
    assert!(answers.is_empty() && micrologix.legacy(|p| p.dead));

    let plc5 = EnipDevice::plc5();
    ask(
        &plc5,
        &pccc(0x0F, 0x00, &[0, 0, 1, 0, 6, 2, 57, 0xFF, 0xFF]),
    );
    assert_eq!(plc5.legacy(|p| p.status()[57]), 0xFFFF);
}

/// Numbers from 255 on take three bytes. Every form of the address allows its own word only.
#[tokio::test]
async fn long_addresses_are_checked_byte_by_byte_as_well() {
    for (change, place) in [
        ("N9:254", &[9, 0x89, 254, 0][..]),
        ("N9:255", &[9, 0x89, 0xFF, 0xFF, 0, 0]),
        ("N255:1", &[0xFF, 0xFF, 0, 0x89, 1, 0]),
        ("N255:255", &[0xFF, 0xFF, 0, 0x89, 0xFF, 0xFF, 0, 0]),
    ] {
        let (sim, ep) = tcp(EnipDevice::micrologix()).await;
        let ep = ep.with_option("change_value", change);
        let (mut client, _) = EnipClient::connect(&ep).await.unwrap();
        client.register().await.unwrap();
        for at in 0..place.len() {
            for value in (0..=u8::MAX).filter(|v| *v != place[at]) {
                let mut other = place.to_vec();
                other[at] = value;
                let message = pccc(0x0F, 0xA2, &[&[2], &other[..]].concat());
                blocked(&mut client, SEND, &send(&message)).await;
            }
            let cut = pccc(0x0F, 0xA2, &[&[2], &place[..at]].concat());
            blocked(&mut client, SEND, &send(&cut)).await;
        }
        nothing_was_sent(&sim).await;
        let good = pccc(0x0F, 0xA2, &[&[2], place].concat());
        assert!(client.exchange(SEND, &send(&good)).await.is_ok());
    }
}
