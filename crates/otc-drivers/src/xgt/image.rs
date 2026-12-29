//! Input and output addresses as the manuals print them. XGK and XGB count words of 16
//! points: `P0012F` is point F of word 12, and `P00130` follows. XGI, XGR and XEC name
//! base, slot and point, all decimal: `%IX0.2.15`, with 64 points in every slot.

use otc_core::{Direction, DriverResult, IoPoint, IoRange};

use super::{
    family::Family,
    permit::{SLOT_BYTES, SLOTS},
};
use crate::net::Bytes;

const WORD: u32 = 16;
const SLOT: u32 = SLOT_BYTES as u32 * 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Area {
    /// The mounted module decides whether a point is an input; the address does not tell.
    P,
    I,
    Q,
}

#[derive(Debug)]
pub struct Place {
    area: Area,
    family: Family,
    /// Counted in points from the start of the area.
    first: u32,
    count: u32,
}

impl Place {
    pub fn parse(range: &IoRange, family: Family) -> DriverResult<Self> {
        let (letters, place) = range.split()?;
        let place = place.trim_end();
        let has_p = family.p_words() > 0;
        // `%PX16` counts all points of the area in decimal, so it is not taken for P0016.
        let (area, first) = match letters.as_str() {
            "P" if has_p => (Area::P, word_and_bit(place)),
            "IX" if !has_p => (Area::I, slot_and_point(place, family)),
            "QX" if !has_p => (Area::Q, slot_and_point(place, family)),
            _ => return Err(range.invalid()),
        };
        let end = match area {
            Area::P => u32::from(family.p_words()) * WORD,
            _ => u32::from(family.bases() * SLOTS) * SLOT,
        };
        let count = u32::from(range.count);
        let first = first
            .filter(|n| *n < end && count <= end - *n)
            .ok_or_else(|| range.invalid())?;
        Ok(Self {
            area,
            family,
            first,
            count,
        })
    }

    /// Points of the smallest piece that is read as a whole.
    fn unit(&self) -> u32 {
        match self.area {
            Area::P => WORD,
            _ => SLOT,
        }
    }

    fn start(&self) -> u32 {
        self.first / self.unit() * self.unit()
    }

    /// Name and size in bytes of the blocks that hold all points, in order.
    pub fn blocks(&self) -> Vec<(String, u16)> {
        let end = (self.first + self.count).next_multiple_of(self.unit());
        let step = match self.area {
            Area::P => u32::from(self.family.max_bytes()) * 8,
            _ => SLOT,
        };
        (self.start()..end)
            .step_by(step as usize)
            .map(|at| {
                let bytes = (end - at).min(step) / 8;
                (self.block_name(at), bytes as u16)
            })
            .collect()
    }

    fn block_name(&self, at: u32) -> String {
        let slots = u32::from(SLOTS);
        let (base, slot) = (at / SLOT / slots, at / SLOT % slots);
        match self.area {
            Area::P => format!("%PB{}", at / 8),
            Area::I => format!("%IB{base}.{slot}.0"),
            Area::Q => format!("%QB{base}.{slot}.0"),
        }
    }

    fn point_name(&self, n: u32) -> String {
        let slots = u32::from(SLOTS);
        let (base, slot, point) = (n / SLOT / slots, n / SLOT % slots, n % SLOT);
        match (self.area, self.family) {
            // The XGK manual prints one digit more than those of the XGB.
            (Area::P, Family::Xgk) => format!("P{:04}{:X}", n / WORD, n % WORD),
            (Area::P, _) => format!("P{:03}{:X}", n / WORD, n % WORD),
            (Area::I, _) => format!("%IX{base}.{slot}.{point}"),
            (Area::Q, _) => format!("%QX{base}.{slot}.{point}"),
        }
    }

    /// Picks the points out of the joined blocks.
    pub fn points(&self, data: &[u8]) -> DriverResult<Vec<IoPoint>> {
        let direction = match self.area {
            Area::P => Direction::Other,
            Area::I => Direction::Input,
            Area::Q => Direction::Output,
        };
        (self.first..self.first + self.count)
            .map(|n| {
                let bit = n - self.start();
                let on = data.u8_at(bit as usize / 8)? >> (bit % 8) & 1 == 1;
                Ok(IoPoint::digital(self.point_name(n), direction, on))
            })
            .collect()
    }
}

/// The last digit is the bit in hexadecimal, what stands before it the word in decimal.
fn word_and_bit(place: &str) -> Option<u32> {
    let bit = place.chars().last()?.to_digit(16)?;
    let word = &place[..place.len() - 1];
    let word = if word.is_empty() { 0 } else { decimal(word)? };
    Some(u32::from(word) * WORD + bit)
}

fn slot_and_point(place: &str, family: Family) -> Option<u32> {
    let mut parts = place.split('.').map(decimal);
    let base = parts.next()??;
    let slot = parts.next()??;
    let point = u32::from(parts.next()??);
    let exists = base < family.bases() && slot < SLOTS && point < SLOT;
    (exists && parts.next().is_none())
        .then(|| (u32::from(base) * u32::from(SLOTS) + u32::from(slot)) * SLOT + point)
}

fn decimal(text: &str) -> Option<u16> {
    let digits = text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|_| digits)
}

#[cfg(test)]
mod tests {
    use super::Family::*;
    use super::*;

    fn blocks(start: &str, count: u16, family: Family) -> Option<Vec<(String, u16)>> {
        let place = Place::parse(&IoRange::new(start, count), family).ok()?;
        Some(place.blocks())
    }

    fn one(name: &str, bytes: u16) -> Option<Vec<(String, u16)>> {
        Some(vec![(name.into(), bytes)])
    }

    #[test]
    fn words_are_decimal_and_bits_hexadecimal() {
        assert_eq!(blocks("P0000", 16, Xgb), one("%PB0", 2));
        assert_eq!(blocks("P0040", 12, Xgb), one("%PB8", 2));
        assert_eq!(blocks("P0009F", 2, Xgk), one("%PB18", 4));
        assert_eq!(blocks("%p12f ", 1, Xgk), one("%PB24", 2));
        assert_eq!(blocks("P4095F", 1, Xgk), one("%PB8190", 2));
        // Printed as P0 and P40 in the XGK manual for the first points of two slots.
        assert_eq!(blocks("P0", 1, Xgk), one("%PB0", 2));
        assert_eq!(blocks("P40", 1, Xgk), one("%PB8", 2));
    }

    #[test]
    fn long_ranges_are_split_for_the_family() {
        let parts = |family| blocks("P0001", 1024, family).unwrap();
        assert_eq!(parts(Xgk), [("%PB0".into(), 130)]);
        assert_eq!(parts(Xgb), [("%PB0".into(), 128), ("%PB128".into(), 2)]);
    }

    #[test]
    fn slots_are_read_one_by_one() {
        assert_eq!(blocks("%IX0.0.0", 16, Xec), one("%IB0.0.0", 8));
        assert_eq!(blocks("QX1.2.63", 1, Xgi), one("%QB1.2.0", 8));
        let crossing = blocks("%IX0.15.60", 8, Xgr).unwrap();
        assert_eq!(crossing, [("%IB0.15.0".into(), 8), ("%IB1.0.0".into(), 8)]);
    }

    #[test]
    fn wrong_places_are_refused() {
        for (start, family) in [
            ("%IX0.0.0", Xgk),
            ("P0000", Xgi),
            ("%PX16", Xgk),
            ("M0000", Xgk),
            ("D00100", Xgb),
            ("P", Xgk),
            ("P0000G", Xgk),
            ("P00A0", Xgk),
            ("P0+10", Xgk),
            ("P0ü", Xgk),
            ("P40960", Xgk),
            ("P10240", Xgb),
            ("%IX0.0", Xgi),
            ("%IX0.0.64", Xgi),
            ("%IX0.16.0", Xgi),
            ("%IX128.0.0", Xgi),
            ("%IX16.0.0", Xec),
            ("%IX0.0.0.0", Xgi),
            ("%IX0.0.+1", Xgi),
            ("%IW0.0.0", Xgi),
            ("%MX0", Xgi),
        ] {
            assert_eq!(blocks(start, 1, family), None, "{start} {family:?}");
        }
        assert_eq!(blocks("P1023F", 2, Xgb), None);
        assert_eq!(blocks("%IX15.15.63", 2, Xec), None);
    }
}
