//! Addresses of inputs and outputs: `X0` and `Y0`, counted in decimal, so that X10
//! follows X9.

use otc_core::{Direction, DriverResult, IoPoint, IoRange};

use super::frame::Framing;

/// Behind the last input and the last output: X255 on FBs and B1, X1023 on the M series.
pub fn io_end(framing: Framing) -> u16 {
    match framing {
        Framing::Ascii => 256,
        Framing::Binary => 1024,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Place {
    /// `X` or `Y`, on the wire as well.
    pub letter: u8,
    pub first: u16,
    pub count: u16,
}

impl Place {
    pub fn parse(range: &IoRange, framing: Framing) -> DriverResult<Self> {
        let (letters, number) = range.split()?;
        let letter = match letters.as_str() {
            "X" => b'X',
            "Y" => b'Y',
            _ => return Err(range.invalid()),
        };
        let first = number
            .trim_end()
            .parse()
            .ok()
            .filter(|n| *n < io_end(framing) && range.count <= io_end(framing) - *n)
            .ok_or_else(|| range.invalid())?;
        Ok(Self {
            letter,
            first,
            count: range.count,
        })
    }

    pub fn points(&self, states: &[bool]) -> Vec<IoPoint> {
        let direction = match self.letter {
            b'Y' => Direction::Output,
            _ => Direction::Input,
        };
        let letter = char::from(self.letter);
        (self.first..)
            .zip(states)
            .map(|(n, on)| IoPoint::digital(format!("{letter}{n}"), direction, *on))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Framing::{Ascii, Binary};
    use super::*;

    #[test]
    fn numbers_are_decimal_and_end_with_the_family() {
        let place = |s, n, framing| {
            Place::parse(&IoRange::new(s, n), framing).map(|p| (p.letter, p.first, p.count))
        };
        assert_eq!(place("X9", 2, Ascii), Ok((b'X', 9, 2)));
        assert_eq!(place(" y0 ", 256, Ascii), Ok((b'Y', 0, 256)));
        assert_eq!(place("X255", 1, Ascii), Ok((b'X', 255, 1)));
        assert_eq!(place("X256", 1, Binary), Ok((b'X', 256, 1)));
        assert_eq!(place("Y1023", 1, Binary), Ok((b'Y', 1023, 1)));
        for (start, count, framing) in [
            ("X255", 2, Ascii),
            ("X256", 1, Ascii),
            ("Y1023", 2, Binary),
            ("X65536", 1, Binary),
        ] {
            assert!(place(start, count, framing).is_err(), "{start}");
        }
        for wrong in [
            "", "X", "XA", "X1.0", "X-1", "X+1", "X 1 2", "M0", "R0", "WX0", "S0",
        ] {
            assert!(place(wrong, 1, Binary).is_err(), "{wrong}");
        }
    }
}
