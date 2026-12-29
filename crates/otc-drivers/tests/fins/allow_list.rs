//! Nothing but the permitted requests may reach the wire.

use otc_drivers::fins::{Command, FinsClient};

use super::*;

/// The allow-list written down a second time, from section 9 of the protocol note.
fn allowed(command: u16, data: &[u8]) -> bool {
    let w = |i: usize| u32::from(data[i]) << 8 | u32::from(data[i + 1]);
    match (command, data.len()) {
        (0x0601, 0) => true,
        (0x0501, 1) => data[0] == 0,
        (0x0620, 1) => data[0] == 1,
        (0x0502, 2) => data[1] > 0 && data[1] <= 25,
        (0x0101, 6) if data[0] == 0xB3 => data[1..] == [0, 90, 0, 0, 10],
        (0x0101, 6) => {
            data[0] == 0xF0 && data[3] == 0 && w(4) > 0 && w(4) <= 64 && w(1) + w(4) <= 1000
        }
        (0x0201, 6) => {
            let size = match w(0) {
                0x8010 | 0x8013 => 512,
                0x8012 => 1280,
                0x8002 => 5184,
                _ => 0,
            };
            w(4) > 0 && w(4) <= 498 && w(2) + w(4) <= size
        }
        (0x0306, 8) => {
            w(0) == 0xFFFF && data[5] % 4 == 0 && w(6) > 0 && w(6) <= 992 && w(6) % 4 == 0
        }
        _ => false,
    }
}

#[tokio::test]
async fn everything_outside_the_allow_list_is_blocked_before_the_wire() {
    let shapes = [
        "",
        "00",
        "01",
        "0000",
        "0019",
        "ffff",
        "ffff02",
        "ffff04",
        "b3005a00000a",
        "b0000000000a",
        "f0000000000a",
        "8010000001f2",
        "ffff0000000003e0",
        "ffff00000000000401020304",
    ]
    .map(bytes);
    for (sim, ep, greeting) in [
        (udp(FinsPlc::cp1l()).await, 0),
        (over_tcp(FinsPlc::cp1l()).await, 1),
    ]
    .map(|((sim, ep), n)| (sim, ep, n))
    {
        let mut c = FinsClient::connect(&ep).await.unwrap();
        for command in 0..=0xFFFFu16 {
            let [main, sub] = command.to_be_bytes();
            for data in shapes.iter().filter(|d| !allowed(command, d)) {
                let r = c.request(Command(main, sub), data).await;
                assert!(
                    matches!(r, Err(DriverError::Blocked(_))),
                    "{command:04X} {data:02X?} {r:?}"
                );
            }
        }
        assert_eq!(sim.requests(), greeting);
        assert_eq!(sim.device.state.lock().unwrap().mode, 4, "still in RUN");
    }
}

#[tokio::test]
async fn permitted_commands_are_blocked_in_any_other_form() {
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    let mut c = FinsClient::connect(&ep).await.unwrap();
    let good = [
        (0x0101, "b3005a00000a"),
        (0x0101, "f00000000040"),
        // The last words where terminals can lie.
        (0x0101, "f003a8000040"),
        (0x0201, "8010000001f2"),
        (0x0306, "ffff0000000003e0"),
        (0x0501, "00"),
        (0x0502, "0019"),
        (0x0601, ""),
        (0x0620, "01"),
    ];
    let mut wrong = Vec::new();
    for (command, data) in good.map(|(c, d)| (c, bytes(d))) {
        assert!(allowed(command, &data));
        // Cut short, too long, and every value of every byte.
        wrong.extend((0..data.len()).map(|n| (command, data[..n].to_vec())));
        wrong.push((command, [&data[..], &[0]].concat()));
        for at in 0..data.len() {
            wrong.extend((0..=255).map(|v| {
                let mut d = data.clone();
                d[at] = v;
                (command, d)
            }));
        }
    }
    wrong.retain(|(command, data)| !allowed(*command, data));
    assert!(wrong.len() > 5000);
    for (command, data) in wrong {
        let [main, sub] = command.to_be_bytes();
        let r = c.request(Command(main, sub), &data).await;
        assert!(
            matches!(r, Err(DriverError::Blocked(_))),
            "{command:04X} {data:02X?} {r:?}"
        );
    }
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn all_functions_together_send_only_permitted_commands() {
    for plc in [
        FinsPlc::cp1l(),
        FinsPlc::cj2m(),
        FinsPlc::cs1g(),
        FinsPlc::nj501(),
    ] {
        let (sim, ep) = udp(plc).await;
        FinsDriver.identify(&ep).await.unwrap();
        FinsDriver.health(&ep).await.unwrap();
        let _ = FinsDriver.fingerprint(&ep).await;
        let _ = FinsDriver.read_io(&ep, &[IoRange::new("0.00", 40)]).await;
        let _ = FinsDriver.capture(&ep, &Progress::silent()).await;
        for (command, data) in sim.device.seen.lock().unwrap().iter() {
            let code = u16::from_be_bytes(*command);
            assert!(allowed(code, data), "{code:04X} {data:02X?}");
        }
        for f in sim.device.frames.lock().unwrap().iter() {
            assert_eq!((f[0], f[3], f[5]), (0x80, 0, 0), "always the connected CPU");
        }
        assert_eq!(sim.device.state.lock().unwrap().mode, 4, "still in RUN");
    }
}
