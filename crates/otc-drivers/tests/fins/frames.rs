//! Example frames of the protocol note, byte by byte in both directions.

use super::*;

const HEAD: &str = "80000200000000630010";
const BACK: &str = "c0000200630000c80010";

/// Feeds a documented request to the simulator and expects the documented answer.
fn documented(plc: &FinsPlc, session: &mut FinsSession, request: &str, answer: &str) {
    assert_eq!(
        plc.reply(session, &bytes(request)),
        [bytes(answer)],
        "{request}"
    );
}

/// Requests the driver has sent, with the client node and sequence number of the note.
fn sent(sim: &Sim<FinsPlc>) -> Vec<Vec<u8>> {
    let mut frames = std::mem::take(&mut *sim.device.frames.lock().unwrap());
    for f in &mut frames {
        (f[7], f[9]) = (0x63, 0x10);
    }
    frames
}

#[tokio::test]
async fn the_recorded_identity_of_a_cp1l() {
    let plc = FinsPlc::cp1l();
    documented(
        &plc,
        &mut FinsSession::default(),
        "800002000000006300ef050100",
        "c0000200630000c800ef050100004350314c2d454c323044522d440000002020202030312e3030000000000030312e3036000000000000000000000000000000000000000000000000010000000000000000000000000000000000010003000a172a1008000000000000",
    );
    let mut session = FinsSession::default();
    for (request, answer) in [
        (
            "46494e530000000c000000000000000000000000",
            "46494e53000000100000000100000000000000fb000000c8",
        ),
        (
            "46494e5300000015000000020000000080000200c8000000ef05050100",
            "46494e53000000720000000200000000c0000200fbef00c80005050100004350314c2d454c323044522d440000002020202030312e3030000000000030312e3036000000000000000000000000000000000000000000000000010000000000000000000000000000000000010003000a172a1008000000000000",
        ),
    ] {
        documented(&plc, &mut session, request, answer);
    }

    for (sim, ep) in [udp(FinsPlc::cp1l()).await, over_tcp(FinsPlc::cp1l()).await] {
        let id = FinsDriver.identify(&ep).await.unwrap();
        assert_eq!(id.vendor.as_deref(), Some("Omron"));
        assert_eq!(id.model.as_deref(), Some("CP1L-EL20DR-D"));
        assert_eq!(id.order_code, id.model);
        assert_eq!(id.firmware.as_deref(), Some("01.00"));
        assert_eq!(id.extra["internal_version_2"], "01.06");
        assert_eq!((id.serial, id.hardware, id.name), (None, None, None));
        assert_eq!(sim.device.seen.lock().unwrap().len(), 1);
    }
    let (sim, ep) = udp(FinsPlc::cp1l()).await;
    FinsDriver.identify(&ep).await.unwrap();
    assert_eq!(sent(&sim), [bytes(&format!("{HEAD}050100"))]);
}

#[tokio::test]
async fn documented_status_frames() {
    let plc = FinsPlc::cp1l();
    {
        let mut s = plc.state.lock().unwrap();
        (s.non_fatal, s.error_code) = (0x0010, 0x00F7);
    }
    let (status, times) = (
        "06010040050400000010000000f720202020202020202020202020202020",
        "062000400000028a000002bc00000258",
    );
    let session = &mut FinsSession::default();
    documented(
        &plc,
        session,
        &format!("{HEAD}0601"),
        &format!("{BACK}{status}"),
    );
    documented(
        &plc,
        session,
        &format!("{HEAD}062001"),
        &format!("{BACK}{times}"),
    );

    let (sim, ep) = udp(plc).await;
    sim.device.frames.lock().unwrap().clear();
    let h = FinsDriver.health(&ep).await.unwrap();
    assert_eq!((h.condition, h.mode), (Condition::Warning, RunMode::Run));
    assert_eq!(h.diagnostics.len(), 1);
    assert_eq!(h.diagnostics[0].code, "00F7");
    assert_eq!(h.diagnostics[0].text.en, "Battery low or missing");
    let times: Vec<f64> = h.metrics.iter().map(|m| m.value).collect();
    assert_eq!(times, [65.0, 70.0, 60.0]);
    let expected = ["050100", "0601", "062001"].map(|c| bytes(&format!("{HEAD}{c}")));
    assert_eq!(sent(&sim), expected);
}

#[tokio::test]
async fn documented_program_frames() {
    let mut plc = FinsPlc::cj2m();
    plc.program_size = 1;
    {
        let mut s = plc.state.lock().unwrap();
        s.program = (1..=12).collect();
        s.parameters.insert(0x8010, vec![0; 512]);
        s.changes = [0x0530, 0x2914, 0x2612, 2, 0x0015, 0x0109, 0x2612, 2, 0, 1];
    }
    let session = &mut FinsSession::default();
    for (request, answer) in [
        (
            "0101b3005a00000a",
            "010100000530291426120002001501092612000200000001",
        ),
        (
            "05020002",
            "050200008200434a324d2d43505533322020202020202020202010434a324d2d454950323120202020202020202020",
        ),
        ("0201801001fc0004", "02010000801001fc80040000000000000000"),
        ("0306ffff0000000003e0", "03062002"),
    ] {
        documented(
            &plc,
            session,
            &format!("{HEAD}{request}"),
            &format!("{BACK}{answer}"),
        );
    }
    plc.state.lock().unwrap().changes[9] = 0;
    for (request, answer) in [
        (
            "0306ffff000000000008",
            "03060000ffff0000000000080102030405060708",
        ),
        ("0306ffff000000080008", "03060000ffff000000088004090a0b0c"),
    ] {
        documented(
            &plc,
            session,
            &format!("{HEAD}{request}"),
            &format!("{BACK}{answer}"),
        );
    }

    let (sim, ep) = udp(plc).await;
    sim.device.frames.lock().unwrap().clear();
    let capture = FinsDriver.capture(&ep, &Progress::silent()).await.unwrap();
    assert_eq!(capture.artifacts[0].bytes, (1..=12).collect::<Vec<u8>>());
    let frames = sent(&sim);
    let dates = bytes(&format!("{HEAD}0101b3005a00000a"));
    assert_eq!(frames[1], bytes(&format!("{HEAD}05020019")));
    assert_eq!(frames[2], dates);
    assert_eq!(frames[3], bytes(&format!("{HEAD}0306ffff0000000003e0")));
    assert_eq!(frames[4], bytes(&format!("{HEAD}02018010000001f2")));
    assert_eq!(frames[5], bytes(&format!("{HEAD}0201801001f2000e")));
    assert_eq!(frames.last(), Some(&dates));
}

#[tokio::test]
async fn the_example_frame_for_inputs() {
    let plc = FinsPlc::cp1l();
    plc.set_input(0, 0, true, false);
    plc.set_input(0, 11, true, true);
    documented(
        &plc,
        &mut FinsSession::default(),
        &format!("{HEAD}0101f00000000001"),
        &format!("{BACK}0101000008000801"),
    );
}

/// Shows that the danger is real: the simulator starts on a frame without its data.
#[test]
fn a_run_frame_that_is_cut_short_would_start_the_machine() {
    for (plc, end, mode) in [(FinsPlc::cj2m(), [0, 0], 2), (FinsPlc::nj501(), [4, 1], 4)] {
        plc.state.lock().unwrap().mode = 0;
        let frame = [&bytes(HEAD)[..], &[4, 1]].concat();
        let answer = plc.reply(&mut FinsSession::default(), &frame);
        assert_eq!(answer[0][12..], end);
        assert_eq!(plc.state.lock().unwrap().mode, mode);
    }
}
