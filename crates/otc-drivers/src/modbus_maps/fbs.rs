//! FATEK FBs with an Ethernet board as a Modbus server.

use otc_core::Severity::{Fault, Info};
use otc_core::{Endpoint, Identity, RunMode};

use super::{
    Checked, Trouble,
    permit::Block,
    profile::Profile,
    state::{Bit, State, Words, optional, values},
    wire::{MapClient, introduce},
};

/// Holds A55A when the user has given the PLC another map of addresses.
const MAP: Block = Block::registers(3968, 1);
const MODEL: Block = Block::registers(4167, 1);
/// Station number in the low byte.
const STATION: Block = Block::registers(4055, 1);
const STATUS: Block = Block::registers(4139, 1);
const STOP_CAUSE: Block = Block::registers(4049, 1);
/// Previous, longest and shortest.
const SCAN: Block = Block::registers(4136, 3);
pub const BLOCKS: [Block; 6] = [MAP, MODEL, STATION, STATUS, STOP_CAUSE, SCAN];

const OWN_MAP: u16 = 0xA55A;
const EMERGENCY_STOP: u16 = 1 << 7;

const CHECKSUM: Words = ("Program sağlaması bozuk", "Program checksum error");
const WATCHDOG: Words = (
    "Bekçi zamanlayıcının (watchdog) süresi aşıldı",
    "Watchdog timeout",
);
const STACK: Words = ("Sistem yığını hatası", "System stack error");
const IMMEDIATE: Words = (
    "Anında G/Ç CPU sınırının dışında",
    "Immediate I/O over the CPU limit",
);
const NOT_OFFERED: Words = (
    "Programda bu CPU'nun desteklemediği bir işlev var",
    "The program uses a function this CPU does not support",
);

const STATUS_BITS: [Bit; 9] = [
    (2, Fault, CHECKSUM),
    (3, Info, ("Bellek kartı takılı", "Memory card in use")),
    (4, Fault, WATCHDOG),
    (
        6,
        Info,
        (
            "Programda kimlik (ID) koruması var",
            "The program is protected by an ID",
        ),
    ),
    // It stops the program and turns all outputs off.
    (7, Fault, ("Acil durdurma etkin", "Emergency stop active")),
    (8, Fault, IMMEDIATE),
    (9, Fault, STACK),
    (10, Fault, ("ASIC arızası", "ASIC failure")),
    (11, Fault, NOT_OFFERED),
];

const STOPPED_BY: Words = ("Durma nedeni", "Stop cause");
/// R4049 from 1 on.
const STOP_CAUSES: [Words; 10] = [
    NOT_OFFERED,
    (
        "PLC kimliği program kimliğiyle uyuşmuyor",
        "The PLC ID does not match the program ID",
    ),
    CHECKSUM,
    STACK,
    WATCHDOG,
    IMMEDIATE,
    ("Programda söz dizimi hatası", "Syntax error in the program"),
    (
        "Genişleme modülü sayısı fazla",
        "Too many expansion modules",
    ),
    ("G/Ç noktası sayısı fazla", "Too many I/O points"),
    ("Sistem flash CRC hatası", "System flash CRC error"),
];
const OTHER_CAUSE: Words = (
    "Belgelerde yer almayan neden",
    "A cause that no document lists",
);

/// Main unit from R4167. Output type and supply are not in it.
fn model(code: u16) -> Option<String> {
    let kind = ["MA", "MC", "MN", "MU"].get(usize::from(code >> 8))?;
    let points = match code & 0xFF {
        7 if *kind == "MN" => 44,
        n => *[10, 14, 20, 24, 32, 40, 60].get(usize::from(n))?,
    };
    Some(format!("FBs-{points}{kind}"))
}

/// Checks that the usual map is in use and returns the model.
pub async fn verify(c: &mut MapClient) -> Checked<(u16, String)> {
    let [map] = c.key(MAP).await?;
    if map == OWN_MAP {
        return Err(Trouble::Foreign("R3968 = A55A".into()));
    }
    // With another map R3968 may be somewhere else, so the model has to be a real one.
    let [code] = c.key(MODEL).await?;
    let name = model(code).ok_or_else(|| Trouble::Foreign(format!("R4167 = {code:04X}")))?;
    // The codes are small numbers, which other devices have too. No PLC has station 0.
    let [station] = c.key(STATION).await?;
    if station & 0xFF == 0 {
        return Err(Trouble::Foreign(format!("R4055 = {station:04X}")));
    }
    Ok((code, name))
}

pub async fn identify(ep: &Endpoint, profile: &'static Profile) -> Checked<Identity> {
    let (mut c, told) = introduce(ep, profile).await?;
    let mut id = told.identity();
    let (code, name) = verify(&mut c).await?;
    id.vendor.get_or_insert_with(|| profile.vendor.into());
    id.model = Some(name);
    (id.extra).insert("model_code".into(), format!("{code:04X}"));
    Ok(id)
}

fn status_bit(bit: u32) -> String {
    format!("R4139 bit {bit}")
}

fn stop_causes() -> Vec<String> {
    values("R4049", 1..=STOP_CAUSES.len() as u16)
}

/// Every code that can be a fault. A stop cause that no document lists is not among them.
pub fn codes() -> Vec<String> {
    let bits = STATUS_BITS.iter().map(|b| status_bit(b.0));
    bits.chain(stop_causes()).collect()
}

pub async fn health(ep: &Endpoint, profile: &'static Profile) -> Checked<State> {
    let mut c = MapClient::connect(ep, profile).await?;
    verify(&mut c).await?;
    let [status] = c.key(STATUS).await?;
    let mut state = State {
        mode: match status & 1 {
            0 => RunMode::Stop,
            // The bit for RUN stays on, but no program is executed.
            _ if status & EMERGENCY_STOP != 0 => RunMode::Unknown,
            _ => RunMode::Run,
        },
        ..State::default()
    };
    state.bits(status.into(), &STATUS_BITS, status_bit);
    match state.mode {
        RunMode::Stop => match optional(c.registers(STOP_CAUSE).await)? {
            Some([0]) => {}
            Some([cause]) => {
                let words = STOP_CAUSES.get(usize::from(cause) - 1);
                let words = *words.unwrap_or(&OTHER_CAUSE);
                state.add_titled(Fault, format!("R4049 = {cause}"), STOPPED_BY, words);
            }
            None => state.leave_open(stop_causes()),
        },
        RunMode::Run => {
            if let Some(times) = optional(c.registers::<3>(SCAN).await)? {
                let [last, longest, shortest] = times.map(f64::from);
                state.scan_times(last, shortest, longest);
            }
        }
        _ => {}
    }
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_names_follow_the_table_and_nothing_else() {
        for (code, name) in [
            (0x0104, Some("FBs-32MC")),
            (0x0000, Some("FBs-10MA")),
            (0x0207, Some("FBs-44MN")),
            (0x0306, Some("FBs-60MU")),
            (0x0107, None),
            (0x0008, None),
            (0x0400, None),
            (0xFFFF, None),
        ] {
            assert_eq!(model(code).as_deref(), name, "{code:04X}");
        }
    }
}
