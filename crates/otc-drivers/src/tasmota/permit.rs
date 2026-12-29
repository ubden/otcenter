//! The allow-list. The address that shows the state of a board also switches its relays,
//! changes its pins and installs programs, so only these exact texts leave.

use std::fmt;

use otc_core::{DriverError, DriverResult};

/// Major, minor and patch number of Tasmota.
pub type Release = (u32, u32, u32);

/// First release that takes `GPIO 255` for a question on every chip.
const ALWAYS_A_QUESTION: Release = (14, 6, 0);

/// Commands that only show something, in every release.
pub const QUESTIONS: [&str; 4] = ["Status 0", "Status 2", "GPIO", "GPIORead"];
const ALL_PINS: &str = "GPIO 255";

/// Proof that a board only lists its pins when asked `GPIO 255`.
///
/// Read in the sources of 9.5 to 16.1 (`CmndGpio`): before 14.6 the number is stored as the
/// function of pin 1, and the board restarts, if it is a function the board knows. An
/// ESP8266 does not know this one: 255 is relay 32, and it has never had more than 8.
#[derive(Debug, Clone, Copy)]
pub struct OnlyLists(());

impl OnlyLists {
    pub fn of(release: Option<Release>, hardware: &str) -> Option<Self> {
        let newer = release.is_some_and(|r| r >= ALWAYS_A_QUESTION);
        (newer || hardware.starts_with("ESP82")).then_some(Self(()))
    }
}

/// What the driver may want to ask.
#[derive(Debug, Clone, Copy)]
pub enum Question<'q> {
    Text(&'q str),
    /// `GPIO 255`: lists also the pins that the template of the board has fixed.
    AllPins(OnlyLists),
}

impl fmt::Display for Question<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text(text) => text,
            Self::AllPins(_) => ALL_PINS,
        })
    }
}

pub fn check(question: Question) -> DriverResult<()> {
    match question {
        Question::Text(text) if !QUESTIONS.contains(&text) => {
            let shown: String = text.chars().take(60).collect();
            Err(DriverError::Blocked(format!("Tasmota {shown:?}")))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpio_255_only_goes_where_it_changes_nothing() {
        let esp32 = "ESP32-D0WD-V3 v3.0";
        for (release, hardware, wide) in [
            (Some((16, 1, 0)), esp32, true),
            (Some((14, 6, 0)), esp32, true),
            (Some((14, 5, 0)), esp32, false),
            (Some((13, 4, 0)), "ESP32-C3 v0.3", false),
            (Some((13, 4, 0)), "ESP8266EX", true),
            (Some((14, 5, 0)), "", false),
            (None, esp32, false),
        ] {
            let proof = OnlyLists::of(release, hardware);
            assert_eq!(proof.is_some(), wide, "{release:?} {hardware}");
        }
        assert!(check(Question::Text(ALL_PINS)).is_err());
    }
}
