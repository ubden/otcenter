//! Firmware files, put together here after Espressif's description of the layout.

use super::*;
use otc_core::{ArtifactClass, sha256_hex};
use otc_formats::{detect, esp};

const ELF: [u8; 32] = [0xA7; 32];

fn text(value: &str, length: usize) -> Vec<u8> {
    let mut field = value.as_bytes().to_vec();
    field.resize(length, 0);
    field
}

fn app_description(version: &str) -> Vec<u8> {
    let mut d = 0xABCD_5432_u32.to_le_bytes().to_vec();
    d.extend([0; 12]);
    d.extend(text(version, 32));
    d.extend(text("dolum-olcum", 32));
    d.extend(text("10:15:00", 16));
    d.extend(text("Dec 29 2026", 16));
    d.extend(text("v5.5.3", 32));
    d.extend(ELF);
    d.extend([0; 80]);
    assert_eq!(d.len(), 256);
    d
}

/// Segments and checksum behind the given header.
fn image(mut header: Vec<u8>, segments: &[&[u8]]) -> Vec<u8> {
    header[1] = segments.len() as u8;
    let mut sum = 0xEF_u8;
    for (n, data) in segments.iter().enumerate() {
        header.extend((0x3F40_0020 + n as u32 * 0x1_0000).to_le_bytes());
        header.extend((data.len() as u32).to_le_bytes());
        header.extend(*data);
        sum = data.iter().fold(sum, |sum, b| sum ^ b);
    }
    while header.len() % 16 != 15 {
        header.push(0);
    }
    header.push(sum);
    header
}

fn esp32(chip: u16, segments: &[&[u8]]) -> Vec<u8> {
    esp32_for([0; 5], chip, segments)
}

/// `revisions` as they lie in the header: the old field, then the lowest and the highest.
fn esp32_for(revisions: [u8; 5], chip: u16, segments: &[&[u8]]) -> Vec<u8> {
    let mut header = vec![0xE9, 0, 2, 0x20, 0, 0, 8, 0x40, 0xEE, 0, 0, 0];
    header.extend(chip.to_le_bytes());
    header.extend(revisions);
    header.extend([0; 4]);
    header.push(1);
    let mut file = image(header, segments);
    let hash = sha256_hex(&file);
    file.extend((0..32).map(|n| u8::from_str_radix(&hash[n * 2..n * 2 + 2], 16).unwrap()));
    file
}

pub fn program(version: &str) -> Vec<u8> {
    esp32(9, &[&app_description(version), b"machine code"])
}

fn small(segments: &[&[u8]]) -> Vec<u8> {
    image(vec![0xE9, 0, 2, 0x40, 0x10, 0xF0, 0x10, 0x40], segments)
}

/// The CRC of the start program of the ESP8266, bit by bit.
fn crc(bytes: &[u8]) -> u32 {
    bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).rev().fold(crc, |crc, bit| {
            let one = (crc >> 31) ^ u32::from(byte >> bit & 1) == 1;
            (crc << 1) ^ if one { 0x04C1_1DB7 } else { 0 }
        })
    })
}

/// A file as `tools/elf2bin.py` of the Arduino core writes it: the start program, filled up
/// to 4 KB, and the program proper, with the length and the CRC of the whole file in it.
fn esp8266() -> Vec<u8> {
    let mut file = small(&[b"start code for the chip", b"more"]);
    file.resize(0x1000, 0xAA);
    file.extend(small(&[&[0; 64], b"machine code"]));
    let length = file.len() as u32;
    let sum = crc(&file);
    file[0x1010..0x1014].copy_from_slice(&length.to_le_bytes());
    file[0x1014..0x1018].copy_from_slice(&sum.to_le_bytes());
    file
}

fn entry(kind: u8, sub: u8, offset: u32, size: u32, name: &str, flags: u32) -> Vec<u8> {
    let mut e = vec![0xAA, 0x50, kind, sub];
    e.extend(offset.to_le_bytes());
    e.extend(size.to_le_bytes());
    e.extend(text(name, 16));
    e.extend(flags.to_le_bytes());
    e
}

fn table() -> Vec<u8> {
    let mut t = entry(1, 2, 0x9000, 0x5000, "nvs", 1);
    t.extend(entry(1, 0, 0xE000, 0x2000, "otadata", 0));
    t.extend(entry(0, 0x10, 0x1_0000, 0x1_0000, "app0", 0));
    t.extend(entry(0, 0x11, 0x2_0000, 0x1_0000, "app1", 0));
    t.extend([0xEB, 0xEB]);
    t.extend([0xFF; 14]);
    t.extend([0x55; 16]);
    t.resize(0xC00, 0xFF);
    t
}

pub fn flash() -> Vec<u8> {
    let mut f = vec![0xFF; 0x3_0000];
    let mut put = |at: usize, data: &[u8]| f[at..at + data.len()].copy_from_slice(data);
    put(0, &esp32(9, &[b"bootloader"]));
    put(0x8000, &table());
    put(0x9000, b"wifi password: hidden-word");
    put(0x1_0000, &program("1.4.0"));
    f
}

#[test]
fn a_program_tells_chip_version_and_fingerprint() {
    let file = program("1.4.0");
    let format = detect("firmware.bin", &file);
    assert_eq!(
        (format.id, format.class),
        ("espprogram", ArtifactClass::Firmware)
    );

    let p = esp::program(&file).unwrap();
    assert_eq!(
        (p.chip.as_str(), p.size, p.hash_checked),
        ("esp32s3", file.len(), true)
    );
    assert_eq!(p.sha256, sha256_hex(&file));
    let d = p.description.unwrap();
    assert_eq!(
        (d.project.as_str(), d.version.as_str()),
        ("dolum-olcum", "1.4.0")
    );
    assert_eq!(
        (d.built.as_str(), d.idf.as_str()),
        ("Dec 29 2026 10:15:00", "v5.5.3")
    );
    assert_eq!(d.elf_sha256, "a7".repeat(32));

    let reading = read("firmware.bin", &file);
    let shown = body(&reading, "firmware/program.data");
    assert!(
        shown.contains("version: 1.4.0\n") && shown.contains("chip: esp32s3\n"),
        "{shown}"
    );
}

#[test]
fn a_changed_byte_is_noticed_everywhere() {
    let good = program("1.4.0");
    for at in [0x20 + 60, good.len() - 60, good.len() - 33, good.len() - 1] {
        let mut bad = good.clone();
        bad[at] ^= 1;
        assert!(esp::program(&bad).is_err(), "byte {at}");
        assert_eq!(detect("x.bin", &bad).id, "espprogram", "byte {at}");
        assert!(error("x.bin", &bad).contains("damaged"));
    }
    assert!(esp::program(&good[..good.len() - 1]).is_err());
    // Padding or a signature behind the program does not belong to it.
    let mut longer = good.clone();
    longer.extend([0; 100]);
    assert_eq!(esp::program(&longer), esp::program(&good));
}

#[test]
fn a_program_for_esp8266_is_checked_to_its_last_byte() {
    assert_eq!(crc(b"123456789"), 0x0376_E6E7);
    let good = esp8266();
    let p = esp::program(&good).unwrap();
    assert_eq!(
        (p.chip.as_str(), p.size, p.hash_checked),
        ("esp8266", good.len(), true)
    );
    assert_eq!(p.description, None);
    // Between the two programs, in the length, in the CRC and in the machine code.
    for at in [0x900, 0x1010, 0x1014, 0x1050, good.len() - 1] {
        let mut bad = good.clone();
        bad[at] ^= 1;
        assert!(esp::program(&bad).is_err(), "byte {at}");
        assert_eq!(detect("x.bin", &bad).id, "espprogram", "byte {at}");
    }
    for cut in [0x1001, 0x1014, 0x1018, good.len() - 1] {
        assert!(esp::program(&good[..cut]).is_err(), "cut at {cut}");
    }
    let mut bad = good.clone();
    bad[20] ^= 1;
    assert!(esp::program(&bad).is_err());
    assert_eq!(detect("x.bin", &bad).id, "unknown");
    let mut longer = good.clone();
    longer.extend([0; 100]);
    assert_eq!(esp::program(&longer), esp::program(&good));
}

#[test]
fn a_start_program_alone_has_nothing_that_vouches_for_it() {
    let whole = esp8266();
    for file in [&whole[..0x1000], &small(&[b"built with another kit"])] {
        let p = esp::program(file).unwrap();
        assert_eq!((p.chip.as_str(), p.hash_checked), ("esp8266", false));
    }
}

#[test]
fn revisions_come_from_the_new_fields_or_the_old_one() {
    const ESP32: u16 = 0;
    const ESP32C3: u16 = 5;
    for (chip, header, expected) in [
        (ESP32, [0, 0, 0, 0, 0], (0, None)),
        (ESP32, [3, 0, 0, 0, 0], (300, None)),
        (ESP32C3, [3, 0, 0, 0, 0], (3, None)),
        (ESP32, [3, 0x2D, 0x01, 0xFF, 0xFF], (301, None)),
        (ESP32, [3, 0x2D, 0x01, 0x8F, 0x01], (301, Some(399))),
    ] {
        let p = esp::program(&esp32_for(header, chip, &[b"code"])).unwrap();
        assert_eq!((p.lowest, p.highest), expected, "{chip} {header:?}");
    }
    let p = esp::program(&esp8266()).unwrap();
    assert_eq!((p.lowest, p.highest), (0, None));
}

#[test]
fn an_unknown_chip_is_named_and_not_guessed() {
    let file = esp32(0x0077, &[&app_description("1")]);
    assert_eq!(esp::program(&file).unwrap().chip, "unknown 0x0077");
}

#[test]
fn a_partition_table_is_listed() {
    assert_eq!(detect("partitions.bin", &table()).id, "esppartitions");
    let reading = read("partitions.bin", table());
    assert_eq!(
        body(&reading, "partitions.data"),
        "nvs: data, nvs, start 0x9000, 20 KB, encrypted // may hold passwords, content not shown\n\
         otadata: data, ota, start 0xe000, 8 KB\n\
         app0: app, ota_0, start 0x10000, 64 KB\n\
         app1: app, ota_1, start 0x20000, 64 KB\n"
    );
}

#[test]
fn a_flash_copy_shows_programs_but_no_settings() {
    let file = flash();
    let format = detect("board.bin", &file);
    assert_eq!(
        (format.id, format.class),
        ("espflash", ArtifactClass::DeviceImage)
    );
    let reading = read("board.bin", &file);
    assert!(body(&reading, "firmware/app0.data").contains("version: 1.4.0"));
    assert_eq!(texts(&reading).len(), 2, "the erased partition is left out");
    assert!(
        texts(&reading)
            .iter()
            .all(|(_, t)| !t.contains("hidden-word"))
    );
}
