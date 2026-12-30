//! The status word of the Identity object, and the state of a Micro800.

use Severity::{Fault, Info, Warning};
use otc_core::{Diagnostic, RunMode, Severity, Text};

pub fn finding(severity: Severity, code: impl Into<String>, tr: &str, en: &str) -> Diagnostic {
    Diagnostic {
        severity,
        code: code.into(),
        text: Text::new(tr, en),
    }
}

/// Texts for the bits of one status word that are set.
pub fn bits(word: u16, name: &str, table: &[(u8, Severity, &str, &str)]) -> Vec<Diagnostic> {
    let set = table.iter().filter(|(bit, ..)| word >> bit & 1 == 1);
    set.map(|(bit, severity, tr, en)| finding(*severity, format!("{name}/{bit}"), tr, en))
        .collect()
}

/// These four bits mean the same on every CIP device.
pub fn faults(status: u16) -> Vec<Diagnostic> {
    bits(
        status,
        "Status",
        &[
            (
                8,
                Warning,
                "Küçük hata var, düzelebilir",
                "Minor fault, recoverable",
            ),
            (
                9,
                Warning,
                "Küçük hata var, kendiliğinden düzelmez",
                "Minor fault, not recoverable",
            ),
            (
                10,
                Fault,
                "Ana hata var, düzelebilir",
                "Major fault, recoverable",
            ),
            (
                11,
                Fault,
                "Ana hata var, kendiliğinden düzelmez",
                "Major fault, not recoverable",
            ),
        ],
    )
}

fn major_fault(status: u16) -> bool {
    status & 0x0C00 != 0
}

/// Mode, findings, and the codes that nobody could judge.
pub type Verdict = (RunMode, Vec<Diagnostic>, Vec<String>);

/// The other bits have this meaning only in a Logix controller.
pub fn logix(status: u16) -> Verdict {
    let (state, key) = (status >> 4 & 0xF, status >> 12 & 3);
    let mode = match (state, key) {
        // A major fault stops the program, whatever the other bits still say.
        (6, _) if major_fault(status) => RunMode::Unknown,
        (6, 1) => RunMode::Run,
        // Key in REM: the program can be changed while it runs.
        (6, 3) => RunMode::Monitor,
        (7, _) => RunMode::Program,
        _ => RunMode::Unknown,
    };
    let mut found = faults(status);
    // Only the four bits of the state: the key and the minor faults change the word.
    let code = format!("Status/4-7={state}");
    let mut open = Vec::new();
    match state {
        1 => found.push(finding(
            Warning,
            code,
            "Bellenim güncelleniyor",
            "Firmware update in progress",
        )),
        4 => found.push(finding(
            Fault,
            code,
            "Flash bellek bozuk",
            "Flash memory is bad",
        )),
        // Still faulted, but bit 10 or 11 says it better.
        5 if major_fault(status) => open.push(code),
        5 => found.push(finding(
            Fault,
            code,
            "Denetleyici hata durumunda (Faulted)",
            "The controller is faulted",
        )),
        _ => {}
    }
    match status >> 14 {
        1 => found.push(finding(
            Info,
            "Status/14",
            "Çalışma kipi değişiyor",
            "The mode is changing",
        )),
        2 => found.push(finding(
            Info,
            "Status/15",
            "RUN içinde hata ayıklama kipi",
            "Debug mode while running",
        )),
        _ => {}
    }
    // The number of the fault cannot be read without the program of the controller.
    for d in found.iter_mut().filter(|d| d.severity == Fault) {
        d.text.tr.push_str(". Hata kodunu Studio 5000 gösterir");
        d.text.en.push_str(". Studio 5000 shows the fault code");
    }
    (mode, found, open)
}

/// Attribute 8 of a Micro800, seen on one Micro850 only. 4 and 5 are the general CIP
/// meaning. The status word does not tell RUN from PROGRAM there.
pub fn micro800(state: Option<u8>, status: u16) -> Verdict {
    let mode = match state {
        Some(3) if major_fault(status) => RunMode::Unknown,
        Some(3) => RunMode::Run,
        Some(2) => RunMode::Program,
        _ => RunMode::Unknown,
    };
    let mut found = faults(status);
    let code = |state: u8| format!("State={state}");
    let mut open = Vec::new();
    match state {
        Some(state @ (4 | 5)) if major_fault(status) => open.push(code(state)),
        Some(state @ (4 | 5)) => {
            found.push(finding(Fault, code(state), "Ana hata var", "Major fault"));
        }
        Some(_) => {}
        None => open.extend([4, 5].map(code)),
    }
    (mode, found, open)
}
