//! Input and output addresses as printed next to the terminals: channel and bit,
//! both decimal, `CIO0.00` to `CIO0.15` and then `CIO1.00`. `0.00` works as well.

use otc_core::{Direction, DriverResult, IoPoint, IoRange};

use super::{cpu::Family, permit::IO_WORDS, wire::IoWord};

const BITS: u16 = 16;
/// CP1L and CP1H: inputs from channel 0, outputs from channel 100.
const COMPACT_OUTPUTS: u16 = 100;
const COMPACT_WORDS: u16 = 200;

#[derive(Debug, PartialEq, Eq)]
pub struct Place {
    word: u16,
    bit: u16,
    count: u16,
}

impl Place {
    pub fn parse(range: &IoRange) -> DriverResult<Self> {
        let (letters, place) = range.split()?;
        let (word, bit) = place
            .trim_end()
            .split_once('.')
            // One digit could mean bit 1 as well as bit 10.
            .filter(|(_, bit)| bit.len() == 2 && bit.bytes().all(|b| b.is_ascii_digit()))
            .filter(|_| matches!(letters.as_str(), "" | "CIO"))
            .ok_or_else(|| range.invalid())?;
        let (Ok(word), Ok(bit)) = (word.parse(), bit.parse()) else {
            return Err(range.invalid());
        };
        let place = Self {
            word,
            bit,
            count: range.count,
        };
        if bit >= BITS || word >= IO_WORDS || place.end() > IO_WORDS {
            return Err(range.invalid());
        }
        Ok(place)
    }

    /// First word after the points.
    fn end(&self) -> u16 {
        self.word + (self.bit + self.count).div_ceil(BITS)
    }

    /// First word and number of words that hold all points.
    pub fn words(&self) -> (u16, u16) {
        (self.word, self.end() - self.word)
    }

    /// Whether the terminals of this family can lie here.
    pub fn exists_in(&self, family: Family) -> bool {
        family != Family::Compact || self.end() <= COMPACT_WORDS
    }

    pub fn points(&self, family: Family, words: &[IoWord]) -> Vec<IoPoint> {
        let all = (self.word..).zip(words).flat_map(|(word, state)| {
            (0..BITS).map(move |bit| {
                let on = |bits: u16| bits >> bit & 1 == 1;
                IoPoint {
                    forced: Some(on(state.forced)),
                    ..IoPoint::digital(
                        format!("CIO{word}.{bit:02}"),
                        direction(family, word),
                        on(state.value),
                    )
                }
            })
        });
        all.skip(self.bit.into()).take(self.count.into()).collect()
    }
}

/// On a rack the mounted unit decides, which the address does not tell.
fn direction(family: Family, word: u16) -> Direction {
    match family {
        Family::Compact if word < COMPACT_OUTPUTS => Direction::Input,
        Family::Compact => Direction::Output,
        _ => Direction::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_cover_the_right_words() {
        let words = |s, n| Place::parse(&IoRange::new(s, n)).map(|p| p.words());
        assert_eq!(words("CIO0.00", 12), Ok((0, 1)));
        assert_eq!(words("cio 1.08", 9), Ok((1, 2)));
        assert_eq!(words("100.15", 1), Ok((100, 1)));
        assert_eq!(words("CIO999.00", 16), Ok((999, 1)));
        for wrong in [
            "CIO0",
            "CIO0.1",
            "CIO0.16",
            "CIO0.000",
            "CIO0.+1",
            "D0.00",
            "W0.00",
            "I0.00",
            "CIO999.01",
            "CIO1000.00",
            "CIO70000.00",
            "CIO0.0F",
        ] {
            assert!(words(wrong, 16).is_err(), "{wrong}");
        }
    }
}
