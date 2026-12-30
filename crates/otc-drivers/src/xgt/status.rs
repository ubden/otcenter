//! Meaning of the mode, error and warning flags.

use otc_core::{Diagnostic, DriverError, DriverResult, RunMode, Severity, Text};

use super::family::Family;
use crate::net::Bytes;

const RUN: u32 = 1;
const STOP: u32 = 2;
const ERROR: u32 = 4;
const DEBUG: u32 = 8;
const STOPPED_BY_ERROR: u32 = STOP | ERROR;

/// What the header of every answer, even of a refusal, tells about the CPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuInfo {
    /// Meant to name the family, see [`Family::agrees_with`].
    pub code: u8,
    pub word: u16,
}

impl CpuInfo {
    pub fn is_standby(self) -> bool {
        self.word & 0x40 != 0
    }

    pub fn has_error(self) -> bool {
        self.word & 0x80 != 0
    }

    /// RUN, STOP, ERROR and DEBUG in the order of [`Flags::mode_bits`]. The field has a
    /// fifth bit without a meaning; with it set, the mode is not one we know.
    pub fn mode_bits(self) -> u32 {
        u32::from(self.word >> 8 & 0x1F)
    }

    /// Header and flags of one answer should tell the same. An empty header tells nothing.
    pub fn contradicts(self, mode_of_flags: RunMode) -> Option<Diagnostic> {
        let differs = self.mode_bits() != 0 && mode(self.mode_bits()) != mode_of_flags;
        differs.then(|| Diagnostic {
            severity: Severity::Info,
            code: "PLC info mode".into(),
            text: Text::new(
                format!(
                    "PLC çalışma durumunu aynı yanıtta iki farklı şekilde bildiriyor (PLC info {:04X}); durum bilinmiyor sayıldı.",
                    self.word
                ),
                format!(
                    "The PLC tells two different operating modes in one answer (PLC info {:04X}); the mode is taken as unknown.",
                    self.word
                ),
            ),
        })
    }

    /// The one finding the header can give. The word also holds the mode and the position
    /// of the CPU, so it is no part of the code.
    pub fn finding(self) -> Option<Diagnostic> {
        (self.has_error() || self.mode_bits() & ERROR != 0).then(|| Diagnostic {
            severity: Severity::Fault,
            code: Self::ERROR_CODE.into(),
            text: Text::new(
                format!("CPU hata bildiriyor (PLC info {:04X})", self.word),
                format!("The CPU reports an error (PLC info {:04X})", self.word),
            ),
        })
    }

    pub const ERROR_CODE: &str = "PLC info error";
}

/// Codes of all flags, for the case that the flags cannot be trusted.
pub fn unread_flags() -> impl Iterator<Item = String> {
    ["_SYS_STATE", "_CNF_ER", "_CNF_WAR"]
        .into_iter()
        .flat_map(|word| (0..32).map(move |bit| flag_code(word, bit)))
}

fn flag_code(word: &str, bit: u32) -> String {
    format!("{word} bit {bit}")
}

pub fn mode(bits: u32) -> RunMode {
    match bits {
        RUN => RunMode::Run,
        STOP | ERROR | STOPPED_BY_ERROR => RunMode::Stop,
        DEBUG => RunMode::Program,
        // None at all, or several that exclude each other.
        _ => RunMode::Unknown,
    }
}

/// `_SYS_STATE`, `_CNF_ER` and `_CNF_WAR`: F0 to F5, and part of the status answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags {
    pub state: u32,
    pub errors: u32,
    pub warnings: u32,
}

impl Flags {
    pub fn parse(data: &[u8]) -> DriverResult<Self> {
        Ok(Self {
            state: data.le32(0)?,
            errors: data.le32(4)?,
            warnings: data.le32(8)?,
        })
    }

    pub fn mode_bits(self) -> u32 {
        self.state & 0xF
    }

    pub fn findings(self, family: Family) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        for bit in set_bits(self.state) {
            if let Some((severity, tr, en)) = state_text(bit) {
                found.push(diagnostic("_SYS_STATE", bit, severity, Text::new(tr, en)));
            }
        }
        for bit in set_bits(self.errors) {
            let text = error_text(family, bit).unwrap_or_else(|| unknown(bit));
            found.push(diagnostic("_CNF_ER", bit, Severity::Fault, text));
        }
        for bit in set_bits(self.warnings) {
            let text = warning_text(family, bit).unwrap_or_else(|| unknown(bit));
            let severity = match bit {
                7 => Severity::Info,
                _ => Severity::Warning,
            };
            found.push(diagnostic("_CNF_WAR", bit, severity, text));
        }
        found
    }
}

/// The answer to the status request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub cpu_type: u16,
    pub flags: Flags,
    pub version: u16,
}

impl Status {
    pub fn parse(data: &[u8]) -> DriverResult<Self> {
        if data.len() != 24 {
            return Err(DriverError::Unsupported(format!(
                "status with {} bytes has an unknown layout",
                data.len()
            )));
        }
        Ok(Self {
            cpu_type: data.le16(4)?,
            flags: Flags::parse(data.slice(8, 12)?)?,
            version: data.le16(20)?,
        })
    }

    /// `0350` stands for 3.50. The manual does not say whether the digits are decimal,
    /// so a code with other digits stays a code.
    pub fn firmware(&self) -> Option<String> {
        let digits = format!("{:04X}", self.version);
        let (major, minor) = digits.split_at(2);
        let major: u8 = major.parse().ok()?;
        minor.parse::<u8>().ok()?;
        Some(format!("{major}.{minor}"))
    }
}

fn set_bits(word: u32) -> impl Iterator<Item = u32> {
    (0..32).filter(move |bit| word >> bit & 1 == 1)
}

fn diagnostic(word: &str, bit: u32, severity: Severity, text: Text) -> Diagnostic {
    Diagnostic {
        severity,
        code: flag_code(word, bit),
        text,
    }
}

fn unknown(bit: u32) -> Text {
    Text::new(
        format!("Bilinmeyen bit {bit}"),
        format!("Unknown bit {bit}"),
    )
}

/// Only what a technician should know. Bit 11 is left out because the manuals
/// contradict each other on it.
fn state_text(bit: u32) -> Option<(Severity, &'static str, &'static str)> {
    use Severity::*;
    Some(match bit {
        2 => (Fault, "CPU ERROR durumunda", "The CPU is in ERROR state"),
        8 => (
            Info,
            "Çalışırken program değişikliği indiriliyor",
            "Online edit is being downloaded",
        ),
        9 => (
            Info,
            "Çalışırken program değişikliği işleniyor",
            "Online edit is being processed",
        ),
        10 => (
            Info,
            "Çalışırken program değişikliği tamamlandı",
            "Online edit is done",
        ),
        12 => (
            Info,
            "Çalışma kipi anahtarla değiştirildi",
            "Mode was changed with the key switch",
        ),
        13 => (
            Info,
            "Çalışma kipi yerel XG5000 ile değiştirildi",
            "Mode was changed by a local XG5000",
        ),
        14 => (
            Info,
            "Çalışma kipi uzak XG5000 ile değiştirildi",
            "Mode was changed by a remote XG5000",
        ),
        15 => (
            Info,
            "Çalışma kipi haberleşme üzerinden değiştirildi",
            "Mode was changed over a communication module",
        ),
        16 => (Warning, "Zorlanmış giriş var", "Inputs are forced"),
        17 => (Warning, "Zorlanmış çıkış var", "Outputs are forced"),
        18 => (
            Warning,
            "Bir G/Ç modülü devre dışı bırakılmış (I/O skip)",
            "An I/O module is skipped (I/O skip)",
        ),
        19 => (
            Warning,
            "Bir modülün hataları yok sayılıyor (error mask)",
            "Errors of a module are ignored (error mask)",
        ),
        21 => (
            Fault,
            "Program STOP işleviyle durdu",
            "Stopped by the STOP function of the program",
        ),
        22 => (
            Fault,
            "Program ESTOP işleviyle durdu",
            "Stopped by the ESTOP function of the program",
        ),
        _ => return None,
    })
}

fn error_text(family: Family, bit: u32) -> Option<Text> {
    let listed = match bit {
        0 | 3 | 15 => !matches!(family, Family::Xgb | Family::Xec),
        // Only in the present XGK manual.
        7 | 17..=20 => family == Family::Xgk,
        _ => true,
    };
    let (tr, en) = match bit {
        0 => ("CPU arızası", "CPU error"),
        1 => ("Modül türü uyuşmuyor", "Module type mismatch"),
        2 => ("Modül söküldü", "Module detached"),
        3 => ("Sigorta attı", "Fuse blown"),
        4 => (
            "G/Ç modülü okuma/yazma hatası",
            "I/O module read/write error",
        ),
        5 => (
            "Özel modül ya da haberleşme modülü arabirim hatası",
            "Special or communication module interface error",
        ),
        6 => ("Dış cihazda ağır hata", "External device heavy fault"),
        7 => ("Yürütme alanı aşıldı", "Execution area exceeded"),
        8 => ("Temel parametre hatası", "Basic parameter error"),
        9 => ("G/Ç parametre hatası", "I/O parameter error"),
        10 => (
            "Özel modül parametre hatası",
            "Special module parameter error",
        ),
        11 => (
            "Haberleşme parametre hatası",
            "Communication parameter error",
        ),
        12 => ("Program hatası", "Program error"),
        13 => ("Program kodu hatası", "Program code error"),
        14 => ("Sistem bekçisi süreyi aştı", "System watchdog"),
        15 => ("Taban güç hatası", "Base power error"),
        16 => ("Tarama bekçisi süreyi aştı", "Scan watchdog"),
        17 => ("Taban bilgisi hatası", "Base information error"),
        18 => ("Zamanlayıcı dizini hatası", "Timer index error"),
        19 => ("Derleme hatası", "Compile error"),
        20 => ("İşlem hatası", "Operation error"),
        _ => return None,
    };
    listed.then(|| Text::new(tr, en))
}

fn warning_text(family: Family, bit: u32) -> Option<Text> {
    let listed = match family {
        Family::Xgb => matches!(bit, 1 | 3 | 6 | 8 | 9 | 20..=22 | 28),
        Family::Xec => matches!(bit, 0..=6 | 8 | 9 | 20..=22 | 28),
        Family::Xgk => true,
        // Only in the present XGK manual.
        Family::Xgi | Family::Xgr => bit != 31,
    };
    let (tr, en) = match bit {
        0 => ("Saat verisi hatalı", "Clock data error"),
        1 => ("Veri yedeği hatalı", "Data backup error"),
        2 => ("Sıcak başlatma olanaksız", "Hot restart impossible"),
        3 => ("Olağandışı kapanma", "Abnormal shutdown"),
        4 => ("Görev çakışması", "Task collision"),
        5 => ("Pil zayıf", "Battery low"),
        6 => ("Dış cihazda hafif hata", "External device light fault"),
        7 => ("Günlük belleği dolu", "Log memory full"),
        8..=19 => {
            let n = bit - 7;
            let text = Text::new(
                format!("Yüksek hızlı bağlantı {n} hatası"),
                format!("High-speed link {n} error"),
            );
            return listed.then_some(text);
        }
        20..=27 => {
            let n = bit - 19;
            let text = Text::new(format!("P2P {n} hatası"), format!("P2P {n} error"));
            return listed.then_some(text);
        }
        28 => ("Sabit çevrim hatası", "Fixed cycle error"),
        31 => (
            "EtherNet/IP etiket bilgisi hatası",
            "EtherNet/IP tag information error",
        ),
        _ => return None,
    };
    listed.then(|| Text::new(tr, en))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clear_mode_is_told() {
        let modes: Vec<_> = (0..16).map(mode).collect();
        for (bits, expected) in modes.iter().enumerate() {
            let wanted = match bits {
                1 => RunMode::Run,
                2 | 4 | 6 => RunMode::Stop,
                8 => RunMode::Program,
                _ => RunMode::Unknown,
            };
            assert_eq!(*expected, wanted, "{bits:04b}");
        }
    }

    #[test]
    fn the_header_may_overrule_a_mode() {
        let header = |word| CpuInfo { code: 0xB0, word };
        assert_eq!(header(0x0100).contradicts(RunMode::Run), None);
        // ERROR alone and STOP with ERROR are both a stopped PLC.
        assert_eq!(header(0x0480).contradicts(RunMode::Stop), None);
        assert_eq!(header(0x0011).contradicts(RunMode::Run), None);
        // STOP, DEBUG, and RUN with the bit that has no meaning.
        for word in [0x0200, 0x0800, 0x1100] {
            assert!(
                header(word).contradicts(RunMode::Run).is_some(),
                "{word:04X}"
            );
        }
    }

    #[test]
    fn a_version_is_shown_only_when_it_reads_as_one() {
        let of = |version| {
            Status {
                cpu_type: 0,
                flags: Flags::parse(&[0; 12]).unwrap(),
                version,
            }
            .firmware()
        };
        assert_eq!(of(0x0350).as_deref(), Some("3.50"));
        assert_eq!(of(0x1205).as_deref(), Some("12.05"));
        assert_eq!(of(0x035A), None);
    }
}
