//! The example frames of `docs/protokol/ethernet-ip.md`, section 4, byte by byte. 1a to
//! 3b are recordings of real traffic, the others were worked out by hand for the note.

use std::sync::atomic::Ordering;

use super::*;

const LIST_REPLY: &str = "63004500000000000000000000000000000000000000000001000c003f0001000002af12
    0aa10103000000000000000001000e0095001b0b30005e331ec01d313736392d4c323445522d514231422f41
    204c4f4749583533323445 5203";

/// Header with the session of the recording and the 16 bytes in front of a message.
fn request(message: &str) -> Vec<u8> {
    framed(5, &bytes(message))
}

fn framed(timeout: u8, message: &[u8]) -> Vec<u8> {
    let len = message.len() as u8;
    let mut out = vec![0x6F, 0, len + 16, 0, 1, 0x1E, 2, 0x11];
    out.resize(28, 0);
    out.extend([timeout, 0, 2, 0, 0, 0, 0, 0, 0xB2, 0, len, 0]);
    out.extend(message);
    out
}

const IDENTITY: &str = "5202200624010a05060001022001240101000100";
const STATE: &str = "0e03200124013008";
const TAG_CHANGES: &str = "5202200624010a051400030320ac2500010005000100020003000400 0a0001000100";
const TAG: &str = "5202200624010a0510004c0691094f54435f4175646974000200 01000100";
const DIAGNOSIS: &str = "4b02206724010709100910197106000100 03";
const SLC_STATUS: &str = "4b0220672401070910091019710f000200a220028400 00";
const CHECKSUM: &str = "4b0220672401070910091019710f0003000100000100060239 02";

fn converse(plc: &EnipDevice, frame: &[u8]) -> Vec<u8> {
    let mut session = EnipSession::default();
    let register = bytes("65000400000000000000000000000000000000000000000001000000");
    // The device gives out the number that the example uses.
    let number = u32::from_le_bytes(frame[4..8].try_into().unwrap());
    plc.sessions.store(number, Ordering::Relaxed);
    let mut opened = register.clone();
    opened[4..8].copy_from_slice(&frame[4..8]);
    assert_eq!(plc.reply(&mut session, &register), [opened]);
    plc.reply(&mut session, frame).remove(0)
}

#[test]
fn the_simulator_answers_the_recorded_requests() {
    let plc = EnipDevice::compactlogix();
    let mut list = vec![0x63];
    list.resize(24, 0);
    let reply = plc.reply(&mut EnipSession::default(), &list);
    assert_eq!(reply, [bytes(LIST_REPLY)]);

    // An SLC 5/05, asked by the software of the manufacturer.
    let slc = EnipDevice::slc();
    let ask = "6f00160000010200000000000000000100060036000000000000000000000200000000 00b20006
        00010220012401";
    let answer = "6f003b0000010200000000000000000100060036000000000000000000000200000000 00b200
        2b008100000001000e0013000106600000321dbc18313734372d4c35353120412f46202d2044432032
        2e313920";
    assert_eq!(converse(&slc, &bytes(ask)), bytes(answer));
}

#[test]
fn the_simulator_answers_the_worked_out_requests() {
    let compact = EnipDevice::compactlogix();
    compact.set_status(0x3160);
    let locked = EnipDevice::compactlogix();
    locked.state.lock().unwrap().locked = true;
    let slc = EnipDevice::slc();
    slc.legacy(|p| p.status()[5] = 0x0800);
    let refusing = EnipDevice::slc();
    refusing.legacy(|p| p.refusal = Some((0xF0, 0x0B)));
    for (plc, ask, answer) in [
        (
            &compact,
            IDENTITY,
            "8100000001000e0095001b0b60315e331ec01d313736392d4c323445522d514231422f41204c4f47
             495835333234 4552",
        ),
        (&EnipDevice::micro850(), STATE, "8e00000003"),
        (
            &compact,
            TAG_CHANGES,
            "8300000005000100000005000200000001000300000003b280c50400000003b280c50a000000f8de
             47b8",
        ),
        (&locked, TAG_CHANGES, "83001000"),
        (&audited(), TAG, "cc000000c4001122334455667708"),
        (
            &EnipDevice::slc(),
            DIAGNOSIS,
            "cb000000070910091019714600010000ee344902352f3033202020202020200000060034 1210fc",
        ),
        (
            &slc,
            SLC_STATUS,
            "cb000000070910091019714f0002000000060000000000000000080000000000000000000000000000000000000000",
        ),
        (&refusing, SLC_STATUS, "cb000000070910091019714ff002000b"),
        (
            &EnipDevice::plc5(),
            CHECKSUM,
            "cb000000070910091019714f0003003412",
        ),
    ] {
        assert_eq!(
            converse(plc, &request(ask)),
            framed(0, &bytes(answer)),
            "{ask}"
        );
    }
}

/// What the driver has sent, without the context that it counts up.
async fn sent(sim: &Sim<EnipDevice>) -> Vec<Vec<u8>> {
    released(sim).await;
    let mut frames = sim.device.frames.lock().unwrap().clone();
    for f in &mut frames {
        f[12..20].fill(0);
    }
    frames
}

#[tokio::test]
async fn the_driver_sends_the_documented_requests() {
    let list = [&[0x63][..], &[0; 23]].concat();
    let register = bytes("65000400000000000000000000000000000000000000000001000000");
    let unregister = bytes("66000000011e021100000000000000000000000000000000");
    let whole = |messages: &[&str]| {
        let mut all = vec![list.clone(), register.clone()];
        all.extend(messages.iter().map(|m| request(m)));
        all.push(unregister.clone());
        all
    };

    let (sim, ep) = tcp(audited()).await;
    let ep = ep.with_option("change_value", "OTC_Audit");
    EnipDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(
        sim.device.frames.lock().unwrap()[0],
        list,
        "context included"
    );
    assert_eq!(sent(&sim).await, whole(&[IDENTITY, TAG_CHANGES, TAG]));

    let (sim, ep) = tcp(EnipDevice::micro850()).await;
    EnipDriver.health(&ep).await.unwrap();
    assert_eq!(sent(&sim).await, whole(&["010220012401", STATE]));

    let (sim, ep) = tcp(EnipDevice::slc()).await;
    EnipDriver.health(&ep).await.unwrap();
    assert_eq!(sent(&sim).await, whole(&[DIAGNOSIS, SLC_STATUS]));

    let (sim, ep) = tcp(EnipDevice::plc5()).await;
    EnipDriver.fingerprint(&ep).await.unwrap();
    let first_words = "4b0220672401070910091019710f00020001 00000f00060200 1e";
    assert_eq!(sent(&sim).await, whole(&[DIAGNOSIS, first_words, CHECKSUM]));
}

#[test]
fn the_recorded_identity_is_understood() {
    let device = CipIdentity::listed(&bytes(LIST_REPLY)[24..]).unwrap();
    assert_eq!(device.family(), Family::Logix);
    assert_eq!(device.status, 0x0030);
    let id = device.identity();
    assert_eq!(id.serial.as_deref(), Some("C01E335E"));
    assert_eq!(id.firmware.as_deref(), Some("27.11"));
}
