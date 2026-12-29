//! ZIP, compound files and compiled S7 blocks.

use std::io::{Cursor, Write};

use super::*;
use zip::write::SimpleFileOptions;

pub fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in entries {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

pub fn cfb_of(streams: &[(&str, &[u8])]) -> Vec<u8> {
    let mut file = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    for (path, content) in streams {
        if let Some((folder, _)) = path
            .rsplit_once('/')
            .filter(|(folder, _)| !folder.is_empty())
        {
            file.create_storage_all(folder).unwrap();
        }
        file.create_stream(path)
            .unwrap()
            .write_all(content)
            .unwrap();
    }
    file.flush().unwrap();
    file.into_inner().into_inner()
}

/// A compiled FC in the layout that the S7 driver stores.
pub fn mc7_block(code: &[u8], protected: bool) -> Vec<u8> {
    let mut block = vec![0u8; 36];
    block[..8].copy_from_slice(&[0x70, 0x70, 1, 1, 2, 0x0C, 0, 105]);
    block[8..12].copy_from_slice(&u32::try_from(72 + code.len()).unwrap().to_be_bytes());
    block[15] = if protected { 3 } else { 0 };
    block[20..22].copy_from_slice(&15_000u16.to_be_bytes());
    block[34..36].copy_from_slice(&u16::try_from(code.len()).unwrap().to_be_bytes());
    block.extend(code);
    block.extend(b"KAYA\0\0\0\0PUMPS\0\0\0START\0\0\0\x12\0\xAB\xCD\0\0\0\0\0\0\0\0");
    block
}

#[test]
fn archives_list_their_parts() {
    let old = zip_of(&[("b/two.bin", b"22"), ("a/one.bin", b"1")]);
    let reading = read("Line.zap17", &old);
    assert_eq!(
        body(&reading, "contents.txt"),
        format!(
            "a/one.bin: 1 bytes, crc32 83dcefb7\nb/two.bin: 2 bytes, crc32 {}\n",
            crc32(b"22")
        )
    );
    let new = zip_of(&[("a/one.bin", b"1"), ("b/two.bin", b"23")]);
    let changes = changed_lines(&reading, &read("Line.zap17", new));
    assert_eq!(changes.len(), 1);
    assert!(changes[0].contains("b/two.bin"));
}

fn crc32(bytes: &[u8]) -> String {
    let crc = bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |c, _| {
            (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())
        })
    });
    format!("{:08x}", !crc)
}

#[test]
fn programs_inside_archives_are_read() {
    let station = include_bytes!("../fixtures/station.XEF");
    let reading = read(
        "station.zef",
        zip_of(&[("unitpro.xef", station), ("x/data.bin", b"\0\x01")]),
    );
    assert_eq!(
        body(&reading, "unitpro.xef/programs/Pumps.st")
            .lines()
            .count(),
        3
    );
    assert_eq!(
        reading.tool.as_deref(),
        Some("Control Expert V15.1 - 210415")
    );
    assert!(body(&reading, "contents.txt").contains("x/data.bin: 2 bytes"));
}

#[test]
fn entry_names_cannot_leave_the_folder() {
    let reading = read(
        "a.zip",
        zip_of(&[
            ("../../etc/evil.scl", b"x := 1;"),
            ("C:\\evil.scl", b"y := 1;"),
        ]),
    );
    for text in &reading.texts {
        assert!(
            !text
                .path
                .split('/')
                .any(|p| p == ".." || p.contains([':', '\\'])),
            "{}",
            text.path
        );
    }
    assert_eq!(reading.texts.len(), 3);
}

#[test]
fn an_archive_with_a_password_is_protected() {
    let mut bytes = zip_of(&[("prog.scl", b"x := 1;")]);
    for (signature, flags) in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)] {
        let at = bytes.windows(4).position(|w| w == signature).unwrap();
        bytes[at + flags] |= 1;
    }
    let reading = read("a.zip", bytes);
    assert!(reading.protected);
    assert_eq!(reading.texts.len(), 1);
    assert!(body(&reading, "contents.txt").contains("prog.scl: 7 bytes"));
}

#[test]
fn a_zip_bomb_is_listed_but_not_unpacked() {
    let zeros = vec![b' '; 5 << 20];
    let mut bytes = zip_of(&[("bomb.scl", &zeros), ("good.scl", b"x := 1;")]);
    let reading = read("a.zip", &bytes);
    assert_eq!(reading.texts.len(), 2);
    assert!(body(&reading, "contents.txt").contains("# bomb.scl was not unpacked"));
    assert_eq!(body(&reading, "good.scl/source.st"), "x := 1;\n");

    // The same bomb with a header that claims 100 bytes.
    let central = bytes.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    bytes[central + 24..central + 28].copy_from_slice(&100u32.to_le_bytes());
    let reading = read("a.zip", &bytes);
    assert!(body(&reading, "contents.txt").contains("# bomb.scl was not unpacked"));
    assert!(reading.texts.iter().all(|t| t.body.len() < 1000));
}

#[test]
fn compound_files_list_their_streams() {
    let old = cfb_of(&[
        ("/VERSION_INFORMATION", &[1, 12, 0]),
        ("/Screens/Main", b"one"),
    ]);
    let new = cfb_of(&[
        ("/Screens/Main", b"two"),
        ("/VERSION_INFORMATION", &[1, 12, 0]),
    ]);
    let reading = read("Panel.mer", old);
    assert_eq!(reading.tool.as_deref(), Some("FactoryTalk View ME 12.00"));
    let list = body(&reading, "contents.txt");
    assert!(list.starts_with("Screens/Main: 3 bytes, sha256 "), "{list}");
    let changes = changed_lines(&reading, &read("Panel.mer", new));
    assert!(
        changes.len() == 1 && changes[0].contains("Screens/Main"),
        "{changes:?}"
    );
}

#[test]
fn compiled_blocks_show_header_and_bytes() {
    let code: Vec<u8> = (0..18).collect();
    let reading = read("FC105.mc7", mc7_block(&code, false));
    assert_eq!(
        body(&reading, "block.txt"),
        "block: FC105
language: LAD
author: KAYA
family: PUMPS
name: START
version: 1.2
code changed: 2025-01-25 00:00:00.000
interface changed: 1984-01-01 00:00:00.000
size in load memory: 90
size of code: 18
size of local data: 0
checksum: ABCD
other fields: 01 01, 00 00 00 00, 00, 00 00 00 00 00 00 00 00
know-how protection: no
code:
  0000  00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F
  0010  10 11
"
    );
    assert!(!reading.protected);
}

#[test]
fn the_code_of_a_protected_block_is_left_out() {
    let reading = read("FC105.mc7", mc7_block(&[0xFB, 0x70, 0xEE], true));
    assert!(reading.protected);
    let text = body(&reading, "block.txt");
    assert!(
        text.contains("know-how protection: yes") && !text.contains("EE"),
        "{text}"
    );
}

#[test]
fn every_byte_of_a_compiled_block_shows() {
    let block = mc7_block(&[1, 2, 3, 4], false);
    let old = texts(&read("FC1.mc7", &block));
    for at in 0..block.len() {
        // A name ends at its first zero; what follows is padding.
        if (40..64).contains(&at) && block[at] == 0 {
            continue;
        }
        let mut changed = block.clone();
        changed[at] ^= 0x11;
        if let Some(Ok(new)) = otc_formats::read("FC1.mc7", &changed) {
            assert_ne!(texts(&new), old, "byte {at}");
        }
    }
}
