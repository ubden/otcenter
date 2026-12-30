//! What a device said about itself, collected into a report.

use otc_core::{
    Condition, Diagnostic, DriverError, DriverResult, HealthReport, Metric, RunMode, Severity, Text,
};

/// Turkish and English.
pub type Words = (&'static str, &'static str);
/// Bit number, severity and text.
pub type Bit = (u32, Severity, Words);

#[derive(Default)]
pub struct State {
    pub mode: RunMode,
    pub found: Vec<Diagnostic>,
    pub metrics: Vec<Metric>,
    /// Codes that nobody could look for this time.
    pub open: Vec<String>,
}

impl State {
    pub fn add(&mut self, severity: Severity, code: impl Into<String>, (tr, en): Words) {
        self.say(severity, code, tr.into(), en.into());
    }

    /// A finding that needs the name of its register to be understood.
    pub fn add_titled(&mut self, severity: Severity, code: String, title: Words, (tr, en): Words) {
        let [tr, en] =
            [(title.0, tr), (title.1, en)].map(|(title, text)| format!("{title}: {text}"));
        self.say(severity, code, tr, en);
    }

    /// A finding with a value in its words. The value does not belong into the code: with
    /// another one it would pass for another trouble.
    pub fn say(&mut self, severity: Severity, code: impl Into<String>, tr: String, en: String) {
        self.found.push(Diagnostic {
            severity,
            code: code.into(),
            text: Text::new(tr, en),
        });
    }

    pub fn leave_open(&mut self, codes: impl IntoIterator<Item = String>) {
        self.open.extend(codes);
    }

    /// One finding for every bit of the table that is 1. `name` gives the vendor's name
    /// of a bit.
    pub fn bits(&mut self, value: u64, table: &[Bit], name: impl Fn(u32) -> String) {
        for (bit, severity, words) in table {
            if value >> bit & 1 == 1 {
                self.add(*severity, name(*bit), *words);
            }
        }
    }

    pub fn metric(&mut self, id: &str, (tr, en): Words, value: f64, unit: &str) {
        self.metrics.push(Metric {
            id: id.into(),
            label: Text::new(tr, en),
            value,
            unit: unit.into(),
        });
    }

    /// In milliseconds.
    pub fn scan_times(&mut self, now: f64, shortest: f64, longest: f64) {
        for (id, value, words) in [
            ("scan_time", now, ("Tarama süresi", "Scan time")),
            (
                "scan_time_min",
                shortest,
                ("En kısa tarama süresi", "Shortest scan time"),
            ),
            (
                "scan_time_max",
                longest,
                ("En uzun tarama süresi", "Longest scan time"),
            ),
        ] {
            self.metric(id, words, value, "ms");
        }
    }

    pub fn report(self) -> HealthReport {
        let mut report = HealthReport::assess(self.mode, self.found, self.metrics);
        // It has answered, only its state is not known.
        if report.condition == Condition::Unknown {
            report.condition = Condition::Reachable;
        }
        report.unjudged(self.open)
    }
}

/// The codes of a register that names one trouble at a time.
pub fn values(name: &str, all: impl IntoIterator<Item = u16>) -> Vec<String> {
    all.into_iter().map(|v| format!("{name} = {v}")).collect()
}

/// Turns "the device does not offer this" into `None` and keeps real failures.
pub fn optional<T>(r: DriverResult<T>) -> DriverResult<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(DriverError::Unsupported(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn hex(words: &[u16]) -> String {
    let list: Vec<_> = words.iter().map(|w| format!("{w:04X}")).collect();
    list.join(" ")
}

/// Registers that hold nothing: never written, or not there.
pub fn is_blank(words: &[u16]) -> bool {
    words.iter().all(|w| *w == 0) || words.iter().all(|w| *w == u16::MAX)
}

/// The bytes of a memory that keeps the low byte first.
pub fn low_first(words: &[u16]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The low word comes first.
pub fn wide(low: u16, high: u16) -> u32 {
    u32::from(high) << 16 | u32::from(low)
}
