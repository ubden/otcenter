//! Input and output addresses of S7 CPUs: `I0.0` and `Q0.0` for bits, `IW64` and
//! `QW64` for analog words. The German letters E and A are accepted as well.

use otc_core::{Direction, DriverResult, IoPoint, IoRange};

use super::Area;
use crate::net::Bytes;

pub struct Place {
    pub area: Area,
    byte: u16,
    /// First bit, or `None` for words.
    bit: Option<u8>,
    count: u16,
}

impl Place {
    pub fn parse(range: &IoRange) -> DriverResult<Self> {
        let (letters, place) = range.split()?;
        let (area, word) = match letters.as_str() {
            "I" | "E" => (Area::Inputs, false),
            "Q" | "A" => (Area::Outputs, false),
            "IW" | "EW" => (Area::Inputs, true),
            "QW" | "AW" => (Area::Outputs, true),
            _ => return Err(range.invalid()),
        };
        let (byte, bit) = if word {
            (place.trim_end().parse().ok(), None)
        } else {
            let (byte, bit) = place
                .trim_end()
                .split_once('.')
                .ok_or_else(|| range.invalid())?;
            (
                byte.parse().ok(),
                Some(
                    bit.parse()
                        .ok()
                        .filter(|b| *b < 8)
                        .ok_or_else(|| range.invalid())?,
                ),
            )
        };
        let place = Self {
            area,
            byte: byte.ok_or_else(|| range.invalid())?,
            bit,
            count: range.count,
        };
        let (start, len) = place.bytes();
        start.checked_add(len).ok_or_else(|| range.invalid())?;
        Ok(place)
    }

    /// First byte and number of bytes that hold all points.
    pub fn bytes(&self) -> (u16, u16) {
        match self.bit {
            Some(bit) => (self.byte, (u16::from(bit) + self.count).div_ceil(8)),
            None => (self.byte, self.count * 2),
        }
    }

    pub fn points(&self, data: &[u8]) -> DriverResult<Vec<IoPoint>> {
        let (letter, direction) = match self.area {
            Area::Inputs => ("I", Direction::Input),
            Area::Outputs => ("Q", Direction::Output),
        };
        (0..self.count)
            .map(|i| match self.bit {
                Some(first) => {
                    let n = u16::from(first) + i;
                    let on = data.u8_at(n as usize / 8)? >> (n % 8) & 1 == 1;
                    let address = format!("{letter}{}.{}", self.byte + n / 8, n % 8);
                    Ok(IoPoint::digital(address, direction, on))
                }
                None => {
                    let value = data.be16(i as usize * 2)? as i16;
                    let address = format!("{letter}W{}", self.byte + i * 2);
                    Ok(IoPoint::analog(address, direction, f64::from(value)))
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_cover_the_right_bytes() {
        let bytes = |s, n| Place::parse(&IoRange::new(s, n)).map(|p| p.bytes());
        assert_eq!(bytes("I0.0", 14), Ok((0, 2)));
        assert_eq!(bytes("E124.6", 4), Ok((124, 2)));
        assert_eq!(bytes("IW64", 2), Ok((64, 4)));
        for wrong in ["I0", "I0.8", "M0.0", "DB1.0", "I99999.0", "I65535.0"] {
            assert!(bytes(wrong, 16).is_err(), "{wrong}");
        }
    }
}
