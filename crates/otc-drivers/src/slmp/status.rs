//! Operating state, errors and scan time from special relays (SM) and registers (SD).
//! Which family stores what where: docs/protokol/slmp.md, sections 3.2 and 3.3.

use otc_core::*;

use super::Family;

pub struct Status {
    pub family: Family,
    /// SM0 to SM415 in words of 16.
    pub relays: Vec<u16>,
    /// From SD0: last error, its time and, except on Q and L, the present errors.
    pub errors: Vec<u16>,
    /// SD200 to SD203: switch position in the first, operating state in the last.
    pub operation: Vec<u16>,
    /// SD520 to SD527.
    pub scan: Vec<u16>,
    /// SM8000 of the FX5, on while the program runs.
    pub run_monitor: Option<bool>,
}

fn word(words: &[u16], i: usize) -> u16 {
    words.get(i).copied().unwrap_or(0)
}

fn info(code: &str, tr: &str, en: &str) -> Diagnostic {
    Diagnostic {
        severity: Severity::Info,
        code: code.into(),
        text: Text::new(tr, en),
    }
}

impl Status {
    fn relay(&self, n: usize) -> bool {
        word(&self.relays, n / 16) >> (n % 16) & 1 == 1
    }

    /// The STOP and PAUSE contacts decide. A second source that disagrees makes the
    /// state unknown instead of picking one of the two.
    fn mode(&self) -> RunMode {
        let mode = match (self.relay(203), self.relay(204)) {
            // Both are 0 as well where these numbers mean something else, so RUN also
            // takes SM400, the relay that is always on.
            (false, false) if self.relay(400) => RunMode::Run,
            (true, false) => RunMode::Stop,
            (false, true) => RunMode::Pause,
            _ => RunMode::Unknown,
        };
        let confirmed = match self.family {
            // The FX5 manual leaves open whether SD203 holds numbers or bits.
            Family::Fx5 => match mode {
                RunMode::Run => self.run_monitor == Some(true),
                RunMode::Stop => self.run_monitor == Some(false),
                _ => true,
            },
            family => {
                mode == match word(&self.operation, 3) & 0xF {
                    0 => RunMode::Run,
                    1 if family == Family::Ql => RunMode::Run,
                    2 => RunMode::Stop,
                    3 => RunMode::Pause,
                    _ => RunMode::Unknown,
                }
            }
        };
        if confirmed { mode } else { RunMode::Unknown }
    }

    pub fn report(&self) -> HealthReport {
        let mode = self.mode();
        let mut findings = self.errors(mode);
        findings.extend(self.battery());
        findings.extend(self.reason(mode));
        // The flag alone has a code only while no error is named; it is still on then.
        let named = self.relay(0) && word(&self.errors, 0) != 0;
        HealthReport::assess(mode, findings, self.scan_times())
            .unjudged(named.then(|| "SM0".into()))
    }

    /// Q and L manuals list errors in decimal, the others in hexadecimal.
    fn code(&self, code: u16) -> String {
        match self.family {
            Family::Ql => code.to_string(),
            _ => format!("{code:04X}H"),
        }
    }

    fn errors(&self, mode: RunMode) -> Vec<Diagnostic> {
        let last = word(&self.errors, 0);
        let severity = |code| match mode {
            // A weak battery does not stop the CPU, so somebody else has.
            RunMode::Stop if !self.is_battery(code) => Severity::Fault,
            _ => Severity::Warning,
        };
        let mut found = Vec::new();
        let present: Vec<u16> = (10..26)
            .map(|i| word(&self.errors, i))
            .filter(|c| *c != 0)
            .collect();
        if last != 0 {
            let (tr, en) = self.meaning(last);
            let (tr_time, en_time) = self.time().unwrap_or_default();
            let code = self.code(last);
            let stands = self.relay(0) || mode == RunMode::Stop || present.contains(&last);
            // The register keeps an error that is over. Under the same code the warning
            // would never end.
            let (severity, code) = match stands {
                true => (severity(last), code),
                false => (Severity::Info, format!("SD0 = {code}")),
            };
            found.push(Diagnostic {
                severity,
                code,
                text: Text::new(
                    format!("Son kaydedilen hata{tr_time}: {tr}"),
                    format!("Last recorded error{en_time}: {en}"),
                ),
            });
        } else if self.relay(0) {
            found.push(Diagnostic {
                severity: Severity::Warning,
                code: "SM0".into(),
                text: Text::new(
                    "Hata bayrağı açık, hata kodu yok",
                    "The error flag is set without an error code",
                ),
            });
        }
        for code in present.into_iter().filter(|c| *c != last) {
            let (tr, en) = self.meaning(code);
            found.push(Diagnostic {
                severity: severity(code),
                code: self.code(code),
                text: Text::new(format!("Süren hata: {tr}"), format!("Present error: {en}")),
            });
        }
        found
    }

    fn is_battery(&self, code: u16) -> bool {
        matches!(
            (self.family, code),
            (Family::Ql, 1600) | (Family::Fx5, 0x1090)
        )
    }

    fn meaning(&self, code: u16) -> (&'static str, &'static str) {
        match (self.family, code) {
            _ if self.is_battery(code) => ("pil", "battery"),
            (Family::Fx5, 0x1080) => (
                "veri belleğine çok fazla yazıldı",
                "too many writes to the data memory",
            ),
            (Family::Fx5, 0x1130) => ("IP adresi çakışıyor", "IP address conflict"),
            (Family::Fx5, 0x1800) => ("uyarıcı (F) açık", "an annunciator (F) is on"),
            (Family::Fx5, 0x1810 | 0x1811) => ("işlem hatası", "operation error"),
            (Family::Fx5, 0x1900) => ("sabit tarama süresi aşıldı", "constant scan time exceeded"),
            (Family::Fx5, 0x2120 | 0x2121) => ("bellek kartı", "memory card"),
            _ => (
                "anlamı için CPU kılavuzuna bakın",
                "see the manual of the CPU",
            ),
        }
    }

    /// Time of the last error in both languages. Q and L give the year in two digits,
    /// so no century is added.
    fn time(&self) -> Option<(String, String)> {
        let sd = |i| word(&self.errors, i);
        let (year, [month, day, hour, minute, second]) = if self.family == Family::Ql {
            let bcd = |v: u16| {
                let (tens, ones) = (v >> 4 & 0xF, v & 0xF);
                (tens < 10 && ones < 10).then_some(tens * 10 + ones)
            };
            let year = format!("{:02}", bcd(sd(1) >> 8)?);
            let rest = [
                bcd(sd(1) & 0xFF)?,
                bcd(sd(2) >> 8)?,
                bcd(sd(2) & 0xFF)?,
                bcd(sd(3) >> 8)?,
                bcd(sd(3) & 0xFF)?,
            ];
            (year, rest)
        } else {
            (sd(1).to_string(), [sd(2), sd(3), sd(4), sd(5), sd(6)])
        };
        let real = (1..=12).contains(&month)
            && (1..=31).contains(&day)
            && hour < 24
            && minute < 60
            && second < 60;
        real.then(|| {
            let clock = format!("{hour:02}:{minute:02}:{second:02}");
            (
                format!(" ({day:02}.{month:02}.{year} {clock})"),
                format!(" ({year}-{month:02}-{day:02} {clock})"),
            )
        })
    }

    /// SM52 shows the present state, SM51 stays on after the battery has recovered.
    fn battery(&self) -> Option<Diagnostic> {
        if self.relay(52) {
            return Some(Diagnostic {
                severity: Severity::Warning,
                ..info("SM52", "Pil gerilimi düşük", "Battery voltage is low")
            });
        }
        self.relay(51).then(|| {
            info(
                "SM51",
                "Pil gerilimi daha önce düşmüş",
                "Battery voltage has been low before",
            )
        })
    }

    /// Why the program does not run, where a document describes it.
    fn reason(&self, mode: RunMode) -> Option<Diagnostic> {
        let state = word(&self.operation, 3);
        match self.family {
            Family::Ql if mode == RunMode::Run && state & 0xF == 1 => Some(info(
                "SD203",
                "Program adım adım çalışıyor (STEP-RUN)",
                "The program runs step by step (STEP-RUN)",
            )),
            Family::Ql if matches!(mode, RunMode::Stop | RunMode::Pause) => {
                let (tr, en) = match state >> 4 & 0xF {
                    0 => ("Durdurma nedeni: anahtar", "Stopped by the switch"),
                    1 => ("Durdurma nedeni: uzak temas", "Stopped by a remote contact"),
                    2 => (
                        "Durdurma nedeni: uzaktan komut",
                        "Stopped by a remote command",
                    ),
                    3 => (
                        "Durdurma nedeni: programdaki komut",
                        "Stopped by an instruction in the program",
                    ),
                    4 => ("Durdurma nedeni: hata", "Stopped by an error"),
                    _ => return None,
                };
                Some(info("SD203", tr, en))
            }
            Family::Fx5 if mode == RunMode::Stop && word(&self.operation, 0) == 1 => Some(info(
                "SD200",
                "Durdurma nedeni: anahtar STOP konumunda",
                "The switch is at STOP",
            )),
            _ => None,
        }
    }

    /// Each time is a register with milliseconds and one with microseconds.
    fn scan_times(&self) -> Vec<Metric> {
        let (shortest, longest) = match self.family {
            Family::Ql => (4, 6),
            _ => (2, 4),
        };
        [
            (0, "scan_time", "Tarama süresi", "Scan time"),
            (
                shortest,
                "scan_time_min",
                "En kısa tarama süresi",
                "Shortest scan time",
            ),
            (
                longest,
                "scan_time_max",
                "En uzun tarama süresi",
                "Longest scan time",
            ),
        ]
        .into_iter()
        .filter(|(at, ..)| word(&self.scan, at + 1) < 1000)
        .map(|(at, id, tr, en)| {
            let micros =
                u32::from(word(&self.scan, at)) * 1000 + u32::from(word(&self.scan, at + 1));
            Metric {
                id: id.into(),
                label: Text::new(tr, en),
                value: f64::from(micros) / 1000.0,
                unit: "ms".into(),
            }
        })
        .collect()
    }
}
