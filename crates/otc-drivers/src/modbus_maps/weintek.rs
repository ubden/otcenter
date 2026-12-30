//! Weintek panels: system registers LW-9000 on and system bits LB-9000 on, which a
//! project with a "MODBUS Server" offers.

use otc_core::Severity::{Info, Warning};
use otc_core::{Confidence, DriverError, Endpoint, Fingerprint, Identity};

use super::{
    Checked, Trouble,
    permit::Block,
    profile::Profile,
    state::{Bit, State, Words, hex, low_first, optional, wide},
    wire::{MapClient, introduce},
};
use crate::net;

/// Processor load and date of the operating system.
const SYSTEM: Block = Block::registers(9025, 4);
const MODEL: Block = Block::registers(9054, 2);
/// Free space of panel, SD card and USB disk.
const SPACE: Block = Block::registers(9072, 6);
const NAME: Block = Block::registers(9100, 14);
/// Size in bytes and in KB, version of the tool, date of compilation.
const PROJECT: Block = Block::registers(9116, 9);
const UPLOAD_OFF: Block = Block::coils(9033, 1);
const LOW_SPACE: Block = Block::coils(9035, 4);
pub const BLOCKS: [Block; 7] = [SYSTEM, MODEL, SPACE, NAME, PROJECT, UPLOAD_OFF, LOW_SPACE];

const LOW_SPACE_BITS: [Bit; 4] = [
    (
        0,
        Warning,
        ("Panel belleğinde yer az", "The panel is short of memory"),
    ),
    (
        1,
        Warning,
        ("SD kartta yer az", "The SD card is short of space"),
    ),
    (
        2,
        Warning,
        ("USB 1 diskte yer az", "USB disk 1 is short of space"),
    ),
    (
        3,
        Warning,
        ("USB 2 diskte yer az", "USB disk 2 is short of space"),
    ),
];
const UPLOAD_DISABLED: Words = (
    "Projenin panelden geri okunması kapalı",
    "Uploading the project from the panel is disabled",
);
const LOAD: Words = ("İşlemci yükü", "Processor load");
const FREE_SPACE: [(&str, Words); 3] = [
    (
        "memory_free",
        ("Panelde boş yer", "Free space in the panel"),
    ),
    (
        "sd_free",
        ("SD kartta boş yer", "Free space on the SD card"),
    ),
    (
        "usb_free",
        ("USB 1 diskte boş yer", "Free space on USB disk 1"),
    ),
];

/// The size is there twice, in bytes and in KB. The two only fit if this is a Weintek
/// panel, the map is in use and the low word comes first, which no manual says.
async fn project(c: &mut MapClient) -> Checked<[u16; 9]> {
    let words: [u16; 9] = c.key(PROJECT).await?;
    let (size, kb) = (wide(words[0], words[1]), wide(words[2], words[3]));
    if size == 0 || size.div_ceil(1024).abs_diff(kb) > 1 {
        return Err(Trouble::Foreign(format!(
            "LW-9116 = {size}, LW-9118 = {kb}"
        )));
    }
    Ok(words)
}

/// `None` for registers that hold no date.
fn date([year, month, day]: [u16; 3]) -> Option<String> {
    let real = (2000..2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day);
    real.then(|| format!("{year}-{month:02}-{day:02}"))
}

/// No manual says which character of a register comes first, so the order is taken in
/// which the name can be printed.
fn name(words: &[u16]) -> Option<String> {
    let printable = |bytes: Vec<u8>| {
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
        let text = str::from_utf8(&bytes[..end]).ok()?;
        (!text.chars().any(char::is_control)).then(|| net::text(text.as_bytes()))?
    };
    let swapped: Vec<_> = words.iter().map(|w| w.swap_bytes()).collect();
    printable(low_first(words)).or_else(|| printable(low_first(&swapped)))
}

pub async fn identify(ep: &Endpoint, profile: &'static Profile) -> Checked<Identity> {
    let (mut c, told) = introduce(ep, profile).await?;
    let mut id = told.identity();
    let project = project(&mut c).await?;
    id.vendor.get_or_insert_with(|| profile.vendor.into());
    if let Some([_, os @ ..]) = optional(c.registers::<4>(SYSTEM).await)? {
        id.firmware = id.firmware.or(date(os));
    }
    if let Some(Some(words)) = optional(c.steady::<14>(NAME).await)? {
        id.name = id.name.or(name(&words));
    }
    let mut extra = |key: &str, value: String| id.extra.insert(key.into(), value);
    // The list of model numbers is not published.
    if let Some(Some([low, high])) = optional(c.steady(MODEL).await)? {
        extra("model_code", wide(low, high).to_string());
    }
    extra("project_size_kb", wide(project[2], project[3]).to_string());
    extra("tool_version", wide(project[4], project[5]).to_string());
    if let Some(day) = date([project[6], project[7], project[8]]) {
        extra("project_date", day);
    }
    Ok(id)
}

fn low_space(bit: u32) -> String {
    format!("LB-{}", 9035 + bit)
}

/// Every code that can be a warning.
pub fn codes() -> Vec<String> {
    LOW_SPACE_BITS.iter().map(|b| low_space(b.0)).collect()
}

pub async fn health(ep: &Endpoint, profile: &'static Profile) -> Checked<State> {
    let mut c = MapClient::connect(ep, profile).await?;
    project(&mut c).await?;
    // A panel has no RUN or STOP.
    let mut state = State::default();
    if let Some([load, ..]) = optional(c.registers::<4>(SYSTEM).await)?
        && load <= 100
    {
        state.metric("load", LOAD, load.into(), "%");
    }
    if let Some(Some(space)) = optional(c.steady::<6>(SPACE).await)? {
        let (pairs, _) = space.as_chunks::<2>();
        for ((id, words), [low, high]) in FREE_SPACE.into_iter().zip(pairs) {
            // 0 may as well mean that the model has no such slot.
            let kb = wide(*low, *high);
            if kb != 0 {
                state.metric(id, words, kb.into(), "KB");
            }
        }
    }
    match optional(c.bits(LOW_SPACE).await)? {
        Some(low) => state.bits(low, &LOW_SPACE_BITS, low_space),
        None => state.leave_open(codes()),
    }
    if optional(c.bits(UPLOAD_OFF).await)? == Some(1) {
        state.add(Info, "LB-9033", UPLOAD_DISABLED);
    }
    Ok(state)
}

pub async fn fingerprint(ep: &Endpoint, profile: &'static Profile) -> Checked<Fingerprint> {
    let mut c = MapClient::connect(ep, profile).await?;
    let first = project(&mut c).await?;
    if project(&mut c).await? != first {
        return Err(DriverError::protocol("the project changed while it was read").into());
    }
    Ok(Fingerprint {
        method: "weintek-project-size-and-date".into(),
        value: hex(&first),
        // The same size on the same day goes unnoticed.
        confidence: Confidence::Hint,
        parts: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_read_in_the_order_that_can_be_printed() {
        let words = |text: &[u8], of: fn([u8; 2]) -> u16| -> Vec<u16> {
            text.chunks(2).map(|c| of([c[0], c[1]])).collect()
        };
        let text = "Karıştırıcı 12\0".as_bytes();
        let expected = Some("Karıştırıcı 12".to_string());
        assert_eq!(text.len() % 2, 0);
        assert_eq!(name(&words(text, u16::from_le_bytes)), expected);
        assert_eq!(name(&words(text, u16::from_be_bytes)), expected);
        assert_eq!(name(&[0; 14]), None);
        assert_eq!(name(&[0xFFFF; 14]), None);
    }

    #[test]
    fn a_date_has_to_be_one() {
        assert_eq!(date([2024, 5, 14]).as_deref(), Some("2024-05-14"));
        for wrong in [[0, 0, 0], [2024, 13, 1], [2024, 1, 32], [24, 1, 1]] {
            assert_eq!(date(wrong), None);
        }
    }
}
