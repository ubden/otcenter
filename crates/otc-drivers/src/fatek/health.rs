//! What the status bits and special registers say about the state of a controller.

use otc_core::{Diagnostic, Metric, Severity, Text};

use super::wire::{FbsRegisters, MRegisters};
use Severity::{Fault, Info, Warning};

type Words = (&'static str, &'static str);
/// Bit number, severity and text.
type Bit = (u32, Severity, Words);

pub const RUN: u8 = 1;
pub const BATTERY: u8 = 1 << 1;
/// Means "ID set" on FBs. For the M series the manual says both that and the opposite.
const ID: u8 = 1 << 5;

const CHECKSUM: Words = ("Program sağlaması bozuk", "Program checksum error");
/// The M series tells this apart from the checksum of the program.
const SYSTEM_CHECKSUM: Words = ("Sistem sağlaması bozuk", "System checksum error");
const WATCHDOG: Words = (
    "Bekçi zamanlayıcının (watchdog) süresi aşıldı",
    "Watchdog timeout",
);
const EMERGENCY: Words = ("Acil durdurma etkin", "Emergency stop active");
const STACK: Words = ("Sistem yığını hatası", "System stack error");
const IMMEDIATE: Words = (
    "Anında G/Ç CPU sınırının dışında",
    "Immediate I/O over the CPU limit",
);
const NOT_OFFERED: Words = (
    "Programda bu CPU'nun desteklemediği bir işlev var",
    "The program uses a function this CPU does not support",
);
const FOREIGN: Words = (
    "PLC kimliği program kimliğiyle uyuşmuyor",
    "The PLC ID does not match the program ID",
);
const MODULES: Words = (
    "Genişleme modülü sayısı fazla",
    "Too many expansion modules",
);
const IO_POINTS: Words = ("G/Ç noktası sayısı fazla", "Too many I/O points");

/// First status byte of commands 40 and 53.
const STATUS: [Bit; 6] = [
    (1, Warning, ("Pil zayıf", "Battery low")),
    (2, Fault, CHECKSUM),
    (3, Info, ("Bellek kartı takılı", "Memory card in use")),
    (4, Fault, WATCHDOG),
    (5, Info, ("Kimlik (ID) ayarlı", "An ID is set")),
    (6, Fault, EMERGENCY),
];

/// R4139. Bits 0, 3 and 6 repeat the status byte, the others describe the hardware.
const FBS_STATUS: [Bit; 7] = [
    (2, Fault, CHECKSUM),
    (4, Fault, WATCHDOG),
    (7, Fault, EMERGENCY),
    (8, Fault, IMMEDIATE),
    (9, Fault, STACK),
    (10, Fault, ("ASIC arızası", "ASIC failure")),
    (11, Fault, NOT_OFFERED),
];

/// R4049 from 1 on.
const STOP_CAUSES: [Words; 10] = [
    NOT_OFFERED,
    FOREIGN,
    CHECKSUM,
    STACK,
    WATCHDOG,
    IMMEDIATE,
    ("Programda söz dizimi hatası", "Syntax error in the program"),
    MODULES,
    IO_POINTS,
    ("Sistem flash CRC hatası", "System flash CRC error"),
];
const FORCED_RUN: u16 = 0xA55A;

/// R35360.
const M_ERRORS: [Bit; 11] = [
    (
        0,
        Fault,
        (
            "Genişleme modülü algılama hatası",
            "Expansion module detection error",
        ),
    ),
    (
        1,
        Fault,
        (
            "Modül yapılandırma dosyası hatalı",
            "Module configuration file error",
        ),
    ),
    (
        2,
        Fault,
        (
            "Modül sayısı projedekinden farklı",
            "The number of modules differs from the project",
        ),
    ),
    (3, Fault, IO_POINTS),
    (4, Warning, ("Bellek kartı geçersiz", "Invalid memory card")),
    (
        5,
        Warning,
        ("Bellek kartı işlem hatası", "Memory card operation error"),
    ),
    (6, Fault, FOREIGN),
    (7, Fault, ("Hareket kuyruğu hatası", "Motion queue error")),
    (8, Fault, ("Hareket taşması", "Motion overflow")),
    (
        9,
        Fault,
        ("Hareket acil durdurması", "Motion emergency stop"),
    ),
    (
        10,
        Warning,
        (
            "Deneme çalıştırması sırasında güç kesilmiş",
            "Power was lost during a trial run",
        ),
    ),
];

/// CPU_STATUS: R35361 with R35362 as the upper word.
const M_STATUS: [Bit; 16] = [
    (2, Fault, SYSTEM_CHECKSUM),
    (
        4,
        Warning,
        (
            "Bekçi zamanlayıcı (watchdog) PLC'yi yeniden başlatmış",
            "The watchdog has restarted the PLC",
        ),
    ),
    (7, Fault, EMERGENCY),
    (8, Fault, MODULES),
    (9, Fault, STACK),
    (11, Fault, NOT_OFFERED),
    (15, Fault, ("Sistem hizmeti hatası", "System service error")),
    (
        18,
        Info,
        (
            "Ana programda parola var",
            "The main program has a password",
        ),
    ),
    (
        19,
        Info,
        ("Alt programda parola var", "A subroutine has a password"),
    ),
    (
        20,
        Info,
        (
            "Program okuma (upload) parolası var",
            "An upload password is set",
        ),
    ),
    (
        21,
        Info,
        (
            "Program yükleme (download) parolası var",
            "A download password is set",
        ),
    ),
    (25, Fault, SYSTEM_CHECKSUM),
    (26, Fault, SYSTEM_CHECKSUM),
    (27, Fault, SYSTEM_CHECKSUM),
    (28, Fault, SYSTEM_CHECKSUM),
    (29, Fault, SYSTEM_CHECKSUM),
];
const STOPPED: &str = "M1912";
const OUTPUTS_OFF: &str = "M1913";

/// Passwords of the main program, of a subroutine and for the upload.
pub const READ_PASSWORDS: u32 = 0b111 << 18;

fn bit_code(source: &str, bit: u32) -> String {
    format!("{source} bit {bit}")
}

fn stop_code(cause: u16) -> String {
    format!("R4049 = {cause}")
}

/// One entry per cause, although a controller tells the same cause in up to three places.
#[derive(Default)]
pub struct Findings {
    pub found: Vec<Diagnostic>,
    /// Codes that nobody could judge, and those that another place already tells.
    pub open: Vec<String>,
}

impl Findings {
    fn add(&mut self, severity: Severity, code: String, (tr, en): Words) {
        if self.found.iter().all(|d| d.text.en != en) {
            self.found.push(Diagnostic {
                severity,
                code,
                text: Text::new(tr, en),
            });
        } else {
            self.open.push(code);
        }
    }

    fn bits(&mut self, source: &str, value: u32, table: &[Bit]) {
        for (bit, severity, words) in table {
            if value >> bit & 1 == 1 {
                self.add(*severity, bit_code(source, *bit), *words);
            }
        }
    }

    fn unread_bits(&mut self, source: &str, table: &[Bit]) {
        let codes = table.iter().map(|(bit, ..)| bit_code(source, *bit));
        self.open.extend(codes);
    }

    pub fn no_fbs_registers(&mut self) {
        self.unread_bits("R4139", &FBS_STATUS);
        let causes = (1..).zip(&STOP_CAUSES);
        self.open.extend(causes.map(|(cause, _)| stop_code(cause)));
    }

    pub fn no_stop_relays(&mut self) {
        self.open.extend([STOPPED, OUTPUTS_OFF].map(String::from));
    }

    pub fn no_m_registers(&mut self) {
        self.unread_bits("R35360", &M_ERRORS);
        self.unread_bits("CPU_STATUS", &M_STATUS);
    }

    pub fn fbs_status(&mut self, status: u8) {
        self.bits("STATUS1", status.into(), &STATUS);
    }

    pub fn m_status(&mut self, status: u8) {
        self.bits("STATUS1", (status & !ID).into(), &STATUS);
    }

    pub fn fbs_registers(&mut self, r: &FbsRegisters, running: bool) {
        self.bits("R4139", r.status.into(), &FBS_STATUS);
        let code = stop_code(r.stop_cause);
        match r.stop_cause {
            0 => {}
            FORCED_RUN => self.add(
                Info,
                "R4049 = A55AH".into(),
                ("RUN'a zorlanmış", "Forced to RUN"),
            ),
            // No document tells what the register holds while the program runs.
            _ if running => {}
            cause => match STOP_CAUSES.get(usize::from(cause) - 1) {
                Some(words) => self.add(Fault, code, *words),
                None => self.add(
                    Info,
                    code,
                    (
                        "Belgelerde yer almayan durma nedeni",
                        "Stop cause that no document lists",
                    ),
                ),
            },
        }
    }

    /// Whether an emergency stop holds the program. The PLC does not enter STOP mode
    /// then, so its RUN bit is no proof that the program runs.
    pub fn halted(&self) -> bool {
        self.found.iter().any(|d| d.text.en == EMERGENCY.1)
    }

    /// Command 40 may not show M1912, the emergency stop.
    pub fn stop_relays(&mut self, [stopped, outputs_off]: [bool; 2]) {
        if stopped {
            self.add(Fault, STOPPED.into(), EMERGENCY);
        }
        if outputs_off {
            self.add(
                Warning,
                OUTPUTS_OFF.into(),
                ("Dış çıkışlar kapatılmış", "External outputs are disabled"),
            );
        }
    }

    pub fn m_registers(&mut self, r: &MRegisters) {
        self.bits("R35360", r.errors.into(), &M_ERRORS);
        self.bits("CPU_STATUS", r.status, &M_STATUS);
    }
}

pub fn scan_times([now, longest, shortest]: [u16; 3]) -> Vec<Metric> {
    [
        ("scan_time", now, "Tarama süresi", "Scan time"),
        (
            "scan_time_min",
            shortest,
            "En kısa tarama süresi",
            "Shortest scan time",
        ),
        (
            "scan_time_max",
            longest,
            "En uzun tarama süresi",
            "Longest scan time",
        ),
    ]
    .into_iter()
    .map(|(id, ms, tr, en)| Metric {
        id: id.into(),
        label: Text::new(tr, en),
        value: ms.into(),
        unit: "ms".into(),
    })
    .collect()
}
