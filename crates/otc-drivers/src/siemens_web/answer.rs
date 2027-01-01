//! What the CPU says, as far as the driver uses it. New fields may appear at any time.

use std::collections::BTreeMap;

use otc_core::{DriverError, DriverResult};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;

use super::client::{DENIED, Outcome};

/// The outcomes of one request by method. What the CPU does not offer is not among them.
pub struct Answers(BTreeMap<&'static str, Outcome>);

impl Answers {
    pub fn new(outcomes: impl IntoIterator<Item = (&'static str, Outcome)>) -> Self {
        Self(outcomes.into_iter().collect())
    }

    pub fn extend(&mut self, newer: Self) {
        self.0.extend(newer.0);
    }

    pub fn are_denied(&self) -> bool {
        self.0.values().any(|o| *o == Err(DENIED))
    }

    pub fn code(&self, method: &str) -> Option<i64> {
        self.0.get(method)?.as_ref().err().copied()
    }

    /// `None` when the CPU does not offer the method.
    pub fn take<T: DeserializeOwned>(&mut self, method: &'static str) -> DriverResult<Option<T>> {
        let Some(outcome) = self.0.remove(method) else {
            return Ok(None);
        };
        let value = outcome.map_err(|code| refusal(method, code))?;
        // The reason would quote the answer.
        serde_json::from_value(value).map(Some).map_err(|_| {
            DriverError::protocol(format!("the answer to {method} has an unknown form"))
        })
    }

    pub fn need<T: DeserializeOwned>(&mut self, method: &'static str) -> DriverResult<T> {
        self.take(method)?
            .ok_or_else(|| DriverError::Unsupported(format!("this CPU does not offer {method}")))
    }

    /// For what is good to know but not worth failing for, whether the CPU refuses it or
    /// has a new form for it.
    pub fn spare<T: DeserializeOwned>(&mut self, method: &'static str) -> Option<T> {
        self.take(method).ok().flatten()
    }
}

/// The codes of section 2.4 of the note. Texts of the CPU can change, so only the number
/// counts.
pub fn refusal(method: &str, code: i64) -> DriverError {
    let precondition = |why: &str| DriverError::Precondition(why.into());
    match code {
        // The only question that needs neither an account nor a right.
        DENIED if method == "Api.Browse" => DriverError::Protected(
            "the device does not even say what it offers; something in front of its web server \
             may turn requests down"
                .into(),
        ),
        DENIED => {
            let right = match method {
                "Plc.CreateBackup" => BACKUP,
                "Plc.RestoreBackup" => RESTORE,
                _ => READ,
            };
            DriverError::Protected(format!("the account does not have the right {right}"))
        }
        3 => precondition("the CPU is busy with another request; try again later"),
        4 => precondition("the CPU has no free session or ticket; try again in a few minutes"),
        5 => DriverError::Protected("the memory card of the CPU is write-protected".into()),
        6 | 105 => precondition(
            "the CPU cannot check this account now; look at its user management and, if it uses \
             one, at the central server for accounts",
        ),
        7 => precondition("the other CPU of the redundant system cannot be reached"),
        1000 => precondition("the CPU is already making a backup"),
        1001 => precondition("a backup is being put back into the CPU"),
        1003 => DriverError::Unsupported(
            "a restore over this address; use the IPv4 address of an interface of the CPU itself"
                .into(),
        ),
        1004 if method == "Plc.RestoreBackup" => {
            precondition("the CPU takes a backup back only in STOP")
        }
        1004 | 1006 => precondition("the CPU makes a backup only in STOP"),
        1005 => DriverError::Protected(
            "the CPU does not accept the password of this account for a restore".into(),
        ),
        1100..=1103 | -32601 => DriverError::Unsupported(format!("{method} on this CPU")),
        _ => DriverError::protocol(format!("{method} failed with code {code}")),
    }
}

pub const READ: &str = "read_diagnostics";
pub const BACKUP: &str = "backup_plc";
pub const RESTORE: &str = "restore_plc";

/// An entry of `Api.Browse` or `Api.GetPermissions`.
#[derive(Deserialize)]
pub struct Named {
    pub name: String,
}

#[derive(Deserialize)]
pub struct Login {
    pub token: String,
    #[serde(default)]
    pub has_no_permissions: bool,
    pub password_expiration: Option<Expiration>,
}

#[derive(Deserialize)]
pub struct Expiration {
    #[serde(default)]
    pub warning: bool,
}

#[derive(Deserialize)]
pub struct Modes {
    pub authentication_modes: Vec<String>,
}

/// An R/H system as the CPU sees it that was called.
#[derive(Deserialize)]
pub struct Pair {
    pub connected_redundancy_id: u8,
}

#[derive(Deserialize)]
pub struct SystemState {
    pub state: String,
}

#[derive(Deserialize)]
pub struct CpuType {
    pub product_name: String,
    pub order_number: String,
}

#[derive(Deserialize)]
pub struct StationName {
    pub station_name: String,
}

#[derive(Deserialize)]
pub struct ModuleName {
    pub module_name: String,
}

#[derive(Deserialize)]
pub struct Plate {
    pub data: PlateData,
}

/// I&M0, the electronic name plate.
#[derive(Deserialize)]
pub struct PlateData {
    pub order_number: String,
    pub serial_number: String,
    pub hardware_revision: Option<u64>,
    pub software_revision: Revision,
}

/// The tables of the manual and its example name the numbers differently.
#[derive(Deserialize)]
pub struct Revision {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(alias = "functional")]
    pub major: u32,
    #[serde(alias = "bugfix")]
    pub minor: u32,
    #[serde(alias = "internal")]
    pub patch: u32,
}

#[derive(Deserialize)]
pub struct Nodes {
    pub nodes: Vec<Node>,
}

#[derive(Deserialize)]
pub struct Node {
    pub hwid: u16,
    pub subtype: Option<String>,
    #[serde(default)]
    pub children: Vec<Node>,
}

#[derive(Deserialize)]
pub struct Project {
    pub project_name: Option<String>,
    #[serde(default)]
    pub versions: Vec<Version>,
    pub checksums: Option<Checksums>,
}

#[derive(Deserialize)]
pub struct Version {
    pub source: String,
    pub version: String,
}

#[derive(Deserialize)]
pub struct Checksums {
    pub plc_program_standard_blocks: String,
    pub text_lists: String,
}

#[derive(Deserialize)]
pub struct Safety {
    /// Missing while the safety mode is off.
    pub parameters: Option<SafetyProgram>,
}

#[derive(Deserialize)]
pub struct SafetyProgram {
    /// Eight digits in every example, four numbers in the table.
    pub collective_signature: Value,
    pub last_f_program_modification: String,
}

#[derive(Deserialize)]
pub struct Selector {
    pub mode_selector: String,
}

#[derive(Deserialize)]
pub struct Languages {
    pub languages: Vec<Language>,
}

#[derive(Deserialize)]
pub struct Language {
    pub language: String,
    /// Only since V4.0. Before, all of them can be used.
    #[serde(default = "yes")]
    pub active: bool,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
pub struct ModuleStatus {
    pub status: Status,
    #[serde(default)]
    pub messages: Vec<Message>,
}

#[derive(Deserialize)]
pub struct Status {
    pub own: String,
    pub subordinate: Option<String>,
}

#[derive(Deserialize)]
pub struct Message {
    pub text: String,
}

#[derive(Deserialize)]
pub struct Alarms {
    #[serde(default)]
    pub entries: Vec<Alarm>,
    pub count_current: u64,
}

#[derive(Deserialize)]
pub struct Alarm {
    pub alarm_number: u64,
    pub status: String,
    pub alarm_text: String,
}

impl Alarm {
    /// One that is `outgoing` is over and only waits for somebody to acknowledge it.
    pub fn is_active(&self) -> bool {
        self.status == "incoming"
    }
}

#[derive(Deserialize)]
pub struct Events {
    #[serde(default)]
    pub entries: Vec<Event>,
}

#[derive(Deserialize)]
pub struct Event {
    pub timestamp: String,
    pub short_text: String,
    pub event: EventId,
}

#[derive(Deserialize)]
pub struct EventId {
    pub textlist_id: u64,
    pub text_id: u64,
}

#[derive(Deserialize)]
pub struct CardInfo {
    /// Missing without a card.
    pub load_memory: Option<Card>,
}

#[derive(Deserialize)]
pub struct Card {
    pub free_bytes: Option<u64>,
    pub total_bytes: u64,
    pub aging: Option<Aging>,
}

#[derive(Deserialize)]
pub struct Aging {
    pub service_life_used_percentage: Option<f64>,
}

impl Card {
    pub fn used(&self) -> Option<u64> {
        self.total_bytes.checked_sub(self.free_bytes?)
    }
}

#[derive(Deserialize)]
pub struct Runtime {
    pub cycle_time: CycleTime,
}

#[derive(Deserialize)]
pub struct CycleTime {
    pub actual: Cycle,
}

#[derive(Deserialize)]
pub struct Cycle {
    pub shortest: String,
    pub current: String,
    pub longest: String,
}

#[derive(Deserialize)]
pub struct Tickets {
    pub tickets: Vec<TicketInfo>,
}

#[derive(Deserialize)]
pub struct TicketInfo {
    pub id: String,
    pub state: String,
    pub data: Option<TicketData>,
}

#[derive(Deserialize)]
pub struct TicketData {
    pub bytes_processed: Option<u64>,
}

/// Seconds of an ISO 8601 time span such as `PT1.420123S` or `PT5D2H33M5.123S`.
pub fn seconds(span: &str) -> Option<f64> {
    let mut rest = span.strip_prefix('P')?;
    let mut sum = None;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('T') {
            rest = after;
            continue;
        }
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.')?;
        let (number, unit) = rest.split_at(end);
        let factor = match unit.as_bytes().first()? {
            b'D' => 86_400.0,
            b'H' => 3600.0,
            // Without a T in front it would be months, which no cycle takes.
            b'M' => 60.0,
            b'S' => 1.0,
            _ => return None,
        };
        sum = Some(sum.unwrap_or(0.0) + number.parse::<f64>().ok()? * factor);
        rest = &unit[1..];
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_become_seconds() {
        for (span, expected) in [
            ("PT1.420123S", Some(1.420123)),
            ("PT0S", Some(0.0)),
            ("PT2H33M", Some(9180.0)),
            ("PT5D2H33M5.5S", Some(441_185.5)),
            ("P1DT1S", Some(86_401.0)),
            ("PT", None),
            ("1.4", None),
            ("PT1.4", None),
            ("PT1.2.3S", None),
            ("PTS", None),
            ("PT5ß", None),
        ] {
            assert_eq!(seconds(span), expected, "{span}");
        }
    }

    #[test]
    fn both_spellings_of_a_version_are_read() {
        for text in [
            r#"{"type":"V","major":2,"minor":9,"patch":0}"#,
            r#"{"type":"V","functional":2,"bugfix":9,"internal":0}"#,
        ] {
            let v: Revision = serde_json::from_str(text).unwrap();
            assert_eq!((v.kind.as_str(), v.major, v.minor, v.patch), ("V", 2, 9, 0));
        }
    }

    #[test]
    fn a_missing_right_is_named() {
        let named = |method, right: &str| {
            let error = refusal(method, 2);
            assert!(matches!(&error, DriverError::Protected(why) if why.contains(right)));
        };
        named("Plc.CreateBackup", "backup_plc");
        named("Plc.ReadOperatingMode", "read_diagnostics");
    }
}
