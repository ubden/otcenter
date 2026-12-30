//! Operating mode and errors from CPU UNIT STATUS READ.

use otc_core::{Diagnostic, DriverResult, RunMode, Severity, Text};

use super::cpu::Family;
use crate::net::{Bytes, text};

/// The mode is only the wish; a fatal error stops the program without changing it.
/// A program that is executed in PROGRAM mode is a contradiction: calling it stopped
/// could send somebody to a machine that runs.
pub fn mode(status: &[u8]) -> DriverResult<RunMode> {
    let running = status.u8_at(0)? & 1 == 1;
    Ok(match (status.u8_at(1)?, running) {
        (0x00, false) => RunMode::Program,
        (0x02, true) => RunMode::Monitor,
        (0x04, true) => RunMode::Run,
        (0x02 | 0x04, false) => RunMode::Stop,
        _ => RunMode::Unknown,
    })
}

struct Fault {
    bit: u8,
    /// First and last error code of each group that belongs to the bit.
    codes: &'static [(u16, u16)],
    tr: &'static str,
    en: &'static str,
}

const fn fault(bit: u8, codes: &'static [(u16, u16)], tr: &'static str, en: &'static str) -> Fault {
    Fault { bit, codes, tr, en }
}

const FALS: u16 = 0xC100;
const FAL: u16 = 0x4100;

/// Same layout as A401.
const FATAL: [Fault; 9] = [
    fault(15, &[(0x80F1, 0x80F1)], "Bellek hatası", "Memory error"),
    fault(
        14,
        &[(0x80C0, 0x80C7), (0x80CE, 0x80CF)],
        "G/Ç veri yolu hatası",
        "I/O bus error",
    ),
    fault(
        13,
        &[(0x80E9, 0x80EA)],
        "Birim veya raf numarası çakışıyor",
        "Duplicate unit or rack number",
    ),
    fault(
        12,
        &[(0x82F0, 0x82F0)],
        "İç kartta ağır hata",
        "Fatal inner board error",
    ),
    fault(
        11,
        &[(0x80E1, 0x80E1)],
        "Çok fazla G/Ç noktası var",
        "Too many I/O points",
    ),
    fault(
        10,
        &[(0x80E0, 0x80E0)],
        "G/Ç ayarı hatası",
        "I/O setting error",
    ),
    fault(9, &[(0x80F0, 0x80F0)], "Program hatası", "Program error"),
    fault(
        8,
        &[(0x809F, 0x809F)],
        "Çevrim süresi aşıldı",
        "Cycle time exceeded",
    ),
    fault(
        6,
        &[(0xC101, 0xC2FF)],
        "Program FALS ile durdurdu",
        "Stopped by FALS in the program",
    ),
];

/// Same layout as A402.
const NON_FATAL: [Fault; 14] = [
    fault(
        15,
        &[(0x4101, 0x42FF)],
        "Program FAL bildirdi",
        "FAL raised by the program",
    ),
    fault(
        14,
        &[(0x0003, 0x0003), (0x0010, 0x0011), (0x0600, 0x060F)],
        "Yedekli çalışma hatası",
        "Duplex error",
    ),
    fault(
        13,
        &[(0x008B, 0x008B)],
        "Kesme görevi hatası",
        "Interrupt task error",
    ),
    fault(
        12,
        &[(0x009A, 0x009A)],
        "Temel G/Ç birimi hatası",
        "Basic I/O unit error",
    ),
    fault(
        10,
        &[(0x009B, 0x009B)],
        "PLC ayarı hatası",
        "PLC setup error",
    ),
    fault(
        9,
        &[(0x00E7, 0x00E7)],
        "G/Ç tablosu takılı birimlerle uyuşmuyor",
        "I/O table does not match the mounted units",
    ),
    fault(
        8,
        &[(0x02F0, 0x02F0)],
        "İç kart hatası",
        "Inner board error",
    ),
    fault(
        7,
        &[(0x0200, 0x020F)],
        "CPU bus birimi hatası",
        "CPU bus unit error",
    ),
    fault(
        6,
        &[(0x0300, 0x035F)],
        "Özel G/Ç birimi hatası",
        "Special I/O unit error",
    ),
    fault(
        5,
        &[(0x00A0, 0x00A1)],
        "SYSMAC BUS hatası",
        "SYSMAC BUS error",
    ),
    fault(
        4,
        &[(0x00F7, 0x00F7)],
        "Pil zayıf veya yok",
        "Battery low or missing",
    ),
    fault(
        3,
        &[(0x0400, 0x040F)],
        "CPU bus birimi ayarı hatası",
        "CPU bus unit setting error",
    ),
    fault(
        2,
        &[(0x0500, 0x055F)],
        "Özel G/Ç birimi ayarı hatası",
        "Special I/O unit setting error",
    ),
    fault(0, &[], "Diğer hata", "Other non-fatal error"),
];

/// Error codes without a bit of their own.
const WITHOUT_BIT: [u16; 4] = [0x008A, 0x00D1, 0x00D2, 0x00F1];

/// The CPU gives the code of the most serious error only. When a worse one comes, the code
/// of the others is gone but their bits stay on: then nobody knows which errors of such a
/// bit are over.
pub fn unjudged(family: Family, status: &[u8]) -> DriverResult<Vec<String>> {
    let mut open = Vec::new();
    if matches!(family, Family::Nj | Family::Nx) {
        return Ok(open);
    }
    for (word, name, table) in [
        (status.be16(2)?, "A401", &FATAL[..]),
        (status.be16(4)?, "A402", &NON_FATAL[..]),
    ] {
        for bit in (0..16u8).filter(|bit| word >> bit & 1 == 1) {
            open.push(format!("{name}.{bit:02}"));
            let known = table.iter().filter(|f| f.bit == bit);
            let codes = known.flat_map(|f| f.codes).flat_map(|(a, b)| *a..=*b);
            open.extend(codes.map(|code| format!("{code:04X}")));
        }
    }
    if status.be16(4)? & 1 == 1 {
        open.extend(WITHOUT_BIT.map(|code| format!("{code:04X}")));
    }
    Ok(open)
}

pub fn findings(family: Family, status: &[u8]) -> DriverResult<Vec<Diagnostic>> {
    let (fatal, non_fatal) = (status.be16(2)?, status.be16(4)?);
    let mut found = Vec::new();
    if status.u8_at(0)? & 0x80 != 0 {
        found.push(Diagnostic {
            severity: Severity::Info,
            code: "STANDBY".into(),
            text: Text::new("CPU beklemede", "CPU is on standby"),
        });
    }
    if matches!(family, Family::Nj | Family::Nx) {
        found.extend(summary(fatal, non_fatal));
        return Ok(found);
    }
    // The code names only the most serious error; the bits name all of them.
    let code = status.be16(8)?;
    let message = text(status.slice(10, 16)?);
    let mut code_used = code == 0;
    for (word, name, severity, table) in [
        (fatal, "A401", Severity::Fault, &FATAL[..]),
        (non_fatal, "A402", Severity::Warning, &NON_FATAL[..]),
    ] {
        for bit in (0..16u8).rev().filter(|bit| word >> bit & 1 == 1) {
            let known = table.iter().find(|f| f.bit == bit);
            let named =
                known.is_some_and(|f| f.codes.iter().any(|(a, b)| (*a..=*b).contains(&code)));
            code_used |= named;
            let mut text = known.map_or_else(
                || {
                    Text::new(
                        "Belgede tanımsız hata biti",
                        "Error bit without a description",
                    )
                },
                |f| Text::new(f.tr, f.en),
            );
            if named {
                add_fal_details(&mut text, code, message.as_deref());
            }
            found.push(Diagnostic {
                severity,
                code: if named {
                    format!("{code:04X}")
                } else {
                    format!("{name}.{bit:02}")
                },
                text,
            });
        }
    }
    if !code_used {
        found.push(Diagnostic {
            severity: if fatal != 0 {
                Severity::Fault
            } else {
                Severity::Warning
            },
            code: format!("{code:04X}"),
            text: match code {
                0x008A => Text::new("Yerleşik analog G/Ç hatası", "Built-in analog I/O error"),
                0x00D1 | 0x00D2 => Text::new("Seçenek kartı hatası", "Option board error"),
                0x00F1 => Text::new("Flash bellek hatası", "Flash memory error"),
                _ => Text::new(
                    "CPU'nun bildirdiği en ağır hata",
                    "Most serious error reported by the CPU",
                ),
            },
        });
    }
    Ok(found)
}

/// Programmers number their own alarms and can add a message of 16 characters.
fn add_fal_details(text: &mut Text, code: u16, message: Option<&str>) {
    let (name, number) = match code {
        0x4101..=0x42FF => ("FAL", code - FAL),
        0xC101..=0xC2FF => ("FALS", code - FALS),
        _ => return,
    };
    let details = match message {
        Some(m) => format!(" ({name} {number}: {m})"),
        None => format!(" ({name} {number})"),
    };
    text.tr.push_str(&details);
    text.en.push_str(&details);
}

/// NJ and NX only tell that there is an error of a class, in place of the bits. Both words
/// hold the same number, so the class belongs to the code.
fn summary(fatal: u16, non_fatal: u16) -> impl Iterator<Item = Diagnostic> {
    [
        (
            fatal,
            "major",
            Severity::Fault,
            Text::new("Ağır hata (major fault)", "Major fault"),
        ),
        (
            non_fatal,
            "minor",
            Severity::Warning,
            Text::new(
                "Kısmi veya hafif hata (partial/minor fault)",
                "Partial or minor fault",
            ),
        ),
    ]
    .into_iter()
    .filter(|(word, ..)| *word != 0)
    .map(|(word, class, severity, text)| Diagnostic {
        severity,
        code: format!("{word:04X}.{class}"),
        text,
    })
}
