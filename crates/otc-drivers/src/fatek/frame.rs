//! The two framings of FATEK. Both carry the same command numbers.
//!
//! ASCII (FB, FBs, B1): STX, station, command, data, checksum, ETX.
//! Binary (M series): 51 10, length, station, command, data, CRC-16/Modbus, 55 AA.

use otc_core::{DriverError, DriverResult};

use crate::net::Bytes;

const STX: u8 = 0x02;
const ETX: u8 = 0x03;
const QUERY: [u8; 2] = [0x51, 0x10];
const ANSWER: [u8; 2] = [0x52, 0x10];
const TAIL: [u8; 2] = [0x55, 0xAA];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    Ascii,
    Binary,
}

impl Framing {
    pub fn request(self, station: u8, command: u8, data: &[u8]) -> Vec<u8> {
        match self {
            Self::Ascii => {
                let mut f = vec![STX];
                f.extend(format!("{station:02X}{command:02X}").bytes());
                f.extend(data);
                f.extend(format!("{:02X}", lrc(&f)).bytes());
                f.push(ETX);
                f
            }
            Self::Binary => {
                let mut body = (data.len() as u16 + 2).to_be_bytes().to_vec();
                body.extend([station, command]);
                body.extend(data);
                let crc = crc16(&body).to_le_bytes();
                [&QUERY[..], &body, &crc, &TAIL].concat()
            }
        }
    }

    /// Bytes of an answer around its data; an error answer consists of nothing else.
    fn overhead(self) -> usize {
        match self {
            Self::Ascii => 9,
            Self::Binary => 11,
        }
    }

    /// Length of the answer at the start of `buf` when `size` bytes of data are expected.
    /// Zero stands for bytes that cannot be the answer, among them any that follow it.
    pub fn answer_len(self, buf: &[u8], size: usize) -> Option<usize> {
        let longest = self.overhead() + size;
        let end = match self {
            Self::Ascii => match buf.first() {
                Some(&STX) => buf.iter().position(|b| *b == ETX).map(|i| i + 1),
                Some(_) => Some(0),
                None => None,
            },
            Self::Binary if !ANSWER.starts_with(&buf[..buf.len().min(2)]) => Some(0),
            Self::Binary => buf.be16(2).ok().map(|n| usize::from(n) + 8),
        };
        match end {
            Some(end) if end > longest || buf.len() > end => Some(0),
            None if buf.len() >= longest => Some(0),
            end => end,
        }
    }

    /// Checks a complete answer and returns its error code and data.
    pub fn answer(
        self,
        station: u8,
        command: u8,
        size: usize,
        frame: &[u8],
    ) -> DriverResult<(u8, Vec<u8>)> {
        let (sender, code, data) = match self {
            Self::Ascii => ascii_answer(frame)?,
            Self::Binary => binary_answer(frame)?,
        };
        if sender != [station, command] {
            return Err(DriverError::protocol(format!(
                "answer comes from station {} to command {:02X}",
                sender[0], sender[1]
            )));
        }
        // An error answer ends with its code.
        if data.len() != if code == 0 { size } else { 0 } {
            return Err(DriverError::protocol(format!(
                "answer with code {code:X} carries {} bytes, which does not fit the request",
                data.len()
            )));
        }
        Ok((code, data.to_vec()))
    }
}

type Answer<'a> = ([u8; 2], u8, &'a [u8]);

fn ascii_answer(frame: &[u8]) -> DriverResult<Answer<'_>> {
    let [body @ .., high, low, ETX] = frame else {
        return Err(DriverError::protocol("not a FATEK answer"));
    };
    if hex(&[*high, *low])? != u32::from(lrc(body)) {
        return Err(DriverError::protocol("checksum of the answer is wrong"));
    }
    let [STX, s1, s2, c1, c2, code, data @ ..] = body else {
        return Err(DriverError::protocol("not a FATEK answer"));
    };
    let sender = [hex(&[*s1, *s2])? as u8, hex(&[*c1, *c2])? as u8];
    // Every value this driver asks for is written in hexadecimal digits.
    if !data.iter().all(u8::is_ascii_hexdigit) {
        return Err(DriverError::protocol("answer is not hexadecimal"));
    }
    Ok((sender, hex(&[*code])? as u8, data))
}

fn binary_answer(frame: &[u8]) -> DriverResult<Answer<'_>> {
    let [0x52, 0x10, body @ .., c1, c2, 0x55, 0xAA] = frame else {
        return Err(DriverError::protocol("not a FATEK answer"));
    };
    if u16::from_le_bytes([*c1, *c2]) != crc16(body) {
        return Err(DriverError::protocol("checksum of the answer is wrong"));
    }
    let [_, _, station, command, code, data @ ..] = body else {
        return Err(DriverError::protocol("not a FATEK answer"));
    };
    Ok(([*station, *command], *code, data))
}

/// The lower eight bits of the sum of all bytes. FATEK calls it LRC.
fn lrc(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |sum, b| sum.wrapping_add(*b))
}

/// CRC-16/Modbus.
fn crc16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xFFFF, |crc, b| {
        (0..8).fold(crc ^ u16::from(*b), |crc, _| {
            if crc & 1 == 1 {
                crc >> 1 ^ 0xA001
            } else {
                crc >> 1
            }
        })
    })
}

/// The value of up to eight hexadecimal digits.
pub fn hex(digits: &[u8]) -> DriverResult<u32> {
    digits
        .iter()
        .try_fold(0, |value, d| {
            Some(value << 4 | char::from(*d).to_digit(16)?)
        })
        .ok_or_else(|| DriverError::protocol("answer is not hexadecimal"))
}

#[cfg(test)]
mod tests {
    use super::Framing::{Ascii, Binary};

    /// Examples of the FBs protocol manual, among them requests the driver never sends.
    /// For command 44 it prints two checksums; those in the readable line are right.
    #[test]
    fn ascii_examples_of_the_manual() {
        for (command, data, frame) in [
            (0x40, "", "\x020140C7\x03"),
            (0x53, "", "\x020153CB\x03"),
            (0x44, "06X0050", "\x02014406X00504E\x03"),
            (0x46, "03R00012", "\x02014603R0001275\x03"),
            (0x4E, "ABCDEFG", "\x02014EABCDEFGB8\x03"),
        ] {
            let built = Ascii.request(1, command, data.as_bytes());
            assert_eq!(built, frame.as_bytes(), "{command:02X}");
        }
        for (command, frame, data) in [
            (0x40, "\x020140029000022\x03", "290000"),
            (0x44, "\x02014400101101E\x03", "010110"),
            (0x46, "\x020146010A57FC4000189\x03", "10A57FC40001"),
        ] {
            let answer = Ascii.answer(1, command, data.len(), frame.as_bytes());
            assert_eq!(answer, Ok((0, data.as_bytes().to_vec())));
        }
    }

    /// Requests with the CRC printed in the M series manual.
    #[test]
    fn binary_examples_of_the_manual() {
        for (command, data, crc) in [
            (0x40, &[][..], [0xA1, 0x84]),
            (0x44, &[15, 0x59, 0, 0], [0x04, 0xD2]),
            (0x46, &[2, 0x52, 0, 0], [0x0E, 0x7C]),
        ] {
            let mut frame = vec![0x51, 0x10, 0, data.len() as u8 + 2, 1, command];
            frame.extend(data);
            frame.extend(crc);
            frame.extend([0x55, 0xAA]);
            assert_eq!(Binary.request(1, command, data), frame, "{command:02X}");
        }
    }

    #[test]
    fn the_end_of_an_answer_is_found_byte_by_byte() {
        let ascii = b"\x020140029000022\x03";
        let binary = [
            0x52, 0x10, 0, 6, 1, 0x40, 0, 1, 0, 0, 0x77, 0xD5, 0x55, 0xAA,
        ];
        for (framing, frame, size) in [(Ascii, &ascii[..], 6), (Binary, &binary[..], 3)] {
            for n in 0..frame.len() {
                let len = framing.answer_len(&frame[..n], size);
                assert!(len.is_none_or(|l| l == frame.len()), "{framing:?} {n}");
            }
            assert_eq!(framing.answer_len(frame, size), Some(frame.len()));
            // Longer than expected, followed by another byte, or something else.
            assert_eq!(framing.answer_len(frame, size - 1), Some(0));
            assert_eq!(
                framing.answer_len(&[frame, &[0x02]].concat(), size),
                Some(0)
            );
            assert_eq!(framing.answer_len(b"HTTP", size), Some(0));
        }
    }

    /// Bytes that look like parts of a frame, in any order. Nothing may panic, and what
    /// passes has the length that was asked for.
    #[test]
    fn hostile_bytes_end_in_an_error() {
        let parts = b"\x02\x03\x52\x10\x00\x01\x40\x55\xAA\xFF01478Af";
        let mut seed = 1u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize
        };
        for _ in 0..200_000 {
            let bytes: Vec<u8> = (0..next() % 24)
                .map(|_| parts[next() % parts.len()])
                .collect();
            let size = next() % 8;
            for framing in [Ascii, Binary] {
                let end = framing.answer_len(&bytes, size);
                assert!(end.is_none_or(|end| end <= framing.overhead() + size));
                if let Ok((code, data)) = framing.answer(1, 0x40, size, &bytes) {
                    assert_eq!(data.len(), if code == 0 { size } else { 0 });
                }
            }
        }
    }

    #[test]
    fn a_damaged_answer_is_refused() {
        let ascii = b"\x020140029000022\x03";
        let binary = [
            0x52, 0x10, 0, 6, 1, 0x40, 0, 1, 0, 0, 0x77, 0xD5, 0x55, 0xAA,
        ];
        for (framing, frame, size) in [(Ascii, &ascii[..], 6), (Binary, &binary[..], 3)] {
            assert!(framing.answer(1, 0x40, size, frame).is_ok());
            for at in 0..frame.len() {
                let mut f = frame.to_vec();
                f[at] ^= 1;
                assert!(framing.answer(1, 0x40, size, &f).is_err(), "byte {at}");
                assert!(framing.answer(1, 0x40, size, &frame[..at]).is_err());
            }
        }
    }
}
