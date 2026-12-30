//! PLC-5 with Ethernet: "diagnostic status" and the status file S2.

use Severity::{Fault, Info, Warning};
use otc_core::{Diagnostic, DriverResult, Metric, RunMode, Severity, Text};

use super::{
    health::{bits, finding},
    slc,
};
use crate::net::Bytes;

/// Enhanced and Ethernet processors. The older ones have a status file without the
/// program checksum; that includes 22, the PLC-5/10, although its answer is as long.
const ENHANCED: [u8; 11] = [
    0x15, 0x23, 0x28, 0x29, 0x31, 0x32, 0x33, 0x4A, 0x4B, 0x55, 0x59,
];
/// The answer of these processors up to the time of the last edit.
const FULL: usize = 35;

pub struct Diagnosis {
    pub mode: RunMode,
    pub major_fault: bool,
    /// Time of the last edit; `None` on processors that do not have the longer layout.
    pub edited: Option<String>,
    pub findings: Vec<Diagnostic>,
}

impl Diagnosis {
    pub fn parse(d: &[u8]) -> DriverResult<Self> {
        let state = d.u8_at(0)?;
        let major_fault = state >> 3 & 1 == 1;
        let mode = match state & 7 {
            0 | 4 => RunMode::Program,
            // The program does not go on before the fault is cleared.
            2 | 6 if major_fault => RunMode::Unknown,
            2 => RunMode::Run,
            6 => RunMode::Monitor,
            _ => RunMode::Unknown,
        };
        let mut findings = Vec::new();
        if state & 7 == 5 {
            findings.push(finding(Info, "06/03 1=5", "Test kipi", "Test mode"));
        }
        findings.extend(bits(
            state.into(),
            "06/03 1",
            &[(
                4,
                Info,
                "Program yükleniyor",
                "A program is being downloaded",
            )],
        ));
        findings.extend(slc::edits(state));
        let enhanced = d.u8_at(1)? == 0xEB && ENHANCED.contains(&d.u8_at(2)?);
        let edited = if enhanced && d.len() >= FULL {
            if d.u8_at(16)? != 0 {
                findings.push(finding(
                    Info,
                    "06/03 17",
                    "Bellek koruması etkin",
                    "Memory protection is on",
                ));
            }
            if d.u8_at(17)? != 0 {
                findings.push(finding(Fault, BAD_RAM, "RAM bozuk", "RAM is bad"));
            }
            let part = |i: usize| d.le16(23 + i * 2);
            Some(format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                part(5)?,
                part(4)?,
                part(3)?,
                part(2)?,
                part(1)?,
                part(0)?
            ))
        } else {
            None
        };
        Ok(Self {
            mode,
            major_fault,
            edited,
            findings,
        })
    }
}

/// Bits of S:11 in order.
const MAJOR: [(&str, &str); 16] = [
    ("Program dosyası bozuk", "Corrupted program file"),
    (
        "Merdivende bozuk adres",
        "Corrupted address in a ladder file",
    ),
    ("Programlama hatası", "Programming error"),
    ("SFC hatası", "SFC fault"),
    (
        "Program derlenirken hata",
        "Error while assembling the program",
    ),
    ("Başlangıç koruması", "Start-up protection"),
    ("Çevre birimi hatası", "Peripheral device fault"),
    (
        "Program hata altprogramına atladı",
        "The program jumped to the fault routine",
    ),
    (
        "Bekçi zamanlayıcının (watchdog) süresi aşıldı",
        "Watchdog time exceeded",
    ),
    ("Sistem ayarı yanlış", "System configured wrong"),
    ("Düzelebilir donanım hatası", "Recoverable hardware error"),
    (
        "Ana program (MCP) yok veya türü yanlış",
        "Main program (MCP) missing or of a wrong type",
    ),
    (
        "PII dosyası yok veya merdiven değil",
        "PII file missing or not ladder",
    ),
    (
        "STI dosyası yok veya merdiven değil",
        "STI file missing or not ladder",
    ),
    (
        "Hata altprogramı yok veya merdiven değil",
        "Fault routine missing or not ladder",
    ),
    (
        "Hata merdiven olmayan bir dosyada",
        "Fault in a file that is not ladder",
    ),
];

/// Whether the processor has worked out S:57.
pub fn has_checksum(s: &[u16]) -> bool {
    s.get(1).is_some_and(|w| w >> 13 & 1 == 1)
}

const BAD_RAM: &str = "06/03 18";
pub const UNNAMED_FAULT: &str = "06/03 1/3";

pub fn unnamed_fault() -> Diagnostic {
    finding(Fault, UNNAMED_FAULT, "Ana hata var", "Major fault")
}

/// Faults and warnings that only the longer answer and the status file tell.
pub fn unread() -> impl Iterator<Item = String> {
    let major = (0..MAJOR.len()).map(|bit| format!("S:11/{bit}"));
    major.chain([BAD_RAM, "S:1/0", "S:1/8", "S:10/0"].map(String::from))
}

/// Decodes S:0 to S:14.
pub fn status(s: &[u16]) -> (Vec<Diagnostic>, Vec<Metric>) {
    let word = |i: usize| s.get(i).copied().unwrap_or(0);
    let place = format!("{}, {}:{}", word(12), word(13), word(14));
    let mut found: Vec<_> = (0u8..)
        .zip(MAJOR)
        .filter(|(bit, _)| word(11) >> bit & 1 == 1)
        .map(|(bit, (tr, en))| Diagnostic {
            severity: Fault,
            code: format!("S:11/{bit}"),
            text: Text::new(
                format!("{tr} (kod, dosya:basamak {place})"),
                format!("{en} (code, file:rung {place})"),
            ),
        })
        .collect();
    found.extend(bits(
        word(1),
        "S:1",
        &[
            (
                0,
                Warning,
                "Açılışta RAM sağlaması bozuktu",
                "The RAM checksum was invalid at power-up",
            ),
            (
                11,
                Info,
                "Çevrimiçi programlama yapılıyor",
                "Online programming in progress",
            ),
        ],
    ));
    found.extend(slc::forces(word(1), 8, 9));
    let battery = (
        0,
        Warning,
        "Pil zayıf, 1-2 gün içinde değiştirin",
        "Battery low, replace within 1-2 days",
    );
    found.extend(bits(word(10), "S:10", &[battery]));
    let time = |id: &str, value: u16, tr: &str, en: &str| Metric {
        id: id.into(),
        label: Text::new(tr, en),
        value: value.into(),
        unit: "ms".into(),
    };
    let metrics = vec![
        time(
            "scan_last",
            word(8),
            "Tarama süresi, son",
            "Scan time, last",
        ),
        time(
            "scan_longest",
            word(9),
            "Tarama süresi, en uzun",
            "Scan time, longest",
        ),
    ];
    (found, metrics)
}
