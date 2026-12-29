//! The allow-list, applied to the finished bytes just before they leave.
//!
//! The code that writes, 0058, is two bits away from 0054, which reads, and the same
//! port also starts, stops and loads the PLC with codes that no manual tells. So a frame
//! passes only if every byte of it is one we know.

use otc_core::{DriverError, DriverResult};

use super::family::Family;

pub const HEADER: usize = 20;
pub const COMPANY: &[u8; 8] = b"LSIS-XGT";
pub const READ: u8 = 0x54;
pub const STATUS_REQUEST: [u8; 6] = [0xB0, 0, 0, 0, 0, 0];
/// Start of a continuous read of one block. The other data types read single bits and
/// words; the manuals disagree on how those bits are counted.
pub const READ_BLOCK: [u8; 8] = [READ, 0, 0x14, 0, 0, 0, 1, 0];

/// F0 to F199. Behind it lie flags that switch outputs off when somebody writes them.
/// Reading them is harmless, but staying away is a second wall.
const FLAG_BYTES: u32 = 400;
/// 64 points belong to every slot, whatever is plugged in.
pub const SLOT_BYTES: u16 = 8;
pub const SLOTS: u16 = 16;

/// Sum of all header bytes in front of the checksum.
pub fn checksum(header: &[u8]) -> u8 {
    header
        .iter()
        .take(HEADER - 1)
        .fold(0, |sum, b| sum.wrapping_add(*b))
}

pub fn frame(family: Family, frame: &[u8]) -> DriverResult<()> {
    let Some((header, body)) = frame.split_at_checked(HEADER) else {
        return Err(DriverError::Blocked("XGT frame without a header".into()));
    };
    // The invoke ID at 14 and 15 is free.
    let [company @ .., 0, 0, 0, 0, 0xA0, 0x33, _, _, l1, l2, 0, sum] = header else {
        return Err(DriverError::Blocked("XGT header".into()));
    };
    if company != COMPANY
        || usize::from(u16::from_le_bytes([*l1, *l2])) != body.len()
        || *sum != checksum(header)
    {
        return Err(DriverError::Blocked("XGT header".into()));
    }
    if !only_reads(family, body) {
        let code = body.iter().take(2).rev();
        let code: String = code.map(|b| format!("{b:02X}")).collect();
        return Err(DriverError::Blocked(format!(
            "XGT {code} with {} bytes",
            body.len()
        )));
    }
    Ok(())
}

fn only_reads(family: Family, body: &[u8]) -> bool {
    if body == STATUS_REQUEST {
        return family.has_status();
    }
    let Some(([len, 0, name @ ..], count)) = body
        .strip_prefix(&READ_BLOCK)
        .and_then(<[u8]>::split_last_chunk::<2>)
    else {
        return false;
    };
    let count = u16::from_le_bytes(*count);
    let Some((area, place)) = name.split_at_checked(3) else {
        return false;
    };
    let place = str::from_utf8(place).unwrap_or_default();
    usize::from(*len) == name.len()
        && match area {
            b"%FB" => whole_words(family, place, count, FLAG_BYTES),
            b"%PB" => whole_words(family, place, count, u32::from(family.p_words()) * 2),
            b"%IB" | b"%QB" => count == SLOT_BYTES && start_of_slot(family, place),
            _ => false,
        }
}

fn whole_words(family: Family, place: &str, count: u16, end: u32) -> bool {
    number(place).is_some_and(|start| {
        start % 2 == 0
            && count % 2 == 0
            && (2..=family.max_bytes()).contains(&count)
            && u32::from(start) + u32::from(count) <= end
    })
}

/// `base.slot.0`: byte 0 is the same place however the bytes of a slot are counted.
fn start_of_slot(family: Family, place: &str) -> bool {
    let mut parts = place.split('.').map(number);
    let base = parts.next().flatten().is_some_and(|b| b < family.bases());
    let slot = parts.next().flatten().is_some_and(|s| s < SLOTS);
    base && slot && parts.next() == Some(Some(0)) && parts.next().is_none()
}

/// A decimal number in the one way we write it: digits only, no leading zeros.
fn number(text: &str) -> Option<u16> {
    let plain = text == "0" || !text.starts_with('0');
    let digits = text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|_| plain && digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F0 to F5 with invoke ID 2, from section 8 of the protocol note.
    const FLAGS: &[u8; 36] = b"LSIS-XGT\0\0\0\0\xA0\x33\x02\0\x10\0\0\x40\
        \x54\0\x14\0\0\0\x01\0\x04\0%FB0\x0C\0";

    fn sealed(mut frame: Vec<u8>) -> Vec<u8> {
        frame[HEADER - 1] = checksum(&frame);
        frame
    }

    #[test]
    fn every_header_byte_counts() {
        assert_eq!(frame(Family::Xgb, FLAGS), Ok(()));
        for at in 0..HEADER {
            for value in (0..=255u8).filter(|v| *v != FLAGS[at]) {
                let mut f = FLAGS.to_vec();
                f[at] = value;
                assert!(frame(Family::Xgb, &f).is_err(), "byte {at} = {value:02X}");
                // With a matching checksum only the invoke ID may differ.
                if at < HEADER - 1 {
                    let free = matches!(at, 14 | 15);
                    let passes = frame(Family::Xgb, &sealed(f)).is_ok();
                    assert_eq!(passes, free, "byte {at} = {value:02X}, sealed");
                }
            }
        }
    }

    #[test]
    fn cut_or_extended_frames_do_not_pass() {
        for len in 0..FLAGS.len() {
            let mut f = FLAGS[..len].to_vec();
            assert!(frame(Family::Xgb, &f).is_err(), "{len} bytes");
            // Not even when the header is made to fit what is left.
            if len >= HEADER {
                f[16] = (len - HEADER) as u8;
                assert!(frame(Family::Xgb, &sealed(f)).is_err(), "{len} bytes");
            }
        }
        let mut f = [&FLAGS[..], &[0]].concat();
        assert!(frame(Family::Xgb, &f).is_err());
        f[16] += 1;
        assert!(frame(Family::Xgb, &sealed(f)).is_err());
    }

    #[test]
    fn numbers_have_one_spelling() {
        assert_eq!(number("0"), Some(0));
        assert_eq!(number("280"), Some(280));
        for wrong in ["", "00", "088", "+8", "-0", "8 ", "65536", "8A", "8.0"] {
            assert_eq!(number(wrong), None, "{wrong}");
        }
    }
}
