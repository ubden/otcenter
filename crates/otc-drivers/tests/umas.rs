/// Only permitted requests leave.
#[path = "umas/allow_list.rs"]
mod allow_list;
mod common;
/// The recorded frames.
#[path = "umas/frames.rs"]
mod frames;
/// Refusals, silence and answers that do not belong here.
#[path = "umas/trouble.rs"]
mod trouble;

use std::ops::Deref;

use common::{endpoint, tcp};
use otc_core::*;
use otc_drivers::umas::{UmasClient, UmasDriver};
use otc_sim::{Behavior, Sim, umas::ModiconCpu};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

const IDENT: &[u8] = &[0x5A, 0, 0x02];
const PROJECT: &[u8] = &[0x5A, 0, 0x03, 0];
const STATUS: &[u8] = &[0x5A, 0, 0x04];
const CARD: &[u8] = &[0x5A, 0, 0x06, 0];

/// A virtual CPU that fails the test if it ever got a request it must not get.
struct Plc(Sim<ModiconCpu>);

impl Deref for Plc {
    type Target = Sim<ModiconCpu>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Drop for Plc {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert_eq!(*self.device.violations.lock().unwrap(), [""; 0]);
        }
    }
}

impl Plc {
    fn seen(&self) -> Vec<Vec<u8>> {
        std::mem::take(&mut *self.device.seen.lock().unwrap())
    }
}

async fn plc(cpu: ModiconCpu) -> (Plc, Endpoint) {
    let (sim, ep) = tcp(cpu).await;
    (Plc(sim), ep)
}

fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect()
}

/// A peer that expects exact requests, gives fixed answers and wants silence afterwards.
async fn scripted(exchanges: &[(Vec<u8>, Vec<u8>)]) -> (JoinHandle<()>, Endpoint) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let exchanges = exchanges.to_vec();
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        for (request, answer) in exchanges {
            let mut got = vec![0; request.len()];
            stream.read_exact(&mut got).await.unwrap();
            assert_eq!(got, request);
            stream.write_all(&answer).await.unwrap();
        }
        assert_eq!(stream.read(&mut [0; 64]).await.unwrap_or(0), 0);
    });
    (peer, ep)
}

/// The names of the parts that differ.
fn moved(a: &Fingerprint, b: &Fingerprint) -> Vec<String> {
    assert!(a.parts.keys().eq(b.parts.keys()));
    let differs = a.parts.iter().filter(|(k, v)| b.parts[*k] != **v);
    differs.map(|(k, _)| k.clone()).collect()
}

#[tokio::test]
async fn an_m340_is_identified() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Schneider Electric"));
    assert_eq!(id.model.as_deref(), Some("BMX P34 20302"));
    assert_eq!(id.order_code.as_deref(), Some("BMXP3420302"));
    assert_eq!(id.firmware.as_deref(), Some("2.60"));
    assert_eq!(id.name.as_deref(), Some("Project"));
    // UMAS gives neither, and what looks like it is not certain.
    assert_eq!((id.serial, id.hardware), (None, None));
    let extra: Vec<_> = id.extra.iter().map(|(k, v)| (&k[..], &v[..])).collect();
    // Everything behind the header, the session and the result.
    let status = &frames::STATUS_ANSWER[30..];
    assert_eq!(
        extra,
        [
            ("memory_card", "BMXRMS008MP"),
            ("project_version", "0.0.1"),
            ("umas_02_bytes_12_19", "04 00 06 01 07 01 00 00"),
            ("umas_04", status),
        ]
    );
    assert_eq!(sim.seen(), [IDENT, PROJECT, STATUS, CARD]);

    let mut cpu = ModiconCpu::m340();
    (cpu.name, cpu.firmware) = ("BMX P34 2020".into(), 0x0310);
    let (_sim, ep) = plc(cpu).await;
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!(id.order_code.as_deref(), Some("BMXP342020"));
    assert_eq!(id.firmware.as_deref(), Some("3.10"));
}

#[tokio::test]
async fn no_mode_is_claimed_whatever_the_status_says() {
    for cpu in [ModiconCpu::m340(), ModiconCpu::m580()] {
        let (sim, ep) = plc(cpu).await;
        for running in [false, true] {
            sim.device.state.lock().unwrap().running = running;
            let h = UmasDriver.health(&ep).await.unwrap();
            assert_eq!(
                (h.mode, h.condition),
                (RunMode::Unknown, Condition::Reachable)
            );
            assert!(h.diagnostics.is_empty() && h.metrics.is_empty());
            assert_eq!(sim.seen(), [STATUS], "one small request");
        }
    }
    // The identity keeps the bytes for a field test, but no word that looks like a fact.
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    let stopped = UmasDriver.identify(&ep).await.unwrap();
    sim.device.state.lock().unwrap().running = true;
    let running = UmasDriver.identify(&ep).await.unwrap();
    assert_ne!(running.extra["umas_04"], stopped.extra["umas_04"]);
    for id in [stopped, running] {
        let text = format!("{id:?}").to_lowercase();
        assert!(!text.contains("run") && !text.contains("stop"), "{text}");
    }
}

/// The answer the simulator gives for an M580 has the layout of an M340, as open source
/// programs assume. Nobody has confirmed that, so nothing is read out of it.
#[tokio::test]
async fn an_m580_and_a_premium_keep_their_raw_answer() {
    let (sim, ep) = plc(ModiconCpu::m580()).await;
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!(id.vendor.as_deref(), Some("Schneider Electric"));
    assert_eq!(
        (&id.model, &id.order_code, &id.firmware),
        (&None, &None, &None)
    );
    assert_eq!(id.extra.len(), 1);
    assert!(id.extra["umas_02"].starts_with("06 30 01 07"));
    assert!(id.extra["umas_02"].contains("42 4D 45 20 50 35 38"));
    assert_eq!(
        sim.seen(),
        [IDENT],
        "an M580 is asked for no more than needed"
    );
    let e = UmasDriver.fingerprint(&ep).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Unsupported);
    assert_eq!(sim.seen(), [IDENT]);

    // An invented answer in which the known offsets mean nothing.
    let premium = [&[0x5A, 0, 0xFE, 9, 9][..], b"TSX P57 2634M"].concat();
    sim.device.answer_once(0x02, &premium);
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!((id.model, id.firmware), (None, None));
    assert_eq!(
        id.extra["umas_02"],
        "09 09 54 53 58 20 50 35 37 20 32 36 33 34 4D"
    );

    for other in [&b"\x5A\0\xFE\x01\x02TM221CE24T"[..], b"\x5A\0\xFE"] {
        sim.device.answer_once(0x02, other);
        let e = UmasDriver.identify(&ep).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unsupported, "{e}");
    }
}

/// An M340 whose answer has grown by a field is not read with the old layout.
#[tokio::test]
async fn a_layout_that_does_not_fit_is_not_interpreted() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    let answer = |body: &[u8]| [&[0x5A, 0, 0xFE], body].concat();
    let longer = [&hex(frames::IDENT_ANSWER)[7..], &[0]].concat();
    sim.device.answer_once(0x02, &longer);
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!((&id.model, id.extra.len()), (&None, 1));

    let status = &hex(frames::STATUS_ANSWER)[10..];
    let project = &hex(frames::PROJECT_ANSWER)[10..];
    sim.device
        .answer_once(0x03, &answer(&[project, &[0]].concat()));
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("BMX P34 20302"));
    assert_eq!(id.name, None);
    assert!(
        id.extra["umas_03"].contains("05 08 00 00 2E"),
        "the bytes are kept"
    );

    // Fewer blocks than announced, and fewer than the comparison needs.
    for (body, kind) in [
        (&status[..20], ErrorKind::Protocol),
        (
            &[&[2, 0x86, 0x80, 4], &status[4..]].concat(),
            ErrorKind::Unsupported,
        ),
        (
            &[&[2, 0x86, 0x80, 255], &status[4..]].concat(),
            ErrorKind::Protocol,
        ),
        (&[], ErrorKind::Protocol),
    ] {
        sim.device.answer_once(0x04, &answer(body));
        assert_eq!(UmasDriver.fingerprint(&ep).await.unwrap_err().kind(), kind);
    }
    sim.device.answer_once(0x03, &answer(&project[..30]));
    assert!(UmasDriver.fingerprint(&ep).await.is_err());
}

#[tokio::test]
async fn an_empty_card_slot_is_not_a_fault() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    sim.device.state.lock().unwrap().card = None;
    let id = UmasDriver.identify(&ep).await.unwrap();
    assert_eq!(id.model.as_deref(), Some("BMX P34 20302"));
    assert!(!id.extra.contains_key("memory_card"));
    // The other two ways an empty slot may look, and a length that lies.
    for answer in [
        "5A 00 FE 01 00",
        "5A 00 FD",
        "5A 00 FE 01 00 01 01 A1 00 0B 42",
    ] {
        sim.device.answer_once(0x06, &hex(answer));
        let id = UmasDriver.identify(&ep).await.unwrap();
        assert!(!id.extra.contains_key("memory_card"), "{answer}");
    }
}

#[tokio::test]
async fn the_fingerprint_moves_with_the_project() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    let first = UmasDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(first.confidence, Confidence::Hint);
    assert_eq!(first.method, "umas-status-blocks+project-info");
    let names: Vec<_> = first.parts.keys().collect();
    assert_eq!(
        names,
        [
            "block3",
            "block4",
            "project_name",
            "project_stamp1",
            "project_stamp2",
            "project_version"
        ]
    );
    assert_eq!(first.parts["block3"], "BEBAFECA");
    assert_eq!(first.parts["project_stamp2"], "2017-05-10 13:48:53");
    assert_eq!(sim.seen(), [IDENT, STATUS, PROJECT]);
    assert_eq!(UmasDriver.fingerprint(&ep).await.unwrap(), first);

    // Starting the PLC or putting it under reservation is no change of the program.
    {
        let mut s = sim.device.state.lock().unwrap();
        (s.running, s.reserved_by) = (true, Some("ENG-WKSTN1".into()));
    }
    assert_eq!(UmasDriver.fingerprint(&ep).await.unwrap(), first);

    // The other blocks may move while the program runs, for all that is known. The server
    // compares the parts too, so nothing at all may differ.
    for number in [0, 1, 2, 5] {
        sim.device.edit_block(number, 0x1234_5678);
    }
    assert_eq!(UmasDriver.fingerprint(&ep).await.unwrap(), first);
    for name in ["block3", "block4"] {
        let number = usize::from(name.as_bytes()[5] - b'0');
        sim.device.edit_block(number, 0x1234_5678);
        let now = UmasDriver.fingerprint(&ep).await.unwrap();
        assert_eq!(moved(&first, &now), [name]);
        assert_eq!(now.parts[name], "12345678");
        assert_ne!(now.value, first.value);
        sim.device.edit_block(number, 0xBEBA_FECA);
    }
    assert_eq!(UmasDriver.fingerprint(&ep).await.unwrap(), first);

    // Which of the two dates is that of the last change is not certain, so both count.
    sim.device.state.lock().unwrap().stamps[0][1] += 1;
    let now = UmasDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(moved(&first, &now), ["project_stamp1"]);
    assert_ne!(now.value, first.value);
    sim.device.state.lock().unwrap().stamps[0][1] -= 1;

    sim.device.save_project();
    let now = UmasDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(moved(&first, &now), ["project_stamp2", "project_version"]);
    assert_ne!(now.value, first.value);

    let before = now;
    sim.device.state.lock().unwrap().project = "Tank farm".into();
    let now = UmasDriver.fingerprint(&ep).await.unwrap();
    assert_eq!(moved(&before, &now), ["project_name"]);
    assert_ne!(now.value, before.value);
}

#[tokio::test]
async fn terminals_and_the_program_are_out_of_reach() {
    let (sim, ep) = plc(ModiconCpu::m340()).await;
    let ranges = [IoRange::new("%I0.1.0", 16)];
    let io = UmasDriver.read_io(&ep, &ranges).await.unwrap_err();
    let program = UmasDriver.capture(&ep, &Progress::silent()).await;
    for e in [io, program.unwrap_err()] {
        assert_eq!(e.kind(), ErrorKind::Unsupported);
    }
    assert_eq!(sim.requests(), 0);

    let info = UmasDriver.info();
    let listed: Vec<_> = info.capabilities.iter().map(|c| c.function).collect();
    assert_eq!(
        listed,
        [Function::Identify, Function::Health, Function::Fingerprint]
    );
    for c in &info.capabilities {
        // No simulator can vouch for an M580, which the first two functions also serve.
        let m340_only = c.function == Function::Fingerprint;
        assert_eq!(c.evidence == Evidence::Simulated, m340_only);
        assert!(!c.note.tr.is_empty() && !c.note.en.is_empty());
    }
}
