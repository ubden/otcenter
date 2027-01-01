//! What differs between the PLC families. A person chooses the family, because the
//! manuals contradict each other on the code that an XGB sends for itself.

use otc_core::{DriverError, DriverResult, Endpoint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Xgk,
    Xgi,
    Xgr,
    /// XBC and XBM, programmed like an XGK.
    Xgb,
    /// The IEC version of the XGB.
    Xec,
}

impl Family {
    pub fn of(ep: &Endpoint) -> DriverResult<Self> {
        let choice = ep.options.get("family").map_or("", |f| f.trim());
        Ok(match choice.to_ascii_lowercase().as_str() {
            "xgk" => Self::Xgk,
            "xgi" => Self::Xgi,
            "xgr" => Self::Xgr,
            "xgb" => Self::Xgb,
            "xec" => Self::Xec,
            other => {
                return Err(DriverError::Precondition(format!(
                    "option family: '{other}' is none of xgk, xgi, xgr, xgb, xec"
                )));
            }
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Xgk => "XGK",
            Self::Xgi => "XGI",
            Self::Xgr => "XGR",
            Self::Xgb => "XGB (XBC/XBM)",
            Self::Xec => "XGB (XEC)",
        }
    }

    /// Refuses data of a PLC that calls itself something else than the person chose.
    pub fn check(self, cpu_code: u8) -> DriverResult<()> {
        if self.agrees_with(cpu_code) {
            return Ok(());
        }
        Err(DriverError::Unsupported(format!(
            "CPU info {cpu_code:02X} does not fit the chosen family {}",
            self.name()
        )))
    }

    /// Whether the header of an answer fits the choice. The manual of the XGB module
    /// lists B0 and B4 but prints A0, the code of an XGK, in its examples.
    pub fn agrees_with(self, cpu_code: u8) -> bool {
        match self {
            Self::Xgk => cpu_code == 0xA0,
            Self::Xgi => cpu_code == 0xA4,
            Self::Xgr => cpu_code == 0xA8,
            Self::Xgb => matches!(cpu_code, 0xB0 | 0xA0),
            Self::Xec => matches!(cpu_code, 0xB4 | 0xA0),
        }
    }

    /// The choice that a code stands for. A0 is open: an XGK sends it, and so do some XGB.
    pub fn told_by(cpu_code: u8) -> Option<&'static str> {
        Some(match cpu_code {
            0xA4 => "xgi",
            0xA8 => "xgr",
            0xB0 => "xgb",
            0xB4 => "xec",
            _ => return None,
        })
    }

    /// The status request is documented for these only.
    pub fn has_status(self) -> bool {
        matches!(self, Self::Xgk | Self::Xgi | Self::Xgr)
    }

    /// Families whose manual gives the flags with their addresses. That of the XGI
    /// lists their names only.
    pub fn has_flag_addresses(self) -> bool {
        matches!(self, Self::Xgk | Self::Xgb | Self::Xec)
    }

    /// Bytes per request. An XGB module takes frames of up to 512 bytes at most.
    pub fn max_bytes(self) -> u16 {
        match self {
            Self::Xgb | Self::Xec => 128,
            _ => 256,
        }
    }

    /// Words of the P area; 0 where inputs and outputs are I and Q instead.
    pub fn p_words(self) -> u16 {
        match self {
            Self::Xgk => 4096,
            Self::Xgb => 1024,
            _ => 0,
        }
    }

    /// Bases with 16 slots each in the I and Q areas; 0 where there is a P area.
    pub fn bases(self) -> u16 {
        match self {
            Self::Xgi | Self::Xgr => 128,
            Self::Xec => 16,
            _ => 0,
        }
    }
}
