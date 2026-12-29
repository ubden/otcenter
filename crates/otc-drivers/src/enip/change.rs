//! Where the plant itself keeps a value that moves with the program.

use otc_core::{DriverError, DriverResult};

/// Longest name of a Logix tag.
const MAX_NAME: usize = 40;

/// Only this one place may be read, and only because a person has named it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// A tag of type DINT[2] into which the program of a Logix copies its AuditValue.
    Tag(String),
    /// Integer word that receives the result of the instruction RPC, such as N7:0.
    Word { file: u8, element: u8 },
}

impl Change {
    /// `None` when the person has left the option empty.
    pub fn parse(text: &str) -> DriverResult<Option<Self>> {
        let text = text.trim();
        let found = if text.is_empty() {
            return Ok(None);
        } else if let Some((file, element)) = text.split_once(':') {
            word(file, element)
        } else {
            tag(text)
        };
        found.map(Some).ok_or_else(|| {
            DriverError::Precondition(format!(
                "option change_value: '{text}' is neither a controller tag nor an address such as N7:0"
            ))
        })
    }
}

/// N files are number 7 and 9 to 255. The files up to 8 have fixed types, and asking
/// for one of them with another type has stopped a MicroLogix 1100.
fn word(file: &str, element: &str) -> Option<Change> {
    let number = |s: &str| {
        let digits = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| s.parse::<u8>().ok()).flatten()
    };
    let file = number(file.strip_prefix(['N', 'n'])?)?;
    let element = number(element)?;
    matches!(file, 7 | 9..).then_some(Change::Word { file, element })
}

fn tag(name: &str) -> Option<Change> {
    let plain = name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let starts = !name.starts_with(|c: char| c.is_ascii_digit());
    (plain && starts && name.len() <= MAX_NAME).then(|| Change::Tag(name.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_value_is_a_tag_or_an_integer_word() {
        let word = |file, element| Ok(Some(Change::Word { file, element }));
        assert_eq!(Change::parse(" "), Ok(None));
        assert_eq!(Change::parse(" n7:0 "), word(7, 0));
        assert_eq!(Change::parse("N255:255"), word(255, 255));
        let tag = Change::Tag("OTC_Audit".into());
        assert_eq!(Change::parse("OTC_Audit"), Ok(Some(tag)));
        for bad in [
            "N8:0",
            "N2:0",
            "N0:0",
            "N256:0",
            "N7:256",
            "N7:+1",
            "N:0",
            "N7:",
            "F9:0",
            "O:0",
            "S:1",
            "N7:0/1",
            "Program:Main.X",
            "A.B",
            "A[1]",
            "1A",
            "Ü",
            "A B",
            "A2345678901234567890123456789012345678901",
        ] {
            assert!(Change::parse(bad).is_err(), "{bad}");
        }
    }
}
