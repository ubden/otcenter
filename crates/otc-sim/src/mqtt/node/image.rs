//! Program files of Espressif chips, as far as a board looks into them itself: header and
//! description after `docs/arastirma/iot-esp-derleme.md`, "Fingerprint of a program".

use otc_core::sha256_hex;

const MAGIC: u8 = 0xE9;
const CHIP: usize = 0x0C;
const LOWEST: usize = 0x0F;
const HIGHEST: usize = 0x11;
/// The first segment begins here; its content, eight bytes later, with the description.
const SEGMENT: usize = 0x18;
const DESCRIPTION: usize = 0x20;
const DESCRIPTION_MAGIC: [u8; 4] = [0x32, 0x54, 0xCD, 0xAB];
const VERSION: usize = 0x30;
const PROJECT: usize = 0x50;
const ELF: usize = 0xB0;
/// On an ESP8266 the program proper lies here, behind a start program. In it stand the
/// length of the file and a CRC over the file with zeros in both places.
const SECOND: usize = 0x1000;
const LENGTH: usize = 0x1010;
const CRC: usize = 0x1014;

/// A program as the board knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeProgram {
    pub project: String,
    pub version: String,
    /// 64 hexadecimal digits.
    pub elf: String,
}

/// What the beginning of a file for an ESP32 generation says.
pub(super) struct Header {
    pub chip: u16,
    /// Lowest and highest chip revision; 0 and 65535 as the highest mean "no limit".
    pub revisions: (u16, u16),
    pub program: NodeProgram,
}

/// `None` for an ESP8266, whose files carry no number.
pub(super) fn chip_number(chip: &str) -> Option<u16> {
    Some(match chip {
        "esp32" => 0x00,
        "esp32s2" => 0x02,
        "esp32c3" => 0x05,
        "esp32s3" => 0x09,
        "esp32c2" => 0x0C,
        "esp32c6" => 0x0D,
        "esp32h2" => 0x10,
        "esp32p4" => 0x12,
        "esp32c61" => 0x14,
        "esp32c5" => 0x17,
        "esp32s31" => 0x20,
        _ => return None,
    })
}

pub(super) fn is_image(file: &[u8]) -> bool {
    file.first() == Some(&MAGIC)
}

pub(super) fn header(file: &[u8]) -> Option<Header> {
    let number = |at: usize| Some(u16::from_le_bytes([*file.get(at)?, *file.get(at + 1)?]));
    let text = |at: usize| {
        let field = file.get(at..at + 32)?;
        let text = field.split(|b| *b == 0).next()?;
        Some(String::from_utf8_lossy(text).into_owned())
    };
    if !is_image(file) || !file.get(DESCRIPTION..)?.starts_with(&DESCRIPTION_MAGIC) {
        return None;
    }
    let elf = file.get(ELF..ELF + 32)?;
    Some(Header {
        chip: number(CHIP)?,
        revisions: (number(LOWEST)?, number(HIGHEST)?),
        program: NodeProgram {
            project: text(PROJECT)?,
            version: text(VERSION)?,
            elf: elf.iter().map(|b| format!("{b:02x}")).collect(),
        },
    })
}

/// A program file without machine code, right down to its checksum and hash. A chip
/// without a number gets a file of the ESP8266, which has no description.
pub fn program_file(
    chip: &str,
    revisions: (u16, u16),
    program: &NodeProgram,
    filling: usize,
) -> Vec<u8> {
    // Differs from version to version, as machine code does.
    let code = program.version.bytes().chain([0x5A]).cycle();
    let code = code.take(filling.next_multiple_of(4));
    let start = [MAGIC, 1, 2, 0x20, 0, 0, 8, 0x40];
    let Some(number) = chip_number(chip) else {
        let mut file = image(start.into(), vec![0x5A; 64]);
        file.resize(SECOND, 0xAA);
        file.extend(image(
            start.into(),
            [0; 8].into_iter().chain(code).collect(),
        ));
        let (length, sum) = (file.len() as u32, crc(&file));
        file[LENGTH..CRC].copy_from_slice(&length.to_le_bytes());
        file[CRC..CRC + 4].copy_from_slice(&sum.to_le_bytes());
        return file;
    };
    let mut header = start.to_vec();
    header.resize(SEGMENT, 0);
    header[CHIP..CHIP + 2].copy_from_slice(&number.to_le_bytes());
    header[LOWEST..LOWEST + 2].copy_from_slice(&revisions.0.to_le_bytes());
    header[HIGHEST..HIGHEST + 2].copy_from_slice(&revisions.1.to_le_bytes());
    // The hash follows behind the checksum.
    header[SEGMENT - 1] = 1;
    let mut content = vec![0; 256];
    let mut put = |at: usize, bytes: &[u8]| {
        let bytes = &bytes[..bytes.len().min(32)];
        content[at - DESCRIPTION..][..bytes.len()].copy_from_slice(bytes);
    };
    put(DESCRIPTION, &DESCRIPTION_MAGIC);
    put(VERSION, program.version.as_bytes());
    put(PROJECT, program.project.as_bytes());
    put(ELF, &bytes_of(&program.elf));
    content.extend(code);
    let mut file = image(header, content);
    file.extend(bytes_of(&sha256_hex(&file)));
    file
}

/// One segment and the checksum behind the header.
fn image(header: Vec<u8>, content: Vec<u8>) -> Vec<u8> {
    let mut file = header;
    file.extend(0x3F40_0020_u32.to_le_bytes());
    file.extend((content.len() as u32).to_le_bytes());
    let sum = content.iter().fold(0xEF, |sum, b| sum ^ b);
    file.extend(content);
    file.resize(file.len() | 15, 0);
    file.push(sum);
    file
}

/// The CRC that `tools/elf2bin.py` of the Arduino core writes.
fn crc(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        for bit in (0..8).rev() {
            let differs = crc >> 31 != u32::from(byte >> bit & 1);
            crc = crc << 1 ^ if differs { 0x04C1_1DB7 } else { 0 };
        }
    }
    crc
}

fn bytes_of(hex: &str) -> Vec<u8> {
    let digit = |b: u8| char::from(b).to_digit(16).unwrap_or(0) as u8;
    let pairs = hex.as_bytes().chunks(2);
    pairs
        .map(|p| p.iter().fold(0, |n, b| n << 4 | digit(*b)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_back() {
        let program = NodeProgram {
            project: "dolum-olcum".into(),
            version: "1.5.0".into(),
            elf: "4e".repeat(32),
        };
        let file = program_file("esp32p4", (300, 399), &program, 1000);
        let header = header(&file).unwrap();
        assert_eq!((header.chip, header.revisions), (0x12, (300, 399)));
        assert_eq!(header.program, program);
        let small = program_file("esp8266", (0, 0), &program, 1000);
        assert!(is_image(&small) && super::header(&small).is_none());
    }
}
