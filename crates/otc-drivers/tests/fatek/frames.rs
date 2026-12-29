//! Example frames of the protocol note in both directions, against the driver and,
//! separately, against the simulator.

use std::time::Duration;

use otc_drivers::fatek::{FatekClient, Framing};
use otc_sim::Wire;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
    time::timeout,
};

use super::*;
use crate::common::endpoint;

/// Readable form of an ASCII frame without its first and last byte, or binary in hex.
pub fn bytes(frame: &str) -> Vec<u8> {
    if frame.contains(' ') {
        let byte = |b| u8::from_str_radix(b, 16).unwrap();
        frame.split_whitespace().map(byte).collect()
    } else {
        format!("\x02{frame}\x03").into_bytes()
    }
}

/// A peer that expects exact requests, gives fixed answers in pieces of `piece` bytes and
/// wants silence afterwards.
pub async fn scripted(exchanges: &[(&str, &str)], piece: usize) -> (JoinHandle<()>, Endpoint) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let exchanges: Vec<_> = exchanges
        .iter()
        .map(|(q, a)| (bytes(q), bytes(a)))
        .collect();
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        stream.set_nodelay(true).unwrap();
        for (request, answer) in exchanges {
            let mut got = vec![0; request.len()];
            stream.read_exact(&mut got).await.unwrap();
            assert_eq!(got, request);
            for part in answer.chunks(piece) {
                stream.write_all(part).await.unwrap();
                tokio::task::yield_now().await;
            }
        }
        let end = timeout(Duration::from_secs(2), stream.read(&mut [0; 64])).await;
        assert_eq!(end.expect("connection is still open").unwrap_or(0), 0);
    });
    (peer, ep)
}

const STATUS: (&str, &str) = ("0140C7", "0140029000022");
const REGISTERS: (&str, &str) = (
    "014807R04049R04136R04137R04138R04139R04157R0416776",
    "01480000000320041002DC001004301027D",
);
const STOP_RELAYS: (&str, &str) = ("014402M191247", "01440005B");
const M_STATUS: (&str, &str) = (
    "51 10 00 02 01 40 A1 84 55 AA",
    "52 10 00 06 01 40 00 01 00 00 77 D5 55 AA",
);
const M_REGISTERS: (&str, &str) = (
    "51 10 00 06 01 46 0D 52 8A 20 6B D0 55 AA",
    "52 10 00 1D 01 46 00 00 00 40 01 00 00 00 01 00 01 02 03 01 05 00 00 00 00 00 00 \
     00 03 00 09 00 02 E3 D1 55 AA",
);

/// The FBs-20MC of the manual: the first 28 status bytes are printed, the rest is reserved.
fn detail() -> (&'static str, String) {
    let printed = "0153021010240800001000100006400640\
        7D203E800001F88100001000100";
    ("0153CB", format!("{printed}{}8A", "0".repeat(72)))
}

#[test]
fn the_readable_form_stands_for_the_printed_bytes() {
    assert_eq!(bytes(STATUS.0), bytes("02 30 31 34 30 43 37 03"));
    let answer = "02 30 31 34 30 30 32 39 30 30 30 30 32 32 03";
    assert_eq!(bytes(STATUS.1), bytes(answer));
}

#[tokio::test]
async fn documented_exchanges_of_an_fbs() {
    let detail = detail();
    let detail = (detail.0, detail.1.as_str());
    for piece in [1, 4, 4096] {
        let (peer, ep) = scripted(&[STATUS, detail, REGISTERS, STOP_RELAYS], piece).await;
        let h = FatekDriver.health(&ep).await.unwrap();
        assert_eq!((h.condition, h.mode), (Condition::Ok, RunMode::Run));
        // The memory pack is in use and an ID is set, as the manual says of its example.
        let codes: Vec<_> = h.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, ["STATUS1 bit 3", "STATUS1 bit 5"]);
        let times: Vec<_> = h.metrics.iter().map(|m| m.value).collect();
        assert_eq!(times, [50.0, 45.0, 65.0]);
        peer.await.unwrap();

        let (peer, ep) = scripted(&[detail, REGISTERS], piece).await;
        let ep = ep.with_option("series", "fbs");
        let id = FatekDriver.identify(&ep).await.unwrap();
        assert_eq!(id.model.as_deref(), Some("FBs-20MC"));
        assert_eq!(id.firmware.as_deref(), Some("V4.0x"));
        assert_eq!(id.extra["program_memory_words"], "32768");
        peer.await.unwrap();
    }
}

#[tokio::test]
async fn documented_exchanges_of_the_m_series() {
    for piece in [1, 5, 4096] {
        let (peer, ep) = scripted(&[M_STATUS, M_REGISTERS], piece).await;
        let ep = ep.with_option("series", "m");
        let h = FatekDriver.health(&ep).await.unwrap();
        assert_eq!((h.condition, h.mode), (Condition::Ok, RunMode::Run));
        assert_eq!(h.diagnostics, []);
        assert_eq!(h.metrics[0].value, 3.0);
        peer.await.unwrap();
    }
}

/// X50 to X55 with 51, 53 and 54 on, the example of both manuals. X50 is 32 in hex on the
/// wire of the M series, which shows that the numbers are decimal.
#[tokio::test]
async fn documented_inputs() {
    for (series, request, answer) in [
        ("", "014406X00504E", "014400101101E"),
        (
            "m",
            "51 10 00 06 01 44 06 58 00 32 D7 5B 55 AA",
            "52 10 00 09 01 44 00 00 01 00 01 01 00 B3 08 55 AA",
        ),
    ] {
        let (peer, ep) = scripted(&[(request, answer)], 3).await;
        let ep = ep.with_option("series", series);
        let ranges = [IoRange::new("X50", 6)];
        let points = FatekDriver.read_io(&ep, &ranges).await.unwrap().points;
        let on = points.iter().filter(|p| p.value == Some(1.0));
        let on: Vec<_> = on.map(|p| p.address.as_str()).collect();
        assert_eq!(on, ["X51", "X53", "X54"]);
        peer.await.unwrap();
    }
}

#[test]
fn the_simulator_gives_the_documented_answers() {
    let fbs = FatekPlc::fbs_20mc();
    let answers = |plc: &FatekPlc, exchange: (&str, &str)| {
        let answer = plc.reply(&mut (), &bytes(exchange.0));
        assert_eq!(answer, [bytes(exchange.1)], "{}", exchange.0);
    };
    answers(&fbs, REGISTERS);
    answers(&fbs, STOP_RELAYS);
    {
        let mut s = fbs.state.lock().unwrap();
        s.status = 0x21;
        s.r[12..15].copy_from_slice(&[0x10A5, 0x7FC4, 0x0001]);
        (s.x[51], s.x[53], s.x[54]) = (true, true, true);
    }
    let detail = detail();
    answers(&fbs, (detail.0, detail.1.as_str()));
    answers(&fbs, ("014603R0001275", "0146010A57FC4000189"));
    answers(&fbs, ("014406X00504E", "014400101101E"));
    answers(&fbs, ("014EABCDEFGB8", "014EABCDEFGB8"));
    fbs.state.lock().unwrap().status = 0x29;
    answers(&fbs, STATUS);
    // An address behind the last register.
    answers(&fbs, ("014601R0999994", "0146A0E"));

    let m = FatekPlc::m_series();
    answers(&m, M_STATUS);
    answers(&m, M_REGISTERS);
    let zeros = "00 ".repeat(15);
    let outputs = format!("52 10 00 12 01 44 00 {zeros}BB 89 55 AA");
    answers(&m, ("51 10 00 06 01 44 0F 59 00 00 04 D2 55 AA", &outputs));
    // Seven registers from R35360, of an idle CPU without version and model.
    for number in 35364..=35366 {
        m.set_register(number, 0);
    }
    m.set_register(35364, 1);
    answers(
        &m,
        (
            "51 10 00 06 01 46 07 52 8A 20 68 08 55 AA",
            "52 10 00 11 01 46 00 00 00 40 01 00 00 00 01 00 01 00 00 00 00 BA 1C 55 AA",
        ),
    );
    m.state.lock().unwrap().refusals.push((0x46, 0xA));
    answers(&m, (M_REGISTERS.0, "52 10 00 03 01 46 0A C7 E3 55 AA"));
}

#[test]
fn the_simulator_is_strict_about_requests() {
    let fbs = FatekPlc::fbs_20mc();
    // Wrong checksum, lower-case checksum, broadcast, another station, the other protocol.
    for silent in ["0140C8", "0140c7", "0040C6", "0240C8", M_STATUS.0] {
        assert!(fbs.reply(&mut (), &bytes(silent)).is_empty(), "{silent}");
    }
    // Data after command 40, too few digits, a letter as digit, 65 registers, R after 44.
    for (request, code) in [
        ("0140 ", '4'),
        ("014406X050", '4'),
        ("014406X005A", '4'),
        ("014641R00012", '2'),
        ("014401R00012", '4'),
        ("0141", '4'),
        ("014501Y00001", '4'),
    ] {
        let frame = format!("\x02{request}");
        let sum = frame.bytes().fold(0u8, u8::wrapping_add);
        let answer = fbs.reply(&mut (), format!("{frame}{sum:02X}\x03").as_bytes());
        assert_eq!(answer[0][5], code as u8, "{request}");
    }
}

#[tokio::test]
async fn a_station_is_written_in_hexadecimal() {
    // 26 is 1A; only the ASCII protocol shows the difference.
    let (peer, ep) = scripted(&[("1A40D8", "1A40001000029")], 64).await;
    let ep = ep.with_option("station", "26");
    let mut c = FatekClient::connect(&ep, Framing::Ascii).await.unwrap();
    assert_eq!(c.status().await, Ok(1));
    drop(c);
    peer.await.unwrap();
}
