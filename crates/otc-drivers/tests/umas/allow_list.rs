//! Nothing but the permitted requests may reach the wire.

use super::*;

async fn assert_blocked(c: &mut UmasClient, request: &[u8]) {
    let r = c.request(request).await;
    assert!(
        matches!(r, Err(DriverError::Blocked(_))),
        "{request:02X?} {r:?}"
    );
}

#[tokio::test]
async fn the_whole_range_of_commands_is_blocked() {
    let good = [IDENT, PROJECT, STATUS, CARD];
    for cpu in [ModiconCpu::m340(), ModiconCpu::m580()] {
        let (sim, ep) = plc(cpu).await;
        sim.device.state.lock().unwrap().running = true;
        let mut c = UmasClient::connect(&ep).await.unwrap();
        // Every UMAS function in every session, bare and with data.
        let shapes = [&[][..], &[0], &[1], &[0, 0], &[0xFF, 0x00], &[0; 12]];
        for function in 0..=255u8 {
            for session in 0..=255u8 {
                let some = if session == 0 { shapes.len() } else { 2 };
                for data in &shapes[..some] {
                    let request = [&[0x5A, session, function][..], data].concat();
                    if !good.contains(&&request[..]) {
                        assert_blocked(&mut c, &request).await;
                    }
                }
            }
        }
        // Every other Modbus function, in the shape of a UMAS request and of its own.
        for modbus in (0..=255u8).filter(|f| *f != 0x5A) {
            for data in [
                &[][..],
                &[0, 0x02],
                &[0, 0x04],
                &[0, 0, 0, 1],
                &[0x0E, 1, 0],
            ] {
                assert_blocked(&mut c, &[&[modbus], data].concat()).await;
            }
        }
        assert_blocked(&mut c, &[]).await;
        assert_eq!(sim.requests(), 0);
        // Blocking costs nothing: the connection still works, and the PLC still runs.
        assert!(c.request(STATUS).await.unwrap().is_ok());
        assert_eq!(sim.seen(), [STATUS]);
        let s = sim.device.state.lock().unwrap();
        assert!(s.running && !s.dead && s.reserved_by.is_none());
    }
}

#[tokio::test]
async fn permitted_commands_are_blocked_in_any_other_form() {
    let good = [IDENT, PROJECT, STATUS, CARD];
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    let mut c = UmasClient::connect(&ep).await.unwrap();
    // Lengths that do not fit their field, among them the one of a permitted request.
    let mut wrong: Vec<_> = (65_530..65_545)
        .map(|len| [STATUS, &vec![0; len - STATUS.len()]].concat())
        .collect();
    for request in good {
        wrong.extend((0..request.len()).map(|n| request[..n].to_vec()));
        wrong.extend((0..=255).map(|extra| [request, &[extra]].concat()));
        for at in 0..request.len() {
            wrong.extend((0..=255).map(|value| {
                let mut r = request.to_vec();
                r[at] = value;
                r
            }));
        }
    }
    wrong.retain(|r| !good.contains(&&r[..]));
    assert!(wrong.len() > 4000);
    for request in &wrong {
        assert_blocked(&mut c, request).await;
    }
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn all_functions_together_send_only_permitted_commands() {
    for (cpu, expected) in [(ModiconCpu::m340(), 8), (ModiconCpu::m580(), 3)] {
        let (sim, ep) = plc(cpu).await;
        sim.device.state.lock().unwrap().running = true;
        UmasDriver.identify(&ep).await.unwrap();
        UmasDriver.health(&ep).await.unwrap();
        let _ = UmasDriver.fingerprint(&ep).await;
        let _ = UmasDriver.read_io(&ep, &[IoRange::new("%I0.1.0", 1)]).await;
        let _ = UmasDriver.capture(&ep, &Progress::silent()).await;
        UmasDriver.leave(&ep).await.unwrap();

        let seen = sim.seen();
        assert_eq!(seen.len(), expected);
        for request in seen {
            assert!([IDENT, PROJECT, STATUS, CARD].contains(&&request[..]));
        }
        let s = sim.device.state.lock().unwrap();
        assert!(s.running && !s.dead && s.reserved_by.is_none());
    }
}
