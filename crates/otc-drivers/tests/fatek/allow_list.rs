use std::collections::HashSet;

use otc_drivers::fatek::{FatekClient, Framing};

use super::*;

const FBS_REGISTERS: &[u8] = b"07R04049R04136R04137R04138R04139R04157R04167";
const M_REGISTERS: &[u8] = &[13, 0x52, 0x8A, 0x20];

/// Every way to ask an FBs for inputs or outputs, spelled out.
fn ascii_points() -> HashSet<Vec<u8>> {
    let mut all = HashSet::from([b"02M1912".to_vec()]);
    for count in 1..=256 {
        for first in 0..=256 - count {
            for letter in ["X", "Y"] {
                all.insert(format!("{:02X}{letter}{first:04}", count % 256).into_bytes());
            }
        }
    }
    all
}

/// The allow-list written down a second time, from section 7 of the protocol note.
fn allowed(points: &HashSet<Vec<u8>>, framing: Framing, command: u8, data: &[u8]) -> bool {
    match (framing, command) {
        (_, 0x40) | (Framing::Ascii, 0x53) => data.is_empty(),
        (Framing::Ascii, 0x48) => data == FBS_REGISTERS,
        (Framing::Ascii, 0x44) => points.contains(data),
        (Framing::Binary, 0x46) => data == M_REGISTERS,
        (Framing::Binary, 0x44) => {
            let count = |n: u8| if n == 0 { 256 } else { u32::from(n) };
            data.len() == 4
                && (data[1] == 0x58 || data[1] == 0x59)
                && u32::from(data[2]) * 256 + u32::from(data[3]) + count(data[0]) <= 1024
        }
        _ => false,
    }
}

#[tokio::test]
async fn everything_outside_the_allow_list_is_blocked_before_the_wire() {
    let points = ascii_points();
    let shapes: &[&[u8]] = &[
        b"",
        b"0",
        b"1",
        b"01",
        b"0000",
        b"ABCDEFG",
        b"06X0050",
        b"00Y0000",
        b"02M1912",
        b"01M1912",
        b"03M1912",
        b"02M1913",
        b"01M1914",
        b"01M2001",
        b"01S0000",
        b"01R04049",
        b"01D00000",
        b"01WX0000",
        b"01DWY0000",
        b"1M1912",
        b"01Y00001",
        b"01R04049A55A",
        FBS_REGISTERS,
        &[0],
        &[1],
        &[6, 0x58, 0, 50],
        &[0, 0x59, 3, 0],
        &[1, 0x4D, 0x23, 0xA0],
        &[1, 0x52, 0x8A, 0x23],
        &[13, 0x52, 0x8A, 0x20],
        &[1, 0x52, 0x8A, 0x23, 0, 2],
        &[3, 0x59, 0, 0],
        &[1, 0x59, 0, 0, 1],
        &[2, 0x57, 0x58, 0, 0],
    ];
    for framing in [Framing::Ascii, Framing::Binary] {
        let (sim, ep) = match framing {
            Framing::Ascii => tcp(FatekPlc::fbs_20mc()).await,
            Framing::Binary => m_series().await,
        };
        let mut c = FatekClient::connect(&ep, framing).await.unwrap();
        let mut refused = 0;
        for command in 0..=255 {
            for data in shapes {
                if allowed(&points, framing, command, data) {
                    continue;
                }
                let r = c.request(command, data, 0).await;
                assert!(
                    matches!(r, Err(DriverError::Blocked(_))),
                    "{framing:?} {command:02X} {data:02X?} {r:?}"
                );
                refused += 1;
            }
        }
        assert!(refused > 255 * shapes.len());
        assert_eq!(sim.requests(), 0);
        // The client is still usable, because nothing has been sent.
        assert_eq!(c.status().await, Ok(1));
    }
}

#[tokio::test]
async fn permitted_commands_are_blocked_in_any_other_form() {
    let points = ascii_points();
    let ascii: &[(u8, &[u8])] = &[
        (0x40, b""),
        (0x53, b""),
        (0x48, FBS_REGISTERS),
        (0x44, b"02M1912"),
        (0x44, b"06X0050"),
        (0x44, b"00Y0000"),
        (0x44, b"01X0255"),
    ];
    let binary: &[(u8, &[u8])] = &[
        (0x40, &[]),
        (0x46, M_REGISTERS),
        (0x44, &[6, 0x58, 0, 50]),
        (0x44, &[0, 0x59, 3, 0]),
        (0x44, &[1, 0x58, 3, 255]),
    ];
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    for (framing, (sim, ep), good) in [
        (Framing::Ascii, fbs, ascii),
        (Framing::Binary, m_series().await, binary),
    ] {
        let mut wrong = Vec::new();
        for (command, data) in good {
            assert!(allowed(&points, framing, *command, data), "{command:02X}");
            // Cut short, too long, twice, and every value of every byte.
            wrong.extend((0..data.len()).map(|n| (*command, data[..n].to_vec())));
            for tail in [&[0][..], b"0", b"\x03", data] {
                wrong.push((*command, [data, tail].concat()));
            }
            for at in 0..data.len() {
                wrong.extend((0..=255).map(|v| {
                    let mut d = data.to_vec();
                    d[at] = v;
                    (*command, d)
                }));
            }
        }
        wrong.retain(|(command, data)| !allowed(&points, framing, *command, data));
        assert!(wrong.len() > 1000);
        let mut c = FatekClient::connect(&ep, framing).await.unwrap();
        for (command, data) in wrong {
            let r = c.request(command, &data, 0).await;
            assert!(
                matches!(r, Err(DriverError::Blocked(_))),
                "{framing:?} {command:02X} {data:02X?} {r:?}"
            );
        }
        // Points that do not exist, through the function that builds the request.
        let end = if framing == Framing::Ascii { 256 } else { 1024 };
        for (letter, first, count) in [
            (b'X', end, 1),
            (b'Y', end - 1, 2),
            (b'X', 10_000, 1),
            (b'X', u16::MAX, 1),
            (b'M', 0, 1),
            (b'S', 0, 1),
        ] {
            let r = c.points(letter, first, count).await;
            assert!(matches!(r, Err(DriverError::Blocked(_))), "{first} {r:?}");
        }
        assert_eq!(sim.requests(), 0);
    }
}

#[tokio::test]
async fn all_functions_together_send_only_permitted_commands() {
    let points = ascii_points();
    let fbs = tcp(FatekPlc::fbs_20mc()).await;
    let fbe = tcp(FatekPlc::fbe_28()).await;
    for (framing, (sim, ep)) in [
        (Framing::Ascii, fbs),
        (Framing::Ascii, fbe),
        (Framing::Binary, m_series().await),
    ] {
        FatekDriver.identify(&ep).await.unwrap();
        FatekDriver.health(&ep).await.unwrap();
        let ranges = [IoRange::new("X0", 36), IoRange::new("Y0", 256)];
        FatekDriver.read_io(&ep, &ranges).await.unwrap();
        let _ = FatekDriver.fingerprint(&ep).await;
        let _ = FatekDriver.capture(&ep, &Progress::silent()).await;
        let seen = sim.device.seen.lock().unwrap();
        assert_eq!(seen.len() as u32, sim.requests());
        for (command, data) in seen.iter() {
            assert!(
                allowed(&points, framing, *command, data),
                "{command:02X} {data:02X?}"
            );
        }
        let status = sim.device.state.lock().unwrap().status;
        assert_eq!(status & 1, 1, "still in RUN");
    }
}
