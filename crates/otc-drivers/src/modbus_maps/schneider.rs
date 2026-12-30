//! The system variables of M241, M251 and M262 (`PLC_R` and `ETH_R` in the PLCSystem
//! library) and of the M221. They have the same addresses and other meanings: mode 2 is
//! RUN on an M241 and STOP on an M221.

use otc_core::Severity::{Fault, Info, Warning};
use otc_core::{Confidence, DriverError, DriverResult, Endpoint, Fingerprint, Identity, RunMode};

use super::{
    Checked, Trouble,
    permit::Block,
    profile::Profile,
    schneider_text::*,
    state::{State, Words, hex, is_blank, low_first, optional, values, wide},
    wire::{MapClient, Name, introduce},
};
use crate::net;

const PLC: Block = Block::registers(60_000, 16);
const FAULTS: Block = Block::registers(60_016, 4);
const SHORT_CIRCUITS: Block = Block::registers(60_020, 4);
/// Embedded I/O, TM3 modules and the battery. The table has no 60027.
const MODULES: Block = Block::registers(60_024, 3);
/// The same without the first, which an M251 does not have.
const M251_MODULES: Block = Block::registers(60_025, 2);
const SIGNATURE: Block = Block::registers(60_028, 8);
/// MAC address and device name.
const NETWORK: Block = Block::registers(60_056, 11);
pub const M2X1_BLOCKS: [Block; 7] = [
    PLC,
    FAULTS,
    SHORT_CIRCUITS,
    MODULES,
    M251_MODULES,
    SIGNATURE,
    NETWORK,
];

const M221_MODE: Block = Block::registers(60_012, 1);
const M221_SIGNATURE: Block = Block::registers(60_028, 7);
pub const M221_BLOCKS: [Block; 2] = [M221_MODE, M221_SIGNATURE];

const VENDOR_ID: u16 = 0x101A;
const NO_ERROR: u16 = 0xFFFF;
const SHORT_CIRCUIT: u16 = 3;
/// System errors without a name that are shown one by one.
const MAX_UNNAMED: usize = 8;
/// Configuration error, short circuit and supply error in 60024 and 60025.
const IO_ERRORS: std::ops::RangeInclusive<u16> = 2..=4;

/// Register 60001. The values of M241 and M251 are not published.
const M262: [(u16, &str); 7] = [
    (0x0816, "TM262L01"),
    (0x0813, "TM262L10"),
    (0x0810, "TM262L20"),
    (0x0815, "TM262M05"),
    (0x0814, "TM262M15"),
    (0x0811, "TM262M25"),
    (0x0812, "TM262M35"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    M241,
    M251,
    M262,
}

impl Family {
    fn of(id: &Identity, product: u16) -> Option<Self> {
        match id.order_code.as_deref().and_then(|c| c.get(..5)) {
            Some("TM241") => Some(Self::M241),
            Some("TM251") => Some(Self::M251),
            Some("TM262") => Some(Self::M262),
            _ => M262.iter().any(|m| m.0 == product).then_some(Self::M262),
        }
    }
}

/// No manual says how bytes lie in the registers. The version does, because function
/// 43/14 gives it as text: it has to come out with the low byte first, and only so.
fn is_low_first(version: &str, registers: [u16; 2]) -> bool {
    let told: Option<Vec<u8>> = version.split('.').map(|n| n.parse().ok()).collect();
    let high_first: Vec<_> = registers.iter().flat_map(|w| w.to_be_bytes()).collect();
    told.is_some_and(|v| v == low_first(&registers) && v != high_first)
}

struct Plc {
    client: MapClient,
    /// Empty when the controller does not know function 43/14.
    id: Identity,
    words: [u16; 16],
    family: Option<Family>,
    /// Whether the order of bytes is proven for this controller.
    ordered: bool,
}

async fn plc_words(c: &mut MapClient) -> Checked<[u16; 16]> {
    let words: [u16; 16] = c.key(PLC).await?;
    match words[0] {
        VENDOR_ID => Ok(words),
        other => Err(Trouble::Foreign(format!("{PLC}: {other:04X}"))),
    }
}

async fn open(ep: &Endpoint, profile: &'static Profile) -> Checked<Plc> {
    let (mut client, name) = introduce(ep, profile).await?;
    let id = name.identity();
    let words = plc_words(&mut client).await?;
    Ok(Plc {
        family: Family::of(&id, words[1]),
        ordered: (id.firmware.as_deref()).is_some_and(|v| is_low_first(v, [words[4], words[5]])),
        client,
        id,
        words,
    })
}

fn dotted(registers: &[u16]) -> String {
    let parts: Vec<_> = (low_first(registers).iter())
        .map(|b| format!("{b:02}"))
        .collect();
    parts.join(".")
}

pub async fn m2x1_identify(ep: &Endpoint, profile: &'static Profile) -> Checked<Identity> {
    let Plc {
        mut client,
        mut id,
        words,
        ordered,
        ..
    } = open(ep, profile).await?;
    id.vendor.get_or_insert_with(|| profile.vendor.into());
    let mut extra = |key: &str, value: String| id.extra.insert(key.into(), value);
    extra("product_code", format!("{:04X}", words[1]));
    if id.model.is_none() {
        id.model = (M262.iter().find(|m| m.0 == words[1])).map(|m| m.1.into());
    }
    // The controllers only promise that one register is whole. The state in the same
    // block may change between the two readings, the first eight registers may not.
    let again = plc_words(&mut client).await?;
    if words[..8] == again[..8] {
        if ordered {
            if !is_blank(&words[2..4]) {
                id.serial = Some(wide(words[2], words[3]).to_string());
            }
            if !is_blank(&words[6..8]) {
                extra("boot_version", dotted(&words[6..8]));
            }
        } else {
            extra("raw_60002", hex(&words[2..8]));
        }
    }
    if let Some(Some(net)) = optional(client.steady::<11>(NETWORK).await)? {
        let (mac, name) = net.split_at(3);
        if !ordered {
            extra("raw_60056", hex(&net));
        } else {
            if !is_blank(mac) {
                let bytes: Vec<_> = (low_first(mac).iter())
                    .map(|b| format!("{b:02X}"))
                    .collect();
                extra("mac", bytes.join(":"));
            }
            if !is_blank(name) {
                id.name = net::text(&low_first(name));
            }
        }
    }
    Ok(id)
}

pub async fn m2x1_health(ep: &Endpoint, profile: &'static Profile) -> Checked<State> {
    let mut plc = open(ep, profile).await?;
    let mut state = State::default();
    m2x1_mode(&mut state, &plc.words, plc.family.is_some());
    match optional(plc.client.registers::<4>(FAULTS).await)? {
        Some(faults) => system_faults(&mut state, faults, plc.family.filter(|_| plc.ordered)),
        None => state.leave_open(system_fault_codes()),
    }
    let modules = if plc.family == Some(Family::M251) {
        let words = optional(plc.client.registers(M251_MODULES).await)?;
        words.map(|[expansion, battery]| [NO_ERROR, expansion, battery])
    } else {
        optional(plc.client.registers(MODULES).await)?
    };
    if let Some([embedded, expansion, battery]) = modules {
        io_state(&mut state, 60_024, embedded, EMBEDDED_IO);
        if embedded == SHORT_CIRCUIT
            && let Some(groups) = optional(plc.client.registers::<4>(SHORT_CIRCUITS).await)?
        {
            // Which bit is which group differs between the editions of the manual.
            state.add(Info, format!("%MW60020 = {}", hex(&groups)), SHORTED_GROUPS);
        }
        io_state(&mut state, 60_025, expansion, TM3_IO);
        // The register has no meaning on an M262.
        if matches!(plc.family, Some(Family::M241 | Family::M251)) && battery <= 100 {
            state.metric("battery", BATTERY, battery.into(), "%");
            if battery == 0 {
                state.add(Warning, NO_BATTERY, BATTERY_EMPTY);
            }
        } else {
            state.leave_open([NO_BATTERY.into()]);
        }
    } else {
        state.leave_open(module_codes());
    }
    Ok(state)
}

const NO_BATTERY: &str = "%MW60026 = 0";

/// The name of the vendor for a bit of the 64.
fn named_fault(bit: u32) -> String {
    format!("i_lwSystemFault_1 bit {bit}")
}

/// Register and bit, as `%MW60016.1`, where the name is not certain.
fn unnamed_fault(bit: u32) -> String {
    format!("%MW{}.{}", 60_016 + bit / 16, bit % 16)
}

fn unnamed_faults() -> impl Iterator<Item = String> {
    (60_016..60_020).map(|register| format!("%MW{register}."))
}

fn system_fault_codes() -> impl Iterator<Item = String> {
    (0..64).map(named_fault).chain(unnamed_faults())
}

fn module_codes() -> impl Iterator<Item = String> {
    let io = ["%MW60024", "%MW60025"].map(|register| values(register, IO_ERRORS));
    io.into_iter().flatten().chain([NO_BATTERY.into()])
}

/// Every code that can be a warning or a fault. An application error that no document lists
/// is not among them.
pub fn m2x1_codes() -> Vec<String> {
    let errors = APPLICATION_ERRORS.iter().map(|e| application_error(e.0));
    (values("%MW60012", [0, 4, 8]).into_iter())
        .chain(values("%MW60013", [0, 2]))
        .chain(errors)
        .chain(system_fault_codes())
        .chain(module_codes())
        .collect()
}

fn application_error(code: u16) -> String {
    format!("%MW60015 = {code:04X}")
}

/// `known` says whether the controller has proven to be one of the three families. The
/// vendor number alone would not do: an M221 gives 2 when it is stopped.
fn m2x1_mode(state: &mut State, words: &[u16; 16], known: bool) {
    let [.., mode, boot, stop, error] = *words;
    let code = format!("%MW60012 = {mode}");
    state.mode = match mode {
        0 | 1 | 4 => RunMode::Stop,
        2 if known => RunMode::Run,
        8 => RunMode::Pause,
        _ => RunMode::Unknown,
    };
    match mode {
        0 => state.add(Warning, code, NO_APPLICATION),
        2 if !known => state.add(Info, code, RUN_OR_STOP),
        4 => state.add(Fault, code, HALT),
        8 => state.add(Warning, code, BREAKPOINT),
        _ => {}
    }
    if error != 0 {
        let severity = if mode == 4 { Fault } else { Info };
        let words = (APPLICATION_ERRORS.iter()).find(|e| e.0 == error);
        let words = words.map_or(OTHER_ERROR, |e| e.1);
        state.add_titled(severity, application_error(error), LAST_ERROR, words);
    }
    if state.mode != RunMode::Run
        && let Some((_, words)) = STOP_CAUSES.iter().find(|c| c.0 == stop)
    {
        state.add_titled(Info, format!("%MW60014 = {stop:04X}"), LAST_STOP, *words);
    }
    let code = format!("%MW60013 = {boot}");
    match boot {
        0 => state.add(Warning, code, BOOT_MISSING),
        1 => state.add(Info, code, BOOT_WRITING),
        2 => state.add(Warning, code, BOOT_DIFFERS),
        _ => {}
    }
}

/// A bit that is 0 reports an error. `family` is `None` when the table or the order of
/// the registers is not certain; then the finding does not say which error it is.
fn system_faults(state: &mut State, faults: [u16; 4], family: Option<Family>) {
    if faults == [NO_ERROR; 4] {
        return;
    }
    let errors =
        !(u64::from(wide(faults[0], faults[1])) | u64::from(wide(faults[2], faults[3])) << 32);
    let table = family.map_or(&[][..], system_bits);
    let known = table.iter().fold(0, |sum, b| sum | 1u64 << b.0);
    let set = |bits: u64| (0..64).filter(move |bit| bits >> bit & 1 == 1);
    // The same error may have been told in the other form before; it is still there.
    if errors & !known == 0 {
        state.bits(errors, table, named_fault);
        state.leave_open(set(errors).map(unnamed_fault));
        return;
    }
    for bit in set(errors).take(MAX_UNNAMED) {
        state.add(Warning, unnamed_fault(bit), SYSTEM_FAULT);
    }
    if set(errors).count() > MAX_UNNAMED {
        state.leave_open(unnamed_faults());
    }
    let maybe = if family.is_some() { errors } else { u64::MAX };
    state.leave_open(set(maybe).map(named_fault));
}

fn io_state(state: &mut State, register: u16, value: u16, words: [Words; 4]) {
    let name = format!("%MW{register}");
    let severity = match value {
        // Not started yet, so nobody knows what it will say.
        1 => {
            state.leave_open(values(&name, IO_ERRORS));
            Info
        }
        2..=4 => Warning,
        _ => return,
    };
    let text = words[usize::from(value) - 1];
    state.add(severity, format!("{name} = {value}"), text);
}

/// The signature is read twice, because the controllers only promise that one register
/// is whole.
async fn signature<const N: usize>(
    client: &mut MapClient,
    block: Block,
    confidence: Confidence,
) -> DriverResult<Fingerprint> {
    let words: [u16; N] = (client.steady(block).await?)
        .ok_or_else(|| DriverError::protocol("the signature changed while it was read"))?;
    if is_blank(&words) {
        return Err(DriverError::Unsupported("no application signature".into()));
    }
    Ok(Fingerprint {
        method: "schneider-application-signature".into(),
        value: hex(&words),
        confidence,
        parts: Default::default(),
    })
}

fn no_application() -> Trouble {
    DriverError::Unsupported("there is no application in the controller".into()).into()
}

pub async fn m2x1_fingerprint(ep: &Endpoint, profile: &'static Profile) -> Checked<Fingerprint> {
    let mut c = MapClient::connect(ep, profile).await?;
    if plc_words(&mut c).await?[12] == 0 {
        return Err(no_application());
    }
    // No manual calls it a checksum; compiling again may change it as well.
    Ok(signature::<8>(&mut c, SIGNATURE, Confidence::Hint).await?)
}

pub async fn m221_identify(ep: &Endpoint, profile: &'static Profile) -> Checked<Identity> {
    let (mut c, name) = introduce(ep, profile).await?;
    let id = name.identity();
    if id.order_code.is_some() {
        return Ok(id);
    }
    // Tells a controller without the function from one that does not answer at all.
    c.key::<1>(M221_MODE).await?;
    Err(DriverError::Unsupported(
        "the controller does not tell its model with Modbus function 43/14".into(),
    )
    .into())
}

/// Every code that can be a warning or a fault.
pub fn m221_codes() -> Vec<String> {
    values("%SW6", [0, 4])
}

pub async fn m221_health(ep: &Endpoint, profile: &'static Profile) -> Checked<State> {
    let (mut c, name) = introduce(ep, profile).await?;
    let [mode] = c.key(M221_MODE).await?;
    // An M241, M251 or M262 always knows the function, so a refusal rules them out.
    // Silence does not, and for them 2 is RUN.
    let known = match name {
        Name::Told(id) => id.order_code.is_some(),
        Name::Refused => true,
        Name::Silent => false,
    };
    let mut state = State::default();
    let code = format!("%SW6 = {mode}");
    state.mode = match mode {
        0 | 4 => RunMode::Stop,
        2 if known => RunMode::Stop,
        3 => RunMode::Run,
        _ => RunMode::Unknown,
    };
    match mode {
        0 => state.add(Warning, code, NO_APPLICATION),
        2 if !known => state.add(Info, code, RUN_OR_STOP),
        4 => state.add(Fault, code, HALT),
        _ => {}
    }
    Ok(state)
}

pub async fn m221_fingerprint(ep: &Endpoint, profile: &'static Profile) -> Checked<Fingerprint> {
    let (mut c, _) = introduce(ep, profile).await?;
    if c.key(M221_MODE).await? == [0] {
        return Err(no_application());
    }
    Ok(signature::<7>(&mut c, M221_SIGNATURE, Confidence::Exact).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_of_bytes_needs_a_version_that_proves_it() {
        assert!(is_low_first("05.01.12.06", [0x0105, 0x060C]));
        // The other way round, another version, and one that reads the same both ways.
        assert!(!is_low_first("05.01.12.06", [0x0501, 0x0C06]));
        assert!(!is_low_first("05.01.12.07", [0x0105, 0x060C]));
        assert!(!is_low_first("05.05.12.12", [0x0505, 0x0C0C]));
        for text in ["", "v2.6", "05.01.12", "05.01.12.06.01", "05.01.12.300"] {
            assert!(!is_low_first(text, [0x0105, 0x060C]), "{text}");
        }
    }

    #[test]
    fn a_fault_bit_without_an_entry_is_not_given_a_name() {
        let found = |faults, family| {
            let mut state = State::default();
            system_faults(&mut state, faults, family);
            state.found.into_iter().map(|d| d.code).collect::<Vec<_>>()
        };
        let all = NO_ERROR;
        assert!(found([all; 4], None).is_empty());
        let tm3 = [0xFFFD, all, all, all];
        assert_eq!(found(tm3, Some(Family::M241)), ["i_lwSystemFault_1 bit 1"]);
        assert_eq!(found(tm3, None), ["%MW60016.1"]);
        // Bit 26 is only known on an M262, bit 48 nowhere.
        let ntp = [all, 0xFBFF, all, all];
        assert_eq!(found(ntp, Some(Family::M262)), ["i_lwSystemFault_1 bit 26"]);
        assert_eq!(found(ntp, Some(Family::M251)), ["%MW60017.10"]);
        let high = [0xFFFD, all, all, 0xFFFE];
        assert_eq!(
            found(high, Some(Family::M262)),
            ["%MW60016.1", "%MW60019.0"]
        );
    }

    /// Whether an error has a name depends on what else the controller answers, so the two
    /// names of one error must not end each other.
    #[test]
    fn an_error_that_is_still_on_ends_under_neither_name() {
        let judged = |faults, family| {
            let mut state = State::default();
            system_faults(&mut state, faults, family);
            state.report()
        };
        let (named, unnamed) = ("i_lwSystemFault_1 bit 1", "%MW60016.1");
        let all = NO_ERROR;
        let tm3 = [0xFFFD, all, all, all];
        let certain = judged(tm3, Some(Family::M241));
        assert!(certain.leaves_open(unnamed) && !certain.leaves_open("%MW60016.2"));
        let uncertain = judged(tm3, None);
        assert!(uncertain.leaves_open(named) && !uncertain.leaves_open("%MW60016.2"));
        for family in [None, Some(Family::M241)] {
            let well = judged([all; 4], family);
            assert!(!well.leaves_open(named) && !well.leaves_open(unnamed));
        }
        let many = judged([0; 4], None);
        assert_eq!(many.diagnostics.len(), MAX_UNNAMED);
        assert!(many.leaves_open("%MW60019.15"));
    }
}
