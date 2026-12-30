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

/// Id of the metric that tells how many seconds ago a device itself spoke, when somebody else
/// reports about it.
pub const LAST_HEARD: &str = "last_heard";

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
    /// What is down, when the way is lost behind the address of the device.
    #[serde(default)]
    pub lost: Option<String>,
    /// The address answers, but nobody knows whether what is behind it works.
    #[serde(default)]
    pub unsure: bool,
    /// Codes of findings that nobody could look for this time, for example because a sensor has
    /// not sent its value yet. A dot at the end stands for all codes that begin like this.
    /// Their absence does not mean that the trouble is over.
    #[serde(default)]
    pub unjudged: Vec<String>,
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

    /// Names the part that is down, so that it is not taken for the address itself.
    pub fn behind(self, lost: &str) -> Self {
        Self {
            lost: Some(lost.into()),
            ..self
        }
    }

    /// Nothing shows whether the part behind the address works.
    pub fn unsure(self) -> Self {
        Self {
            unsure: true,
            ..self
        }
    }

    pub fn unjudged(self, codes: impl IntoIterator<Item = String>) -> Self {
        Self {
            unjudged: self.unjudged.into_iter().chain(codes).collect(),
            ..self
        }
    }

    /// Whether nobody knows if the trouble with this code is over.
    pub fn leaves_open(&self, code: &str) -> bool {
        self.unjudged
            .iter()
            .any(|u| u == code || (u.ends_with('.') && code.starts_with(u.as_str())))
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
            lost: None,
            unsure: false,
            unjudged: vec![],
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
    fn a_dot_at_the_end_leaves_a_whole_group_open() {
        let open = ["battery", "disk."].map(String::from);
        let r = HealthReport::of_computer(vec![], vec![]).unjudged(open);
        for (code, is_open) in [
            ("battery", true),
            ("battery.low", false),
            ("disk.C", true),
            ("disk", false),
            ("other", false),
        ] {
            assert_eq!(r.leaves_open(code), is_open, "{code}");
        }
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
