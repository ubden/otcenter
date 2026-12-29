//! Addresses of inputs and outputs: `X0` and `Y0`, counted in hexadecimal on Q, L and
//! iQ-R (X10 follows XF) and in octal on FX5 (X10 follows X7).

use otc_core::{Direction, DriverResult, IoPoint, IoRange};

use super::wire::{Device, IO_END};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numbering {
    Hexadecimal,
    Octal,
}

#[derive(Debug)]
pub struct Place {
    pub device: Device,
    numbering: Numbering,
    first: u32,
    count: u32,
}

impl Place {
    /// The letter is split off by hand because a hexadecimal number can start with one: `XA0`.
    pub fn parse(range: &IoRange, numbering: Numbering) -> DriverResult<Self> {
        let start = range.start.trim();
        let device = match start.get(..1) {
            Some("X" | "x") => Device::Input,
            Some("Y" | "y") => Device::Output,
            _ => return Err(range.invalid()),
        };
        // An FX5 has 1024 inputs and as many outputs, which one request can carry.
        let (radix, end) = match numbering {
            Numbering::Hexadecimal => (16, IO_END),
            Numbering::Octal => (8, 1024),
        };
        let digits = &start[1..];
        let count = u32::from(range.count);
        let first = u32::from_str_radix(digits, radix)
            .ok()
            .filter(|n| !digits.starts_with('+') && *n < end && count <= end - *n)
            .ok_or_else(|| range.invalid())?;
        Ok(Self {
            device,
            numbering,
            first,
            count,
        })
    }

    /// First device number and number of words to request.
    ///
    /// The FX5 manual contradicts itself on how octal X20 is written in binary code: 20
    /// in one example, 10 in others and in the rule. Number 0 is the same either way,
    /// so an FX5 is always read from there.
    pub fn words(&self) -> (u32, u16) {
        let start = match self.numbering {
            Numbering::Hexadecimal => self.first / 16 * 16,
            Numbering::Octal => 0,
        };
        let words = (self.first + self.count - start).div_ceil(16);
        (start, words as u16)
    }

    /// Picks the points out of the words that [`Self::words`] asked for.
    pub fn points(&self, data: &[u16]) -> Vec<IoPoint> {
        let (letter, direction) = match self.device {
            Device::Output => ('Y', Direction::Output),
            _ => ('X', Direction::Input),
        };
        let start = self.words().0;
        (self.first..self.first + self.count)
            .map(|n| {
                let bit = (n - start) as usize;
                let address = match self.numbering {
                    Numbering::Hexadecimal => format!("{letter}{n:X}"),
                    Numbering::Octal => format!("{letter}{n:o}"),
                };
                let value = data
                    .get(bit / 16)
                    .map(|word| f64::from(word >> (bit % 16) & 1));
                IoPoint {
                    value,
                    ..IoPoint::digital(address, direction, false)
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Numbering::{Hexadecimal, Octal};
    use super::*;

    #[test]
    fn addresses_cover_the_right_words() {
        let words = |s, n, base| Place::parse(&IoRange::new(s, n), base).map(|p| p.words());
        assert_eq!(words("X0", 16, Hexadecimal), Ok((0, 1)));
        assert_eq!(words("x1E", 4, Hexadecimal), Ok((0x10, 2)));
        assert_eq!(words(" YA0 ", 1, Hexadecimal), Ok((0xA0, 1)));
        assert_eq!(words("XF", 1024, Hexadecimal), Ok((0, 65)));
        assert_eq!(words("X2FFF", 1, Hexadecimal), Ok((0x2FF0, 1)));
        assert_eq!(words("X17", 1, Octal), Ok((0, 1)));
        assert_eq!(words("X20", 1, Octal), Ok((0, 2)));
        assert_eq!(words("Y1777", 1, Octal), Ok((0, 64)));
    }

    #[test]
    fn other_devices_and_wrong_numbers_are_refused() {
        let wrong = |s, n, base| Place::parse(&IoRange::new(s, n), base).is_err();
        for s in [
            "", "X", "M0", "D0", "SM203", "X-1", "X+1", "X 1", "XG", "X0.0", "Ü1",
        ] {
            assert!(wrong(s, 1, Hexadecimal), "{s}");
        }
        assert!(wrong("X3000", 1, Hexadecimal));
        assert!(wrong("X2FFF", 2, Hexadecimal));
        assert!(wrong("X8", 1, Octal));
        assert!(wrong("X1777", 2, Octal));
    }
}
