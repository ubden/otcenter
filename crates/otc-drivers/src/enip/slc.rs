//! SLC 500 and MicroLogix: "diagnostic status" and the status file S2.

use Severity::{Fault, Info, Warning};
use otc_core::{Diagnostic, DriverError, DriverResult, RunMode, Severity};

use super::health::{bits, finding};
use crate::net::{Bytes, text};

/// Processors whose answer the manual of 1996 describes: fixed SLC, 5/01, 5/02, 5/03,
/// 5/04 and MicroLogix 1000.
const DESCRIBED: [u8; 6] = [0x1A, 0x18, 0x25, 0x49, 0x5B, 0x58];
/// 5/03 and 5/04 also tell about edits.
const TELLS_EDITS: [u8; 2] = [0x49, 0x5B];
/// Owner of the program when nobody has it open.
const NOBODY: u8 = 0x3F;

pub struct Diagnosis {
    pub processor: Option<String>,
    /// How the processor makes this number is not described.
    pub program_id: Option<u16>,
    pub findings: Vec<Diagnostic>,
    /// Whether the answer had the byte with the state of the file directory.
    pub tells_directory: bool,
}

pub const BAD_DIRECTORY: &str = "06/03 24/0";

impl Diagnosis {
    /// Refuses other layouts, because the files are only read from a processor that has
    /// shown that it is one of this family.
    pub fn parse(d: &[u8]) -> DriverResult<Self> {
        if d.u8_at(1)? != 0xEE {
            return Err(DriverError::Unsupported(
                "the processor does not answer like an SLC 500 or MicroLogix".into(),
            ));
        }
        let kind = d.u8_at(3)?;
        let mut findings = Vec::new();
        if TELLS_EDITS.contains(&kind) {
            findings.extend(edits(d.u8_at(0)?));
        }
        let last = d.get(23).filter(|_| DESCRIBED.contains(&kind));
        if let Some(last) = last {
            if last & 1 == 1 {
                findings.push(finding(
                    Fault,
                    BAD_DIRECTORY,
                    "Programın dosya dizini bozuk",
                    "The file directory of the program is corrupted",
                ));
            }
            let owner = last >> 2;
            if owner != NOBODY {
                findings.push(finding(
                    Info,
                    format!("06/03 24={owner}"),
                    "Program şu anda bir mühendislik yazılımında açık",
                    "The program is open in an engineering software at the moment",
                ));
            }
        }
        Ok(Self {
            processor: d.get(5..16).and_then(text),
            program_id: d.le16(20).ok(),
            findings,
            tells_directory: last.is_some(),
        })
    }
}

/// First byte of the answer, the same on SLC 5/03, 5/04 and PLC-5.
pub fn edits(state: u8) -> Vec<Diagnostic> {
    bits(
        state.into(),
        "06/03 1",
        &[
            (
                6,
                Info,
                "Çevrimiçi değişiklik deneniyor",
                "Online edits are being tested",
            ),
            (
                7,
                Info,
                "İşlemcide tamamlanmamış çevrimiçi değişiklik var",
                "The processor holds unfinished online edits",
            ),
        ],
    )
}

/// Decodes S:0 to S:15.
pub fn status(s: &[u16]) -> (RunMode, Vec<Diagnostic>) {
    let word = |i: usize| s.get(i).copied().unwrap_or(0);
    let halted = word(1) >> 13 & 1 == 1;
    let mode = match word(1) & 0x1F {
        // The mode stays at RUN when a major error stops the program.
        6 | 30 if halted => RunMode::Stop,
        6 => RunMode::Monitor,
        30 => RunMode::Run,
        0 | 1 | 16 | 17 => RunMode::Program,
        3 | 27 => RunMode::Pause,
        _ => RunMode::Unknown,
    };
    let mut found = Vec::new();
    if halted {
        found.push(major_error(word(6)));
    }
    match word(1) & 0x1F {
        0 | 16 => found.push(finding(
            Info,
            "S:1/0-4",
            "Program yükleniyor",
            "A program is being downloaded",
        )),
        7..=9 => found.push(finding(Info, "S:1/0-4", "Test kipi", "Test mode")),
        _ => {}
    }
    found.extend(forces(word(1), 5, 6));
    found.extend(bits(
        word(1),
        "S:1",
        &[(
            14,
            Info,
            "OEM kilidi etkin: program ancak eş projeyle açılır",
            "OEM lock is set: the program opens only with its matching project",
        )],
    ));
    found.extend(bits(
        word(5),
        "S:5",
        &[
            (
                0,
                Warning,
                "Hesaplamada taşma oldu",
                "Overflow in a calculation",
            ),
            (
                2,
                Warning,
                "Bir komutun denetim yazmacında hata",
                "Error in the control register of an instruction",
            ),
            (
                3,
                Warning,
                "Hata altprogramı çalışırken ana hata oluştu",
                "Major error while the fault routine was running",
            ),
            (
                8,
                Info,
                "Program bellek modülünden yüklendi",
                "The program was loaded from the memory module",
            ),
            (
                9,
                Warning,
                "Bellek modülünün parolası uyuşmuyor",
                "The password of the memory module does not match",
            ),
            (11, Warning, "Pil zayıf", "Battery low"),
        ],
    ));
    (mode, found)
}

/// Enabled forces override the program; installed ones wait to be enabled.
pub fn forces(s1: u16, enabled: u8, installed: u8) -> Vec<Diagnostic> {
    let active = (
        enabled,
        Warning,
        "Zorlama (force) etkin",
        "Forces are enabled",
    );
    let waiting = (
        installed,
        Info,
        "Zorlama (force) tanımlı ama etkin değil",
        "Forces are installed but not enabled",
    );
    let shown = if s1 >> enabled & 1 == 1 {
        active
    } else {
        waiting
    };
    bits(s1, "S:1", &[shown])
}

fn major_error(code: u16) -> Diagnostic {
    let (tr, en) = match code {
        0x0016 => (
            "Ana hata: başlangıç koruması",
            "Major error: start-up protection",
        ),
        0x0020 => (
            "Ana hata: tarama sonunda küçük hata biti açık kaldı",
            "Major error: a minor error bit was set at the end of the scan",
        ),
        0x0022 => (
            "Ana hata: bekçi zamanlayıcının (watchdog) süresi aşıldı",
            "Major error: watchdog time exceeded",
        ),
        0x0034 => (
            "Ana hata: zamanlayıcıda negatif değer",
            "Major error: negative value in a timer",
        ),
        _ => (
            "Ana hata, işlemci durdu",
            "Major error, the processor has stopped",
        ),
    };
    finding(Fault, format!("S:6={code:04X}h"), tr, en)
}
