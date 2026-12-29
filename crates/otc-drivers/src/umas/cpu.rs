//! What the answers mean on an M340, the only family with a recording to check against.
//! The bodies are little endian.

use otc_core::{DriverError, DriverResult, Identity};

use super::wire::{hex, shown};
use crate::net::{Bytes, text};

/// Answer to PLC_IDENT.
pub enum Cpu {
    M340(Ident),
    /// M580, Premium and everything else: nobody has recorded such an answer, so it is
    /// kept as it is and nothing is read out of it.
    Other(Vec<u8>),
}

impl Cpu {
    pub fn parse(body: Vec<u8>) -> DriverResult<Self> {
        let ident = Ident::parse(&body);
        let fits = ident.is_some();
        if let Some(ident) = ident.filter(|i| i.order_code().starts_with("BMXP34")) {
            return Ok(Self::M340(ident));
        }
        // An M221 uses the same Modbus function with other contents.
        let named = |mark: &[u8]| body.windows(mark.len()).any(|w| w == mark);
        if fits || named(b"BMX") || named(b"BME") || named(b"TSX") {
            return Ok(Self::Other(body));
        }
        Err(DriverError::Unsupported(format!(
            "not the identification of an M340, M580 or Premium: {}",
            shown(&body)
        )))
    }
}

pub struct Ident {
    name: String,
    firmware: u16,
    /// Internal version, hardware and "crash code"; the sources disagree on the names.
    unclear: Vec<u8>,
}

impl Ident {
    /// `None` unless the layout fits to the last byte.
    fn parse(body: &[u8]) -> Option<Self> {
        let length = usize::from(body.u8_at(22).ok()?);
        let banks = usize::from(body.u8_at(23 + length).ok()?);
        (body.len() == 24 + length + 8 * banks).then_some(())?;
        Some(Self {
            name: text(body.slice(23, length).ok()?)?,
            firmware: body.le16(8).ok()?,
            unclear: body.slice(12, 8).ok()?.to_vec(),
        })
    }

    fn order_code(&self) -> String {
        self.name.split_whitespace().collect()
    }

    pub fn identity(&self) -> Identity {
        Identity {
            vendor: Some("Schneider Electric".into()),
            model: Some(self.name.clone()),
            order_code: Some(self.order_code()),
            // 0260 is version 2.60: the hexadecimal digits are read as they stand.
            firmware: Some(format!(
                "{:X}.{:02X}",
                self.firmware >> 8,
                self.firmware & 0xFF
            )),
            extra: [("umas_02_bytes_12_19".into(), hex(&self.unclear))].into(),
            ..Identity::default()
        }
    }
}

/// Answer to PLC_STATUS.
pub struct Status {
    /// Their meaning is not documented; numbers 3 and 4 seem to follow the program.
    pub blocks: Vec<String>,
    /// From a single source and never confirmed, so it must not become a `RunMode`.
    pub unverified_running: Option<bool>,
}

impl Status {
    pub fn parse(body: &[u8]) -> DriverResult<Self> {
        let count = usize::from(body.u8_at(3)?);
        let blocks = (0..count)
            .map(|i| Ok(format!("{:08X}", body.le32(4 + 4 * i)?)))
            .collect::<DriverResult<_>>()?;
        // The place counts from the end, so it is only looked at in the recorded shape.
        let state = (count == 6 && body.len() == 66).then(|| body[60] & 0b11);
        Ok(Self {
            blocks,
            unverified_running: match state {
                Some(0b01) => Some(false),
                Some(0b10) => Some(true),
                _ => None,
            },
        })
    }
}

/// Answer to PROJECT_INFO.
pub struct Project {
    pub name: String,
    pub version: String,
    /// Which of the two is the last change is not certain.
    pub stamps: [String; 2],
}

impl Project {
    pub fn parse(body: &[u8]) -> DriverResult<Self> {
        let length = usize::from(body.u8_at(38)?);
        if body.len() != 39 + length {
            return Err(DriverError::protocol(format!(
                "project information in an unknown layout: {}",
                shown(body)
            )));
        }
        Ok(Self {
            name: text(&body[39..]).unwrap_or_default(),
            version: format!("{}.{}.{}", body[36], body[35], body[34]),
            stamps: [stamp(body.slice(18, 8)?), stamp(body.slice(26, 8)?)],
        })
    }
}

/// Local time of an engineering computer, in plain binary and not BCD. Without a time
/// zone it stays text; what is no date stays bytes.
fn stamp(bytes: &[u8]) -> String {
    match *bytes {
        [
            1..=7,
            second @ 0..=59,
            minute @ 0..=59,
            hour @ 0..=23,
            day @ 1..=31,
            month @ 1..=12,
            low,
            high,
        ] => {
            let year = u16::from_le_bytes([low, high]);
            format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
        }
        _ => hex(bytes),
    }
}

/// Type of the memory card. How an empty slot is reported is not known, so whatever does
/// not fit means that there is nothing to tell.
pub fn memory_card(body: &[u8]) -> Option<String> {
    let length = usize::from(body.u8_at(6).ok()?);
    text(body.slice(7, length).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_that_is_no_date_stays_as_it_is() {
        let good = [3, 0x35, 0x30, 0x0D, 0x0A, 5, 0xE1, 7];
        assert_eq!(stamp(&good), "2017-05-10 13:48:53");
        for (at, value) in [
            (0, 0),
            (0, 8),
            (1, 60),
            (2, 60),
            (3, 24),
            (4, 0),
            (4, 32),
            (5, 13),
        ] {
            let mut bytes = good;
            bytes[at] = value;
            assert_eq!(stamp(&bytes), hex(&bytes));
        }
        assert_eq!(stamp(&[0; 8]), "00 00 00 00 00 00 00 00");
    }
}
