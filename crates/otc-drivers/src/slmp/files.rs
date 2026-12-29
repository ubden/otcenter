//! Records of the file list (command 1810). Only the list is read; opening a file
//! would lock it in the CPU.

use otc_core::{DriverError, DriverResult};

use crate::net::Bytes;

const FIXED_RECORD: usize = 32;
/// Record count and 36 records.
pub const FIXED_MAX: usize = 2 + 36 * FIXED_RECORD;
/// Bound for a list with long names, well above the 1920 bytes other commands carry.
pub const NAMED_MAX: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    /// Date, time and size, or what else the name stands for.
    pub stamp: String,
}

impl FileEntry {
    /// `r` starts at the attribute: 2 bytes, 9 spare, time, date, 2 spare, size.
    fn new(name: String, r: &[u8]) -> DriverResult<Self> {
        let (time, date, size) = (r.le16(11)?, r.le16(13)?, r.le32(17)?);
        let stamp = match r.le16(0)? {
            0x00 | 0x01 | 0x20 | 0x21 => format!(
                "{}-{:02}-{:02} {:02}:{:02}:{:02}, {size} bytes",
                1980 + (date >> 9),
                date >> 5 & 0xF,
                date & 0x1F,
                time >> 11,
                time >> 5 & 0x3F,
                (time & 0x1F) * 2,
            ),
            0x10 | 0x11 | 0x30 | 0x31 => "folder".into(),
            // The manual reserves every other value for the system.
            _ => "system".into(),
        };
        Ok(Self { name, stamp })
    }
}

/// Subcommand 0000 of Q and L: a count and records with 8.3 names.
pub fn fixed_names(data: &[u8]) -> DriverResult<Vec<FileEntry>> {
    let count = usize::from(data.le16(0)?);
    if data.len() != 2 + count * FIXED_RECORD {
        return Err(wrong_size());
    }
    (0..count)
        .map(|i| {
            let r = data.slice(2 + i * FIXED_RECORD, FIXED_RECORD)?;
            let part = |from, len| {
                r.slice(from, len)
                    .map(|b| String::from_utf8_lossy(b).trim_end().to_string())
            };
            let (name, extension) = (part(0, 8)?, part(8, 3)?);
            let name = if extension.is_empty() {
                name
            } else {
                format!("{name}.{extension}")
            };
            FileEntry::new(name, r.slice(11, 21)?)
        })
        .collect()
}

/// Subcommand 0040 of iQ-R: a count, the last file number and records with long names.
/// `None` marks the end of the list: a count of FFFF, or 0 without a file number from
/// `head` on. With one, the numbers up to there belong to deleted files.
pub fn long_names(data: &[u8], head: u32) -> DriverResult<Option<(u32, Vec<FileEntry>)>> {
    let count = data.le16(0)?;
    if count == 0xFFFF || (count == 0 && data.len() == 2) {
        return Ok(None);
    }
    let last = data.le32(2)?;
    if last < head {
        return match count {
            0 => Ok(None),
            _ => Err(DriverError::protocol("file list of the CPU goes backwards")),
        };
    }
    let mut at = 6;
    let mut found = Vec::new();
    for _ in 0..count {
        let len = usize::from(data.le16(at)?) * 2;
        let units: Vec<u16> = data
            .slice(at + 2, len)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let name = String::from_utf16_lossy(&units);
        let entry = FileEntry::new(name, data.slice(at + 2 + len, 21)?)?;
        // The folder itself and its parent.
        if entry.name != "." && entry.name != ".." {
            found.push(entry);
        }
        at += 2 + len + 21;
    }
    if at != data.len() {
        return Err(wrong_size());
    }
    Ok(Some((last, found)))
}

fn wrong_size() -> DriverError {
    DriverError::protocol("file list does not have the length it announces")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records printed in the SLMP Reference Manual, pages 165 and 168.
    #[test]
    fn reads_the_printed_records() {
        let mut fixed = vec![1, 0];
        fixed.extend(b"ABCDEFGHQPG");
        fixed.extend([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        fixed.extend([0x5D, 0xA6, 0x81, 0x3C, 0, 0, 0, 4, 0, 0]);
        let file = FileEntry {
            name: "ABCDEFGH.QPG".into(),
            stamp: "2010-04-01 20:50:58, 1024 bytes".into(),
        };
        assert_eq!(fixed_names(&fixed), Ok(vec![file]));

        let mut named = vec![1, 0, 5, 0, 0, 0, 8, 0];
        named.extend("LINE.CSV".bytes().flat_map(|b| [b, 0]));
        named.extend([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        named.extend([0xFA, 0x71, 0x91, 0x47, 0, 0, 0, 4, 0, 0]);
        let file = FileEntry {
            name: "LINE.CSV".into(),
            stamp: "2015-12-17 14:15:52, 1024 bytes".into(),
        };
        assert_eq!(long_names(&named, 1), Ok(Some((5, vec![file]))));

        assert!(fixed_names(&fixed[..33]).is_err());
        assert!(long_names(&named[..40], 1).is_err());
        assert!(long_names(&named, 6).is_err());
        named.push(0);
        assert!(long_names(&named, 1).is_err());
    }

    #[test]
    fn a_page_of_deleted_files_is_not_the_end() {
        assert_eq!(long_names(&[0xFF, 0xFF], 1), Ok(None));
        assert_eq!(long_names(&[0, 0], 1), Ok(None));
        assert_eq!(long_names(&[0, 0, 36, 0, 0, 0], 37), Ok(None));
        assert_eq!(long_names(&[0, 0, 72, 0, 0, 0], 37), Ok(Some((72, vec![]))));
        assert!(long_names(&[0, 0, 72], 37).is_err());
    }

    #[test]
    fn random_and_cut_pages_never_panic() {
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        for round in 0..50_000 {
            let mut page: Vec<u8> = (0..round % 200)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 32) as u8
                })
                .collect();
            // Small counts and name lengths reach the records behind them.
            for at in [1, 6, 7].into_iter().filter(|at| *at < round % 200) {
                page[at] = 0;
            }
            let _ = (fixed_names(&page), long_names(&page, 1));
        }
    }

    #[test]
    fn names_of_folders_and_system_files_carry_no_date() {
        let stamp = |attribute| {
            let mut r = vec![attribute, 0];
            r.extend([0; 19]);
            FileEntry::new("A".into(), &r).unwrap().stamp
        };
        assert_eq!(stamp(0x30), "folder");
        assert_eq!(stamp(0x02), "system");
    }
}
