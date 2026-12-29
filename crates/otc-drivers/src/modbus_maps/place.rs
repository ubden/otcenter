//! Addresses of terminals as they are printed on the devices: DVP counts in octal, so
//! that Y10 follows Y7, FBs in decimal.

use otc_core::{Direction, DriverError, DriverResult, IoPoint, IoRange};

use super::{
    permit::{Block, MAX_POINTS},
    profile::Profile,
};

/// All inputs or all outputs a device can have, as one area of bits.
pub struct Terminals {
    pub letter: &'static str,
    pub direction: Direction,
    /// The function that reads them, 01 or 02.
    pub function: u8,
    /// Address of the first terminal.
    pub base: u16,
    pub count: u16,
}

pub struct Place {
    terminals: &'static Terminals,
    octal: bool,
    first: u16,
    count: u16,
}

impl Place {
    pub fn parse(profile: &'static Profile, range: &IoRange) -> DriverResult<Self> {
        let (letter, number) = range.split()?;
        let Some(terminals) = profile.terminals.iter().find(|t| t.letter == letter) else {
            return Err(match profile.not_read {
                Some(why) => DriverError::Unsupported(why.into()),
                None => range.invalid(),
            });
        };
        let radix = if profile.octal { 8 } else { 10 };
        let first = Some(number.trim_end())
            .filter(|n| n.chars().all(|c| c.is_digit(radix)))
            .and_then(|n| u16::from_str_radix(n, radix).ok())
            .filter(|n| u32::from(*n) + u32::from(range.count) <= u32::from(terminals.count))
            .ok_or_else(|| range.invalid())?;
        Ok(Self {
            terminals,
            octal: profile.octal,
            first,
            count: range.count,
        })
    }

    /// The requests that cover all points.
    pub fn blocks(&self) -> impl Iterator<Item = Block> + use<> {
        let (first, count) = (self.terminals.base + self.first, self.count);
        let function = self.terminals.function;
        (0..count)
            .step_by(MAX_POINTS.into())
            .map(move |done| Block {
                function,
                first: first + done,
                count: MAX_POINTS.min(count - done),
            })
    }

    pub fn points(&self, states: &[bool]) -> Vec<IoPoint> {
        let Terminals {
            letter, direction, ..
        } = self.terminals;
        let name = |n: u16| match self.octal {
            true => format!("{letter}{n:o}"),
            false => format!("{letter}{n}"),
        };
        (self.first..)
            .zip(states)
            .map(|(n, on)| IoPoint::digital(name(n), *direction, *on))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{super::profile::*, *};

    #[test]
    fn terminals_are_counted_the_way_of_the_brand() {
        let first = |p, start: &str, count| {
            Place::parse(p, &IoRange::new(start, count)).map(|p| p.blocks().next())
        };
        for (profile, start, count, coil) in [
            (&DVP, "Y0", 8, 0x0500),
            (&DVP, "y10", 8, 0x0508),
            (&DVP, "Y377", 1, 0x05FF),
            (&FBS, "Y10", 1, 10),
            (&FBS, "X0", 1, 1000),
            (&FBS, "X255", 1, 1255),
        ] {
            let expected = Some(Block::coils(coil, count));
            assert_eq!(first(profile, start, count), Ok(expected), "{start}");
        }
        for (profile, start, count) in [
            (&DVP, "Y8", 1),
            (&DVP, "Y377", 2),
            (&DVP, "Y400", 1),
            (&DVP, "M0", 1),
            (&DVP, "Y+1", 1),
            (&FBS, "X256", 1),
            (&FBS, "Y0.1", 1),
            (&FBS, "Y99999", 1),
        ] {
            let wrong = first(profile, start, count);
            assert!(
                matches!(wrong, Err(DriverError::Precondition(_))),
                "{start}"
            );
        }
        // The inputs of a DVP have a function of their own.
        let input = Block {
            function: 2,
            first: 0x0408,
            count: 8,
        };
        assert_eq!(first(&DVP, "X10", 8), Ok(Some(input)));
        for (profile, start) in [(&M221, "I0"), (&WEINTEK, "Y0")] {
            let why = first(profile, start, 1);
            assert!(matches!(why, Err(DriverError::Unsupported(_))), "{start}");
        }
    }

    #[test]
    fn a_long_range_is_asked_in_parts() {
        let all = Place::parse(&DVP, &IoRange::new("Y0", 256)).unwrap();
        let blocks: Vec<_> = all.blocks().collect();
        assert_eq!(blocks, [Block::coils(0x0500, 255), Block::coils(0x05FF, 1)]);
    }
}
