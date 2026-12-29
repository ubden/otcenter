//! What the CPU says about itself, and what may be asked of its family.

use otc_core::{DriverError, DriverResult, Identity};

use crate::net::{Bytes, text};

/// Families that a vendor manual covers. Everything else is only identified and watched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// CS1, CJ1, CJ2 and CJ3: units on a rack.
    Rack,
    /// CP1L and CP1H: terminals on the CPU itself.
    Compact,
    /// Which commands it takes beyond identity and status is not established.
    Cp2e,
    Nj,
    Nx,
    Other,
}

/// Whether A90 to A99 hold the dates of the last change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatesKept {
    Documented,
    /// No manual says so for this model, but the values are checked before use.
    Likely,
    No,
}

pub struct Cpu {
    pub family: Family,
    model: Option<String>,
    reported: Option<String>,
    versions: Vec<String>,
    /// Size of the program area in units of 2048 bytes.
    program_size: u16,
}

impl Cpu {
    /// Decodes the answer to CPU UNIT DATA READ.
    pub fn parse(data: &[u8]) -> DriverResult<Self> {
        let reported = text(data.slice(0, 20)?);
        // Some devices write an underscore, and a CJ3M calls itself CJ2X.
        let model = reported
            .as_ref()
            .map(|m| m.replace('_', "-").replacen("CJ2X-", "CJ3M-", 1));
        Ok(Self {
            family: model.as_deref().map_or(Family::Other, family),
            model,
            reported,
            versions: data
                .slice(20, 20)?
                .split(|b| matches!(b, 0 | b' '))
                .filter_map(text)
                .collect(),
            program_size: data.be16(80)?,
        })
    }

    pub fn identity(&self) -> DriverResult<Identity> {
        let Some(model) = &self.model else {
            return Err(DriverError::Unsupported(
                "CPU returned no identification".into(),
            ));
        };
        let mut id = Identity {
            vendor: Some("Omron".into()),
            model: Some(model.clone()),
            order_code: Some(model.clone()),
            firmware: self.versions.first().cloned(),
            ..Identity::default()
        };
        if let Some(second) = self.versions.get(1) {
            id.extra.insert("internal_version_2".into(), second.clone());
        }
        if let Some(raw) = self.reported.as_ref().filter(|r| *r != model) {
            id.extra.insert("reported_model".into(), raw.clone());
        }
        Ok(id)
    }

    pub fn dates_kept(&self) -> DatesKept {
        let model = self.model.as_deref().unwrap_or_default();
        let after_number = model.split_once("CPU").map_or("", |(_, rest)| {
            rest.trim_start_matches(|c: char| c.is_ascii_digit())
        });
        if !model.starts_with("CS1") && !model.starts_with("CJ1") {
            DatesKept::Likely
        } else if ["CJ1M", "CS1D"].iter().any(|m| model.starts_with(m))
            || after_number.starts_with('H')
        {
            DatesKept::Documented
        } else {
            DatesKept::No
        }
    }

    /// The program ends within this many bytes. An upper bound, not its size.
    pub fn program_limit(&self) -> usize {
        usize::from(self.program_size) * 2048
    }

    /// Refuses everything beyond identity and status where no manual allows it.
    /// An NJ even answers "normal" to commands it does not carry out.
    pub fn require_classic(&self, what: &str) -> DriverResult<()> {
        let why = match self.family {
            Family::Rack | Family::Compact => return Ok(()),
            Family::Nj | Family::Nx => "NJ and NX do not offer it over FINS",
            Family::Cp2e => "it is not established whether a CP2E offers it",
            Family::Other => "this model is not known to offer it",
        };
        Err(DriverError::Unsupported(format!("{what}: {why}")))
    }
}

fn family(model: &str) -> Family {
    let known = [
        ("CS1", Family::Rack),
        ("CJ1", Family::Rack),
        ("CJ2", Family::Rack),
        ("CJ3M", Family::Rack),
        ("CP1L", Family::Compact),
        ("CP1H", Family::Compact),
        ("CP2E", Family::Cp2e),
        ("NJ", Family::Nj),
        ("NX", Family::Nx),
    ];
    known
        .iter()
        .find(|(prefix, _)| model.starts_with(prefix))
        .map_or(Family::Other, |(_, family)| *family)
}

/// A90 to A99.
#[derive(Debug, PartialEq, Eq)]
pub struct ChangeDates {
    /// Last change of the program and of the parameters, as BCD digits in the order
    /// minute, second, day, hour, year, month, weekday.
    pub program: String,
    pub parameters: String,
}

impl ChangeDates {
    /// `None` when the words hold no dates, as in models that use them otherwise.
    pub fn parse(words: &[u8]) -> DriverResult<Option<Self>> {
        let (program, parameters) = (words.slice(0, 8)?, words.slice(8, 8)?);
        let empty = |d: &[u8]| d.iter().all(|b| *b == 0);
        let fits = |d: &[u8]| empty(d) || is_date(d);
        if !fits(program) || !fits(parameters) || empty(&words[..16]) {
            return Ok(None);
        }
        let digits = |d: &[u8]| d.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Some(Self {
            program: digits(program),
            parameters: digits(parameters),
        }))
    }
}

fn is_date(d: &[u8]) -> bool {
    // The seventh byte is not used.
    let limits = [
        (0, 0, 0x59),
        (1, 0, 0x59),
        (2, 1, 0x31),
        (3, 0, 0x23),
        (4, 0, 0x99),
        (5, 1, 0x12),
        (7, 0, 0x06),
    ];
    limits
        .iter()
        .all(|&(at, min, max)| d[at] & 0x0F <= 9 && (min..=max).contains(&d[at]))
}

/// Read locks in A99.
pub struct Locks(u16);

impl Locks {
    pub fn parse(words: &[u8]) -> DriverResult<Self> {
        words.be16(18).map(Self)
    }

    /// Password on the program, or the setting that forbids taking it out of the PLC.
    pub fn whole_program(&self) -> bool {
        self.0 & 0b1001 != 0
    }

    pub fn some_tasks(&self) -> bool {
        self.0 & 0b0010 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu(model: &str) -> Cpu {
        let mut data = vec![0; 92];
        data[..model.len()].copy_from_slice(model.as_bytes());
        Cpu::parse(&data).unwrap()
    }

    #[test]
    fn models_fall_into_the_right_family() {
        for (model, family, dates) in [
            ("CP1L-EL20DR-D", Family::Compact, DatesKept::Likely),
            ("CJ2M-CPU32", Family::Rack, DatesKept::Likely),
            ("CJ2X-CPU33", Family::Rack, DatesKept::Likely),
            ("CS1G_CPU44H", Family::Rack, DatesKept::Documented),
            ("CJ1H-CPU65H-R", Family::Rack, DatesKept::Documented),
            ("CJ1M-CPU12", Family::Rack, DatesKept::Documented),
            ("CS1D-CPU67S", Family::Rack, DatesKept::Documented),
            ("CS1H-CPU67-V1", Family::Rack, DatesKept::No),
            ("CJ1G-CPU45", Family::Rack, DatesKept::No),
        ] {
            let c = cpu(model);
            assert_eq!((c.family, c.dates_kept()), (family, dates), "{model}");
            assert!(c.require_classic("x").is_ok(), "{model}");
        }
        for model in [
            "CP2E-N20DR-D",
            "CP1E-N30DR-A",
            "NJ501-1300",
            "NX102-1200",
            "",
        ] {
            assert!(cpu(model).require_classic("x").is_err(), "{model}");
        }
    }

    #[test]
    fn only_real_dates_count() {
        let words = |program: [u8; 8]| [&program[..], &[0; 12]].concat();
        let date = [0x05, 0x30, 0x29, 0x14, 0x26, 0x12, 0, 2];
        assert!(ChangeDates::parse(&words(date)).unwrap().is_some());
        assert!(ChangeDates::parse(&words([0; 8])).unwrap().is_none());
        for (at, wrong) in [(0, 0x60), (1, 0x5A), (2, 0), (3, 0x24), (5, 0x13), (7, 7)] {
            let mut d = date;
            d[at] = wrong;
            assert!(ChangeDates::parse(&words(d)).unwrap().is_none(), "{d:02X?}");
        }
    }
}
