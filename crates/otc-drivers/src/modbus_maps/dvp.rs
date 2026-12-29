//! Delta DVP: special relays (M1000 on) and special registers (D1000 on).

use otc_core::Severity::{Fault, Warning};
use otc_core::{Confidence, DriverError, Endpoint, Fingerprint, Identity, RunMode};

use super::{
    Checked, Trouble,
    permit::Block,
    profile::Profile,
    state::{Bit, State, Words, is_blank, optional},
    wire::{MapClient, introduce, refused},
};

/// D1001 to D1003: version, program capacity, sum of the program memory.
const SYSTEM: Block = Block::registers(0x13E9, 3);
/// D1002 and D1003.
const PROGRAM: Block = Block::registers(0x13EA, 2);
/// D1140, modules on the right.
const MODULES: Block = Block::registers(0x1474, 1);
/// D1142 and D1143, numbers of X and Y points on extension modules.
const POINTS: Block = Block::registers(0x1476, 2);
/// M1000 to M1009.
const STATUS: Block = Block::coils(0x0BE8, 10);
/// M1064 to M1068.
const ERRORS: Block = Block::coils(0x0C28, 5);
/// M1075.
const FLASH: Block = Block::coils(0x0C33, 1);
/// D1004.
const SYNTAX: Block = Block::registers(0x13EC, 1);
/// D1010 to D1012: last, shortest and longest scan in 0.1 ms.
const SCAN: Block = Block::registers(0x13F2, 3);
/// D1067 and D1068: code of the execution error and the step it happened in.
const EXECUTION: Block = Block::registers(0x142B, 2);
pub const BLOCKS: [Block; 10] = [
    SYSTEM, PROGRAM, MODULES, POINTS, STATUS, ERRORS, FLASH, SYNTAX, SCAN, EXECUTION,
];

/// Steps in D1002. An EH3 or SV2 has 30000; nobody has proven its addresses.
const CAPACITIES: [u16; 3] = [3792, 7920, 15872];

const SYNTAX_ERROR: Words = ("Programda söz dizimi hatası", "Syntax error in the program");
const STATUS_BITS: [Bit; 2] = [
    (
        8,
        Fault,
        (
            "Bekçi zamanlayıcının (watchdog) süresi aşıldı",
            "Watchdog timeout",
        ),
    ),
    (9, Warning, ("24 V besleme düşük", "24 V supply is low")),
];
const ERROR_BITS: [Bit; 3] = [
    (
        0,
        Fault,
        ("Programda yanlış işlenen", "Wrong operand in the program"),
    ),
    (1, Fault, SYNTAX_ERROR),
    (
        2,
        Fault,
        ("Programda döngü hatası", "Loop error in the program"),
    ),
];
const FLASH_ERROR: Words = (
    "Flash belleğe yazma hatası",
    "Error when writing to the flash memory",
);
const EXECUTION_ERROR: Words = ("Program çalışırken hata", "Error while the program runs");
const EARLIER_ERROR: Words = (
    "Program daha önce çalışırken hata vermiş; PLC bu kaydı hâlâ tutuyor",
    "The program had an error earlier, and the PLC still keeps the record",
);
const EXECUTION_CODES: [(u16, Words); 5] = [
    (0x0E18, ("BCD dönüşümü", "BCD conversion")),
    (0x0E19, ("sıfıra bölme", "division by zero")),
    (0x0E1A, ("aygıt aralık dışında", "device out of range")),
    (
        0x0E1B,
        (
            "negatif sayının karekökü",
            "square root of a negative number",
        ),
    ),
    (0x0E1C, ("FROM/TO haberleşmesi", "FROM/TO communication")),
];
const OTHER_CODE: Words = ("bilinmeyen kod", "unknown code");

fn check(capacity: u16) -> Checked<()> {
    if CAPACITIES.contains(&capacity) {
        Ok(())
    } else {
        Err(Trouble::Foreign(format!("D1002 = {capacity}")))
    }
}

/// Fails when the device is not a DVP whose map is known.
pub async fn verify(c: &mut MapClient) -> Checked<[u16; 3]> {
    let system: [u16; 3] = c.key(SYSTEM).await?;
    check(system[1])?;
    Ok(system)
}

pub async fn identify(ep: &Endpoint, profile: &'static Profile) -> Checked<Identity> {
    let (mut c, name) = introduce(ep, profile).await?;
    let mut id = name.identity();
    let [version, capacity, _] = verify(&mut c).await?;
    id.vendor.get_or_insert_with(|| profile.vendor.into());
    let mut extra = |key: &str, value: String| id.extra.insert(key.into(), value);
    // How to read a version from it is not documented.
    extra("os_code", format!("{version:04X}"));
    extra("program_capacity_steps", capacity.to_string());
    if let Some([modules]) = optional(c.registers(MODULES).await)? {
        extra("right_side_modules", modules.to_string());
    }
    if let Some([inputs, outputs]) = optional(c.registers(POINTS).await)? {
        extra("extension_input_points", inputs.to_string());
        extra("extension_output_points", outputs.to_string());
    }
    Ok(id)
}

pub async fn health(ep: &Endpoint, profile: &'static Profile) -> Checked<State> {
    let mut c = MapClient::connect(ep, profile).await?;
    verify(&mut c).await?;
    let status = c.bits(STATUS).await?;
    let mut state = State {
        mode: match status & 1 {
            1 => RunMode::Run,
            _ => RunMode::Stop,
        },
        ..State::default()
    };
    state.bits(status, &STATUS_BITS, |bit| format!("M{}", 1000 + bit));
    if status >> 4 & 1 == 1 {
        let code = match optional(c.registers(SYNTAX).await)? {
            Some([code]) => format!("M1004, D1004 = {code:04X}"),
            None => "M1004".into(),
        };
        state.add(Fault, code, SYNTAX_ERROR);
    }
    if let Some(errors) = optional(c.bits(ERRORS).await)? {
        state.bits(errors, &ERROR_BITS, |bit| format!("M{}", 1064 + bit));
        let [now, kept] = [3, 4].map(|bit| errors >> bit & 1 == 1);
        if now || kept {
            execution_error(&mut state, now, optional(c.registers(EXECUTION).await)?);
        }
    }
    if optional(c.bits(FLASH).await)? == Some(1) {
        state.add(Fault, "M1075", FLASH_ERROR);
    }
    if state.mode == RunMode::Run
        && let Some(times) = optional(c.registers::<3>(SCAN).await)?
    {
        let [now, shortest, longest] = times.map(|t| f64::from(t) / 10.0);
        state.scan_times(now, shortest, longest);
    }
    Ok(state)
}

/// The next start clears M1067 and the code in D1067. M1068 and the step in D1068 stay
/// until somebody clears them, so alone they tell of an error that is over.
fn execution_error(state: &mut State, now: bool, details: Option<[u16; 2]>) {
    match details {
        Some([code, step]) if now => {
            let words = EXECUTION_CODES.iter().find(|e| e.0 == code);
            state.add_titled(
                Warning,
                format!("D1067 = {code:04X}, D1068 = {step}"),
                EXECUTION_ERROR,
                words.map_or(OTHER_CODE, |e| e.1),
            );
        }
        Some([_, step]) => state.add(Warning, format!("M1068, D1068 = {step}"), EARLIER_ERROR),
        None if now => state.add(Warning, "M1067", EXECUTION_ERROR),
        None => state.add(Warning, "M1068", EARLIER_ERROR),
    }
}

pub async fn fingerprint(ep: &Endpoint, profile: &'static Profile) -> Checked<Fingerprint> {
    let mut c = MapClient::connect(ep, profile).await?;
    let program: Option<[u16; 2]> = match optional(c.steady(PROGRAM).await)? {
        Some(words) => words,
        None => return Err(refused(PROGRAM)),
    };
    let [capacity, sum] =
        program.ok_or_else(|| DriverError::protocol("the program changed while it was read"))?;
    check(capacity)?;
    if is_blank(&[sum]) {
        return Err(DriverError::Unsupported("no checksum of the program".into()).into());
    }
    Ok(Fingerprint {
        method: "dvp-program-sum".into(),
        value: format!("{capacity}-{sum:04X}"),
        // A plain sum misses instructions that changed places.
        confidence: Confidence::Hint,
        parts: Default::default(),
    })
}
