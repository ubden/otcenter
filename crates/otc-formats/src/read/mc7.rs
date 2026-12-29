//! Compiled blocks of S7-300 and S7-400 CPUs, as the S7 driver stores them.
//!
//! A header of 36 bytes, the code, the interface when the block has one, and 36 bytes with
//! the names. The code is shown as bytes: this is a comparison, not a disassembler.

use super::out::{Lines, Output};
use crate::Lang;

const HEADER: usize = 36;
const FOOTER: usize = 36;

pub fn is_block(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x70, 0x70])
        && be32(bytes, 8) == Some(bytes.len())
        && bytes.len() >= HEADER + FOOTER
}

fn be16(bytes: &[u8], at: usize) -> Option<usize> {
    let b = bytes.get(at..at.checked_add(2)?)?;
    Some(usize::from(u16::from_be_bytes([b[0], b[1]])))
}

fn be32(bytes: &[u8], at: usize) -> Option<usize> {
    let b = bytes.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes([b[0], b[1], b[2], b[3]])).ok()
}

pub fn read(bytes: &[u8], out: &mut Output) -> Result<(), String> {
    if !is_block(bytes) {
        return Err("not a complete S7 block: signature or length does not fit".into());
    }
    let (header, rest) = bytes.split_at(HEADER);
    let (body, footer) = rest.split_at(rest.len() - FOOTER);
    let word = |at| be16(header, at).unwrap_or(0);
    let code_len = word(34);
    if code_len > body.len() {
        return Err("damaged S7 block: the code is longer than the block".into());
    }
    let (code, interface) = body.split_at(code_len);
    // Any security level other than 0 comes from know-how protection.
    let protected = be32(header, 12) != Some(0);
    out.protected = protected;

    let mut lines = Lines::default();
    let kind = block_type(header[5]);
    lines.line(0, &format!("block: {kind}{}", word(6)));
    lines.line(0, &format!("language: {}", language(header[4])));
    for (label, at) in [("author", 0), ("family", 8), ("name", 16)] {
        lines.line(0, &format!("{label}: {}", name(&footer[at..at + 8])));
    }
    let version = footer[24];
    lines.line(0, &format!("version: {}.{}", version >> 4, version & 0x0F));
    for (label, at) in [("code changed", 16), ("interface changed", 22)] {
        let time = clock(be32(header, at).unwrap_or(0));
        lines.line(0, &format!("{label}: {} {time}", iso_day(word(at + 4))));
    }
    lines.line(0, &format!("size in load memory: {}", bytes.len()));
    lines.line(0, &format!("size of code: {code_len}"));
    lines.line(0, &format!("size of local data: {}", word(32)));
    lines.line(
        0,
        &format!("checksum: {:04X}", be16(footer, 26).unwrap_or(0)),
    );
    // Shown as they are, so that no byte can change unseen.
    let others = [
        &header[2..4],
        &header[28..32],
        &footer[25..26],
        &footer[28..],
    ];
    lines.line(
        0,
        &format!("other fields: {}", others.map(digits).join(", ")),
    );
    lines.line(
        0,
        &format!(
            "know-how protection: {}",
            if protected { "yes" } else { "no" }
        ),
    );
    if protected {
        lines.line(0, "The code is protected and was left out.");
    } else {
        hex(&mut lines, "code", code);
        hex(&mut lines, "interface", interface);
    }
    out.add(&["block"], Lang::Plain, lines);
    Ok(())
}

fn block_type(code: u8) -> String {
    match code {
        0x08 => "OB".into(),
        0x0A => "DB".into(),
        0x0B => "SDB".into(),
        0x0C => "FC".into(),
        0x0D => "SFC".into(),
        0x0E => "FB".into(),
        0x0F => "SFB".into(),
        other => format!("type {other:02X} number "),
    }
}

fn language(code: u8) -> String {
    match code {
        1 => "STL".into(),
        2 => "LAD".into(),
        3 => "FBD".into(),
        4 => "SCL".into(),
        5 => "DB".into(),
        6 => "GRAPH".into(),
        7 => "SDB".into(),
        other => format!("code {other:02X}"),
    }
}

fn name(field: &[u8]) -> String {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    super::text::decode(&field[..end]).trim().to_owned()
}

/// Milliseconds since midnight as `HH:MM:SS.mmm`.
fn clock(ms: usize) -> String {
    let (seconds, ms) = (ms / 1000, ms % 1000);
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    format!(
        "{:02}:{:02}:{seconds:02}.{ms:03}",
        minutes / 60,
        minutes % 60
    )
}

/// Day number since 1 January 1984 as `YYYY-MM-DD`.
fn iso_day(days: usize) -> String {
    let leap = |year: usize| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let (mut year, mut rest) = (1984, days);
    while rest >= 365 + usize::from(leap(year)) {
        rest -= 365 + usize::from(leap(year));
        year += 1;
    }
    let february = 28 + usize::from(leap(year));
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if rest < length {
            break;
        }
        rest -= length;
        month += 1;
    }
    format!("{year}-{month:02}-{:02}", rest + 1)
}

fn digits(bytes: &[u8]) -> String {
    let digits: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    digits.join(" ")
}

fn hex(lines: &mut Lines, title: &str, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    lines.line(0, &format!("{title}:"));
    for (row, chunk) in bytes.chunks(16).enumerate() {
        lines.line(1, &format!("{:04X}  {}", row * 16, digits(chunk)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_milliseconds_become_dates_and_times() {
        assert_eq!(clock(0), "00:00:00.000");
        assert_eq!(clock(86_399_999), "23:59:59.999");
        assert_eq!(iso_day(0), "1984-01-01");
        assert_eq!(iso_day(59), "1984-02-29");
        assert_eq!(iso_day(366), "1985-01-01");
        assert_eq!(iso_day(15_000), "2025-01-25");
        assert_eq!(iso_day(65_535), "2163-06-06");
    }
}
