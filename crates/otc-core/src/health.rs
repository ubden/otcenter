use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Text;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Identity {
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub order_code: Option<String>,
    pub serial: Option<String>,
    pub firmware: Option<String>,
    pub hardware: Option<String>,
    /// Name configured in the project, such as the station name.
    pub name: Option<String>,
    #[serde(default)]
    pub extra: BTreeMap<String, String>,
}

/// Operating mode as the controller itself reports it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RunMode {
    Run,
    /// Running with online changes allowed (Omron MONITOR, Rockwell REMOTE RUN).
    Monitor,
    Stop,
    Program,
    Pause,
    Startup,
    #[default]
    Unknown,
}

/// The verdict shown on the plant view.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS,
)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Condition {
    #[default]
    Unknown,
    /// Answers, but its state cannot be read with this protocol.
    Reachable,
    Ok,
    Warning,
    Fault,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Severity {
    Info,
    Warning,
    Fault,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Vendor code exactly as read, for looking it up in the manual.
    pub code: String,
    pub text: Text,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Metric {
    pub id: String,
    pub label: Text,
    pub value: f64,
    pub unit: String,
}

/// Who gave the answer. Devices behind an MQTT broker are not asked directly.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Contact {
    #[default]
    Device,
    /// Only values that something else kept for the device; it did not speak itself.
    Kept,
    /// What stands between is down, so nobody can tell how the device is.
    WayLost,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HealthReport {
    #[serde(default)]
    pub contact: Contact,
    pub condition: Condition,
    pub mode: RunMode,
    pub diagnostics: Vec<Diagnostic>,
    pub metrics: Vec<Metric>,
}

impl HealthReport {
    /// For computers and boards, which have no RUN or STOP: one that answers and
    /// reports nothing wrong is well.
    pub fn of_computer(diagnostics: Vec<Diagnostic>, metrics: Vec<Metric>) -> Self {
        Self {
            mode: RunMode::Unknown,
            ..Self::assess(RunMode::Run, diagnostics, metrics)
        }
    }

    /// The device was not heard: the finding is about what stands in between.
    pub fn way_lost(finding: Diagnostic) -> Self {
        Self {
            contact: Contact::WayLost,
            diagnostics: vec![finding],
            ..Self::default()
        }
    }

    /// Derives the verdict from mode and findings so that all drivers judge alike.
    /// A stopped controller is a warning: it may be deliberate.
    pub fn assess(mode: RunMode, diagnostics: Vec<Diagnostic>, metrics: Vec<Metric>) -> Self {
        let worst = diagnostics.iter().map(|d| d.severity).max();
        let condition = match (worst, mode) {
            (Some(Severity::Fault), _) => Condition::Fault,
            (Some(Severity::Warning), _) => Condition::Warning,
            (_, RunMode::Stop | RunMode::Program | RunMode::Pause) => Condition::Warning,
            (_, RunMode::Unknown) => Condition::Unknown,
            _ => Condition::Ok,
        };
        Self {
            contact: Contact::Device,
            condition,
            mode,
            diagnostics,
            metrics,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Confidence {
    /// The vendor defines this value as a program checksum.
    Exact,
    /// A change suggests, but does not prove, a changed program.
    Hint,
}

/// A cheap online value that moves when the program in the device changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Fingerprint {
    pub method: String,
    pub value: String,
    pub confidence: Confidence,
    /// Per-block or per-file values, used to name what changed.
    #[serde(default)]
    pub parts: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag(severity: Severity) -> Diagnostic {
        Diagnostic {
            severity,
            code: "1".into(),
            text: Text::default(),
        }
    }

    #[test]
    fn a_computer_has_no_mode_but_a_verdict() {
        let well = HealthReport::of_computer(vec![], vec![]);
        assert_eq!(
            (well.condition, well.mode),
            (Condition::Ok, RunMode::Unknown)
        );
        let hot = HealthReport::of_computer(vec![diag(Severity::Warning)], vec![]);
        assert_eq!(hot.condition, Condition::Warning);
    }

    #[test]
    fn fault_outranks_running() {
        let r = HealthReport::assess(
            RunMode::Run,
            vec![diag(Severity::Info), diag(Severity::Fault)],
            vec![],
        );
        assert_eq!(r.condition, Condition::Fault);
    }

    #[test]
    fn stop_is_a_warning_and_unknown_mode_stays_unknown() {
        assert_eq!(
            HealthReport::assess(RunMode::Stop, vec![], vec![]).condition,
            Condition::Warning
        );
        assert_eq!(
            HealthReport::assess(RunMode::Unknown, vec![], vec![]).condition,
            Condition::Unknown
        );
        assert_eq!(
            HealthReport::assess(RunMode::Run, vec![diag(Severity::Info)], vec![]).condition,
            Condition::Ok
        );
    }
}
