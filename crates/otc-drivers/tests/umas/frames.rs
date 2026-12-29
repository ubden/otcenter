//! The frames of section 4 of docs/protokol/umas.md, byte by byte.

use otc_sim::Wire;

use super::*;

const IDENT_REQUEST: &str = "CC B2 00 00 00 04 00 5A 00 02";
pub const IDENT_ANSWER: &str = "CC B2 00 00 00 39 00 5A 00 FE 06 30 01 07 00 00 00 00 60 02 \
    00 00 04 00 06 01 07 01 00 00 00 00 0D 42 4D 58 20 50 33 34 20 32 30 33 30 32 02 \
    01 01 00 00 00 00 40 00 04 01 00 00 00 00 7C 02";
const INIT_REQUEST: &str = "CC B3 00 00 00 05 00 5A 00 01 00";
const INIT_FREE: &str = "CC B3 00 00 00 11 00 5A 00 FE FD 03 00 06 00 00 32 00 00 00 00 00 00";
/// Made by hand after a description.
const INIT_RESERVED: &str = "CC B3 00 00 00 1B 00 5A 00 FE FD 03 00 06 00 00 32 00 00 00 00 00 \
    0A 45 4E 47 2D 57 4B 53 54 4E 31";
const PROJECT_REQUEST: &str = "CC B5 00 00 00 05 00 5A 00 03 00";
pub const PROJECT_ANSWER: &str = "CC B5 00 00 00 33 00 5A 00 FE 05 08 00 00 2E 00 02 00 00 \
    05 08 00 00 2E 00 02 00 00 03 35 30 0D 0A 05 E1 07 03 35 30 0D 0A 05 E1 07 \
    01 00 00 00 08 50 72 6F 6A 65 63 74 00";
const STATUS_REQUEST: &str = "CC BA 00 00 00 04 00 5A 00 04";
pub const STATUS_ANSWER: &str = "CC BA 00 00 00 46 00 5A 00 FE 02 86 80 06 DE AD BE EF \
    CA FE BA BE 00 00 00 00 CA FE BA BE CA FE BA BE 03 00 00 00 00 00 00 00 00 00 00 00 \
    00 00 00 00 00 00 00 80 00 00 00 00 00 00 00 00 00 00 00 00 01 08 04 00 01 01 00 00 FA 00";
/// Made by hand: the same with the other state.
const STATUS_RUNNING: &str = "CC BA 00 00 00 46 00 5A 00 FE 02 86 80 06 DE AD BE EF \
    CA FE BA BE 00 00 00 00 CA FE BA BE CA FE BA BE 03 00 00 00 00 00 00 00 00 00 00 00 \
    00 00 00 00 00 00 00 80 00 00 00 00 00 00 00 00 00 00 00 00 01 08 04 00 02 01 00 00 FA 00";
const CARD_REQUEST: &str = "CC CD 00 00 00 05 00 5A 00 06 00";
const CARD_ANSWER: &str =
    "CC CD 00 00 00 17 00 5A 00 FE 01 00 01 01 A1 00 0B 42 4D 58 52 4D 53 30 30 38 4D 50 00";
/// Both made by hand.
pub const NO_UMAS: &str = "00 01 00 00 00 03 00 DA 01";
pub const RESERVED: &str = "00 09 00 00 00 0E 00 5A 00 FD 81 80 80 51 12 00 04 00 00 00";

/// A connection of ours counts its transactions from 1; the recording was at CCB2.
pub fn numbered(transaction: u8, frame: &str) -> Vec<u8> {
    let mut f = hex(frame);
    (f[0], f[1]) = (0, transaction);
    f
}

#[tokio::test]
async fn the_driver_sends_and_understands_the_recorded_frames() {
    for (status, state) in [(STATUS_ANSWER, "stopped"), (STATUS_RUNNING, "running")] {
        let script = [
            (IDENT_REQUEST, IDENT_ANSWER),
            (PROJECT_REQUEST, PROJECT_ANSWER),
            (STATUS_REQUEST, status),
            (CARD_REQUEST, CARD_ANSWER),
        ];
        let script: Vec<_> = (1..)
            .zip(script)
            .map(|(n, (q, a))| (numbered(n, q), numbered(n, a)))
            .collect();
        let (peer, ep) = scripted(&script).await;
        let id = UmasDriver.identify(&ep).await.unwrap();
        assert_eq!(id.model.as_deref(), Some("BMX P34 20302"));
        assert_eq!(id.firmware.as_deref(), Some("2.60"));
        assert_eq!(id.name.as_deref(), Some("Project"));
        assert_eq!(id.extra["project_version"], "0.0.1");
        assert_eq!(id.extra["memory_card"], "BMXRMS008MP");
        assert_eq!(id.extra["unverified_state"], state);
        peer.await.unwrap();
    }
}

/// The virtual CPU is held against the same frames, so it cannot just repeat a mistake
/// of the driver.
#[test]
fn the_simulator_answers_like_the_recording() {
    let cpu = ModiconCpu::m340();
    let answers = |request: &str, answer: &str| {
        assert_eq!(cpu.reply(&mut (), &hex(request)), [hex(answer)]);
    };
    answers(IDENT_REQUEST, IDENT_ANSWER);
    answers(INIT_REQUEST, INIT_FREE);
    answers(PROJECT_REQUEST, PROJECT_ANSWER);
    answers(STATUS_REQUEST, STATUS_ANSWER);
    answers(CARD_REQUEST, CARD_ANSWER);
    cpu.state.lock().unwrap().running = true;
    answers(STATUS_REQUEST, STATUS_RUNNING);

    cpu.state.lock().unwrap().reserved_by = Some("ENG-WKSTN1".into());
    answers(INIT_REQUEST, INIT_RESERVED);
    let status = &cpu.reply(&mut (), &hex(STATUS_REQUEST))[0];
    assert_eq!(status[10..13], [0x02, 0x8E, 0x80]);
    answers("00 09 00 00 00 04 00 5A 00 40", RESERVED);
    // 01 is answered, but it has no business in the first version of the driver.
    assert_eq!(cpu.violations.lock().unwrap().len(), 3);
}

/// What a wrong frame would do. If the simulator were too kind, no test could tell.
#[test]
fn the_simulator_obeys_dangerous_requests() {
    let ask = |cpu: &ModiconCpu, pdu: &[u8]| {
        let frame = [&[0, 1, 0, 0, 0, pdu.len() as u8 + 1, 0], pdu].concat();
        cpu.reply(&mut (), &frame).concat()
    };
    let cpu = ModiconCpu::m340();
    for (function, running) in [(0x40, true), (0x41, false), (0x40, true)] {
        assert_eq!(ask(&cpu, &[0x5A, 0, function, 0xFF, 0])[9], 0xFE);
        assert_eq!(cpu.state.lock().unwrap().running, running);
    }
    assert_eq!(ask(&cpu, &[0x5A, 0, 0x10, 0])[9..], [0xFE, 0x50]);
    assert!(cpu.state.lock().unwrap().reserved_by.is_some());
    assert_eq!(ask(&cpu, &[0x03, 0, 0, 0, 1])[7..], [0x83, 0x01]);
    assert_eq!(cpu.violations.lock().unwrap().len(), 5);

    let cpu = ModiconCpu::m580();
    assert!(!ask(&cpu, STATUS).is_empty());
    assert!(ask(&cpu, &[0x5A, 0, 0x20, 1]).is_empty());
    assert!(ask(&cpu, STATUS).is_empty(), "dead until its power is cut");
}
