//! Inputs and outputs as a device reports them: terminals of a PLC, header pins of a
//! Raspberry Pi, GPIOs of an ESP board.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{DriverError, DriverResult};

/// More points than any compact device has; a larger request would only load the CPU.
pub const MAX_POINTS: usize = 1024;

/// Neighbouring points, named in the notation of the driver: `I0.0`, `X0`, `CIO0.00`, `DI0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IoRange {
    pub start: String,
    pub count: u16,
}

impl IoRange {
    pub fn new(start: impl Into<String>, count: u16) -> Self {
        Self {
            start: start.into(),
            count,
        }
    }

    /// Upper-case letters in front of the first digit, and what follows them.
    pub fn split(&self) -> DriverResult<(String, &str)> {
        let start = self.start.trim().trim_start_matches('%');
        let digits = start
            .find(|c: char| c.is_ascii_digit())
            .ok_or_else(|| self.invalid())?;
        Ok((
            start[..digits].trim().to_ascii_uppercase(),
            &start[digits..],
        ))
    }

    pub fn invalid(&self) -> DriverError {
        DriverError::Precondition(format!(
            "'{}' is not an input or output address",
            self.start
        ))
    }

    /// Refuses a request that is empty or large enough to disturb a controller.
    pub fn check(ranges: &[IoRange]) -> DriverResult<()> {
        let total: usize = ranges.iter().map(|r| r.count as usize).sum();
        if ranges.iter().any(|r| r.count == 0) || total == 0 || total > MAX_POINTS {
            return Err(DriverError::Precondition(format!(
                "between 1 and {MAX_POINTS} points can be read at once"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Direction {
    Input,
    Output,
    /// Used by a function such as I²C or a radio, or not used at all.
    Other,
}

/// One terminal or pin at the moment of the request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IoPoint {
    /// In the notation of the driver; the library ties it to a terminal of the drawing.
    pub address: String,
    pub direction: Direction,
    /// Digital points are 0 or 1.
    pub analog: bool,
    /// `None` when the device names the point but gives no value for it.
    pub value: Option<f64>,
    /// `None` when the protocol does not tell whether the value is forced.
    #[serde(default)]
    pub forced: Option<bool>,
    /// What the pin is set up for, such as `I2C SDA`; empty for plain inputs and outputs.
    #[serde(default)]
    pub function: String,
}

impl IoPoint {
    pub fn digital(address: impl Into<String>, direction: Direction, on: bool) -> Self {
        Self {
            address: address.into(),
            direction,
            analog: false,
            value: Some(f64::from(on)),
            forced: None,
            function: String::new(),
        }
    }

    pub fn analog(address: impl Into<String>, direction: Direction, value: f64) -> Self {
        Self {
            analog: true,
            value: Some(value),
            ..Self::digital(address, direction, false)
        }
    }
}

/// Where the values come from. The two can differ: a program sees its image, a
/// technician measures the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum IoSource {
    /// The values the program of a PLC works with in this cycle.
    ProcessImage,
    /// The level at the pin itself.
    Pin,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IoReport {
    pub source: IoSource,
    pub points: Vec<IoPoint>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_split_into_letters_and_place() {
        let of = |s: &str| IoRange::new(s, 1).split().map(|(a, b)| (a, b.to_string()));
        assert_eq!(of("I0.0"), Ok(("I".into(), "0.0".into())));
        assert_eq!(of(" %ix0.0.0 "), Ok(("IX".into(), "0.0.0 ".trim().into())));
        assert!(of("motor").is_err());
    }

    #[test]
    fn requests_stay_small() {
        assert!(IoRange::check(&[IoRange::new("I0.0", 14)]).is_ok());
        assert!(IoRange::check(&[]).is_err());
        assert!(IoRange::check(&[IoRange::new("I0.0", 0)]).is_err());
        assert!(IoRange::check(&[IoRange::new("I0.0", 1000), IoRange::new("Q0.0", 1000)]).is_err());
    }
}
