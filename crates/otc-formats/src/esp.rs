//! Firmware files of Espressif chips: single programs, partition tables and copies of
//! the whole flash memory.
//!
//! Layout after the esptool page "Firmware Image Format", `esp_app_format.h`,
//! `esp_app_desc.h` and `gen_esp32part.py` of ESP-IDF, read on 2026-12-29.

use otc_core::sha256_hex;
use serde::Serialize;
use ts_rs::TS;

const IMAGE_MAGIC: u8 = 0xE9;
const HEADER: usize = 8;
const EXTENDED_HEADER: usize = 24;
const MAX_SEGMENTS: u8 = 16;
const CHECKSUM_START: u8 = 0xEF;
/// The description is the first thing in the first segment.
const DESCRIPTION: usize = EXTENDED_HEADER + 8;
const DESCRIPTION_MAGIC: u32 = 0xABCD_5432;
const DESCRIPTION_SIZE: usize = 256;

const TABLE_OFFSET: usize = 0x8000;
const TABLE_SIZE: usize = 0xC00;
const ENTRY: usize = 32;
const ENTRY_MAGIC: [u8; 2] = [0xAA, 0x50];
const CHECK_MAGIC: [u8; 2] = [0xEB, 0xEB];
/// Where the bootloader starts, depending on the chip.
const BOOTLOADERS: [usize; 3] = [0x1000, 0, 0x2000];

/// A program for one chip, as it is loaded into a board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct EspProgram {
    /// `esp32`, `esp32s3`, …, `esp8266`; `unknown 0x…` for a chip newer than this list.
    pub chip: String,
    /// Up to the end of checksum and hash. A signature or padding may follow.
    #[ts(type = "number")]
    pub size: usize,
    /// Of exactly `size` bytes.
    pub sha256: String,
    /// The file carries a hash of its own and it fits. ESP8266 programs only have a checksum.
    pub hash_checked: bool,
    /// Missing in bootloaders and in all ESP8266 programs.
    pub description: Option<EspDescription>,
}

/// What the build wrote into the program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct EspDescription {
    pub project: String,
    pub version: String,
    pub built: String,
    pub idf: String,
    pub secure_version: u32,
    /// SHA-256 of the ELF file: a running board reports the same value. Empty when the
    /// build left it out.
    pub elf_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    pub name: String,
    pub kind: u8,
    pub subtype: u8,
    pub offset: usize,
    pub size: usize,
    pub encrypted: bool,
    pub read_only: bool,
}

impl Partition {
    pub fn is_app(&self) -> bool {
        self.kind == 0
    }

    /// Settings of the board: Wi-Fi and MQTT passwords usually lie here.
    pub fn may_hold_secrets(&self) -> bool {
        self.kind == 1 && matches!(self.subtype, 0x02 | 0x04) || self.kind >= 0x40
    }

    pub fn type_name(&self) -> String {
        let (kind, sub) = (self.kind, self.subtype);
        let name = match (kind, sub) {
            (0, 0x00) => "app, factory",
            (0, 0x10..=0x1F) => return format!("app, ota_{}", sub - 0x10),
            (0, 0x20) => "app, test",
            (1, 0x00) => "data, ota",
            (1, 0x01) => "data, phy",
            (1, 0x02) => "data, nvs",
            (1, 0x03) => "data, coredump",
            (1, 0x04) => "data, nvs_keys",
            (1, 0x05) => "data, efuse",
            (1, 0x81) => "data, fat",
            (1, 0x82) => "data, spiffs",
            (1, 0x83) => "data, littlefs",
            (0, _) => return format!("app, 0x{sub:02x}"),
            (1, _) => return format!("data, 0x{sub:02x}"),
            (2, _) => return format!("bootloader, 0x{sub:02x}"),
            (3, _) => return format!("partition table, 0x{sub:02x}"),
            _ => return format!("0x{kind:02x}, 0x{sub:02x}"),
        };
        name.into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Program,
    Table,
    Flash,
}

/// What a file is, without believing its name.
pub(crate) fn kind(bytes: &[u8]) -> Option<Kind> {
    if has_flash_layout(bytes) {
        Some(Kind::Flash)
    } else if bytes.first() == Some(&IMAGE_MAGIC) {
        // A description proves what the file is even when the rest of it is damaged.
        (has_description(bytes) || program(bytes).is_ok()).then_some(Kind::Program)
    } else {
        let table = bytes.starts_with(&ENTRY_MAGIC) && bytes.len() <= 0x1000;
        (table && partitions(bytes).is_ok()).then_some(Kind::Table)
    }
}

/// Reads and checks a single program. Never returns one whose content does not fit its checksum.
pub fn program(bytes: &[u8]) -> Result<EspProgram, String> {
    if bytes.first() != Some(&IMAGE_MAGIC) {
        return Err("not a program for an Espressif chip".into());
    }
    let described = has_description(bytes);
    let esp32 = extended(bytes);
    // The two generations share the first byte. The checksum tells which layout is meant.
    let (chip, end, hashed) = match esp32.and_then(|(chip, hashed)| {
        let end = body_end(bytes, EXTENDED_HEADER)?;
        Some((chip, end, hashed))
    }) {
        Some(found) => found,
        None if described => return Err(DAMAGED.into()),
        None => match body_end(bytes, HEADER) {
            Some(end) => ("esp8266".into(), end, false),
            None => return Err(DAMAGED.into()),
        },
    };
    let size = if hashed { end + 32 } else { end };
    if hashed {
        let stored = bytes.get(end..size).ok_or(DAMAGED)?;
        if hex(stored) != sha256_hex(&bytes[..end]) {
            return Err("damaged program: its own SHA-256 does not fit".into());
        }
    }
    Ok(EspProgram {
        chip,
        size,
        sha256: sha256_hex(&bytes[..size]),
        hash_checked: hashed,
        description: described.then(|| description(bytes)).flatten(),
    })
}

const DAMAGED: &str = "damaged or cut program: length or checksum does not fit";

/// Entries of a partition table, which may be followed by padding.
pub fn partitions(bytes: &[u8]) -> Result<Vec<Partition>, String> {
    let mut found = Vec::new();
    for entry in bytes.as_chunks::<ENTRY>().0.iter().take(TABLE_SIZE / ENTRY) {
        match [entry[0], entry[1]] {
            ENTRY_MAGIC => found.push(Partition {
                name: string(&entry[12..28]),
                kind: entry[2],
                subtype: entry[3],
                offset: le32(entry, 4).unwrap_or(0) as usize,
                size: le32(entry, 8).unwrap_or(0) as usize,
                encrypted: entry[28] & 1 != 0,
                read_only: entry[28] & 2 != 0,
            }),
            CHECK_MAGIC | [0xFF, 0xFF] => break,
            _ => return Err("damaged partition table".into()),
        }
    }
    if found.is_empty() {
        return Err("the partition table has no entries".into());
    }
    Ok(found)
}

/// The partitions of a copy of the whole flash memory.
pub(crate) fn flash_partitions(bytes: &[u8]) -> Result<Vec<Partition>, String> {
    bytes
        .get(TABLE_OFFSET..TABLE_OFFSET + TABLE_SIZE)
        .ok_or_else(|| "the copy ends before the partition table".to_owned())
        .and_then(partitions)
}

fn has_flash_layout(bytes: &[u8]) -> bool {
    BOOTLOADERS
        .iter()
        .any(|&at| bytes.get(at) == Some(&IMAGE_MAGIC))
        && flash_partitions(bytes).is_ok()
}

fn has_description(bytes: &[u8]) -> bool {
    bytes.first() == Some(&IMAGE_MAGIC) && le32(bytes, DESCRIPTION) == Some(DESCRIPTION_MAGIC)
}

/// Chip and "a hash follows", when the second header is one of an ESP32 generation.
fn extended(bytes: &[u8]) -> Option<(String, bool)> {
    let header = bytes.get(..EXTENDED_HEADER)?;
    let id = u16::from_le_bytes([header[12], header[13]]);
    let chip = match id {
        0x0000 => "esp32",
        0x0002 => "esp32s2",
        0x0005 => "esp32c3",
        0x0009 => "esp32s3",
        0x000C => "esp32c2",
        0x000D => "esp32c6",
        0x0010 => "esp32h2",
        0x0012 => "esp32p4",
        0x0014 => "esp32c61",
        0x0017 => "esp32c5",
        0x0019 => "esp32h21",
        0x001C => "esp32h4",
        0x0020 => "esp32s31",
        _ if has_description(bytes) => {
            return Some((format!("unknown 0x{id:04x}"), header[23] == 1));
        }
        _ => return None,
    };
    (header[23] <= 1).then(|| (chip.into(), header[23] == 1))
}

/// End of the segments with their checksum, when it fits.
fn body_end(bytes: &[u8], start: usize) -> Option<usize> {
    let segments = *bytes.get(1)?;
    if !(1..=MAX_SEGMENTS).contains(&segments) {
        return None;
    }
    let mut at = start;
    let mut sum = CHECKSUM_START;
    for _ in 0..segments {
        let length = le32(bytes, at.checked_add(4)?)? as usize;
        let data = at.checked_add(8)?;
        at = data.checked_add(length)?;
        sum = bytes.get(data..at)?.iter().fold(sum, |sum, b| sum ^ b);
    }
    // Zeros up to one byte before a multiple of 16, then the checksum.
    let checksum = at | 15;
    (bytes.get(checksum) == Some(&sum)).then_some(checksum + 1)
}

fn description(bytes: &[u8]) -> Option<EspDescription> {
    let d = bytes.get(DESCRIPTION..DESCRIPTION + DESCRIPTION_SIZE)?;
    let elf = &d[144..176];
    let built = format!("{} {}", string(&d[96..112]), string(&d[80..96]));
    Some(EspDescription {
        project: string(&d[48..80]),
        version: string(&d[16..48]),
        built: built.trim().into(),
        idf: string(&d[112..144]),
        secure_version: le32(d, 4)?,
        elf_sha256: match elf.iter().all(|b| *b == 0) {
            true => String::new(),
            false => hex(elf),
        },
    })
}

/// A text of fixed length, ended by a zero.
fn string(bytes: &[u8]) -> String {
    let text = bytes.split(|b| *b == 0).next().unwrap_or_default();
    String::from_utf8_lossy(text)
        .replace(char::is_control, " ")
        .trim()
        .into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
