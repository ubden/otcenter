//! Operating mode, status of the hardware, active alarms and cycle time.
//!
//! Alarms and entries of the diagnostic buffer carry no severity. An active alarm counts as
//! a warning here, only an error of the CPU itself as a fault.

use otc_core::{Condition, Diagnostic, DriverResult, HealthReport, Metric, RunMode, Severity};
use serde_json::json;

use super::{
    answer::{
        Alarm, Alarms, CardInfo, Events, Languages, ModuleStatus, Named, READ, Runtime, Selector,
        SystemState, refusal, seconds,
    },
    client::DENIED,
    permit::{Call, MOST_ENTRIES},
    restore,
    session::Cpu,
};
use crate::boards::text::{clean, finding, metric};

pub const MODE: &str = "Plc.ReadOperatingMode";
pub const RIGHTS: &str = "Api.GetPermissions";
pub const CARD: &str = "Plc.ReadLoadMemoryInformation";
const SELECTOR: &str = "Plc.ReadModeSelectorState";
const LANGUAGES: &str = "Project.ReadLanguages";
const RUNTIME: &str = "Plc.ReadRuntimeInformation";
const SYSTEM: &str = "Redundancy.ReadSystemState";
const STATUS: &str = "Modules.ReadStatus";
const ALARMS: &str = "Alarms.Browse";
const BUFFER: &str = "DiagnosticBuffer.Browse";

const ACCESS_OFF: &str = "access_control_off";
const NOT_REDUNDANT: &str = "not_redundant";
/// The word of the CPU follows. A dot at the end stands for all of them.
const STATUS_CODE: &str = "status.";
const BELOW: &str = "status_subordinate";
/// The number of the alarm follows.
const ALARM_CODE: &str = "alarm.";
const MORE_ALARMS: &str = "more_alarms";

/// What one part of the answer tells: findings, and the codes it could not judge.
type Told = (Vec<Diagnostic>, Vec<String>);

/// Enough to see why the CPU stopped.
const NEWEST: u64 = 5;
const MOST_MESSAGES: usize = 10;
const LONGEST_TEXT: usize = 300;

/// Rights that nobody needs who only looks and makes backups.
const TOO_MUCH: [&str; 5] = [
    "change_operating_mode",
    "restore_plc",
    "update_firmware",
    "write_file",
    "write_value",
];

pub async fn read(cpu: &mut Cpu) -> DriverResult<HealthReport> {
    if restore::is_open(cpu) {
        let found = vec![finding(
            Severity::Fault,
            "restore_open",
            "CPU'da program yok: yarım kalan bir geri yükleme bekliyor. Geri yüklemeyi yeniden başlatın ya da programı TIA Portal'dan yükleyin.",
            "The CPU has no program: a restore was cut off and waits. Start the restore again, or load the program with TIA Portal.",
        )];
        return Ok(HealthReport::assess(RunMode::Unknown, found, vec![]));
    }
    // S7-1500 V2.8 and the first S7-1200 only show that they are there.
    if !cpu.has(MODE) {
        return Ok(HealthReport {
            condition: Condition::Reachable,
            ..HealthReport::default()
        });
    }
    cpu.enter().await?;
    let side = cpu.side;
    let mut answers = cpu
        .ask(vec![
            Call::plain(RIGHTS),
            Call::sided(MODE, side),
            Call::sided(SELECTOR, side),
            Call::sided(CARD, side),
            Call::plain(RUNTIME),
            Call::plain(LANGUAGES),
            // Offered by R/H systems only.
            Call::plain(SYSTEM),
        ])
        .await?;
    let rights: Vec<Named> = answers.need(RIGHTS)?;
    let has = |right: &str| rights.iter().any(|r| r.name == right);
    if !has(READ) {
        return Err(refusal(MODE, DENIED));
    }
    let mode: String = answers.need(MODE)?;
    let selector: Option<Selector> = answers.spare(SELECTOR);
    let card: Option<CardInfo> = answers.spare(CARD);
    let runtime: Option<Runtime> = answers.spare(RUNTIME);
    let languages: Option<Languages> = answers.spare(LANGUAGES);
    let system = answers
        .take(SYSTEM)
        .map(|s| (s.map(about_pair).unwrap_or_default(), vec![]));

    let mut findings = about_access(cpu, TOO_MUCH.into_iter().filter(|r| has(r)).collect());
    findings.extend(about_mode(&mode, selector));
    let mut open = Vec::new();
    if cpu.access_unread {
        open.push(ACCESS_OFF.into());
    }
    let mut add = |(found, unjudged): Told| {
        findings.extend(found);
        open.extend(unjudged);
    };
    add(system.unwrap_or_else(|_| {
        let words = ("Yedeklilik durumu", "The redundancy");
        unread("redundancy", words, vec![NOT_REDUNDANT.into()])
    }));

    let language = json!(language_of(languages));
    let status = vec![("hwid", json!(cpu.hwid())), ("language", language.clone())];
    let list = |method, count: u64| {
        let params = vec![("language", language.clone()), ("count", json!(count))];
        Call::with(method, params)
    };
    let calls = vec![Call::with(STATUS, status), list(ALARMS, MOST_ENTRIES)];
    let mut answers = cpu.ask(calls).await?;
    add(match answers.take(STATUS) {
        Ok(status) => status.map(about_status).unwrap_or_default(),
        Err(_) => {
            let words = ("Donanım durumu", "The hardware status");
            let codes = [STATUS_CODE, BELOW].map(String::from);
            unread("status", words, codes.into())
        }
    });
    add(match answers.take(ALARMS) {
        Ok(alarms) => alarms.map(about_alarms).unwrap_or_default(),
        Err(_) => {
            let words = ("Alarm listesi", "The list of alarms");
            let codes = [ALARM_CODE, MORE_ALARMS].map(String::from);
            unread("alarms", words, codes.into())
        }
    });

    let metrics = metrics(card, runtime);
    let mut report = HealthReport::assess(run_mode(&mode), findings, metrics).unjudged(open);
    // The history is worth another request only when somebody will look for a reason.
    if report.condition != Condition::Ok {
        let buffer: Option<Events> = cpu.ask(vec![list(BUFFER, NEWEST)]).await?.spare(BUFFER);
        let events = buffer.into_iter().flat_map(|b| b.entries);
        report.diagnostics.extend(events.map(|e| {
            let code = format!("{}:{}", e.event.textlist_id, e.event.text_id);
            let text = format!("{}  {}", e.timestamp, e.short_text);
            said(Severity::Info, &code, &text)
        }));
    }
    Ok(report)
}

/// Texts of the manual, and `stop_fwupdate` of the vendor's own client. Others stay unknown.
pub fn run_mode(text: &str) -> RunMode {
    match text {
        "run" | "run_redundant" | "run_syncup" => RunMode::Run,
        "stop" | "stop_self_init" | "stop_fwupdate" => RunMode::Stop,
        "startup" => RunMode::Startup,
        "hold" => RunMode::Pause,
        _ => RunMode::Unknown,
    }
}

/// The mode is worth telling even if this could not be read, but silence about it would
/// pass for good news.
fn unread(part: &str, (tr, en): (&str, &str), codes: Vec<String>) -> Told {
    let (tr, en) = (
        format!("{tr} okunamadı."),
        format!("{en} could not be read."),
    );
    let code = format!("not_read.{part}");
    (vec![finding(Severity::Warning, &code, tr, en)], codes)
}

/// The device's own words, in the language of its project.
fn said(severity: Severity, code: &str, text: &str) -> Diagnostic {
    let text = clean(text, LONGEST_TEXT);
    finding(severity, &clean(code, 40), text.clone(), text)
}

fn about_access(cpu: &Cpu, too_much: Vec<&str>) -> Vec<Diagnostic> {
    let mut found = vec![];
    if cpu.is_open {
        found.push(finding(
            Severity::Warning,
            ACCESS_OFF,
            "CPU'da erişim denetimi kapalı: ağdaki herkes CPU'yu durdurabilir ve değiştirebilir.",
            "Access control is off on this CPU: anybody on the network can stop and change it.",
        ));
    }
    if cpu.password_expires {
        found.push(finding(
            Severity::Warning,
            "password_expires",
            "Bu hesabın parolasının süresi yakında doluyor. Sonrasında CPU izlenemez.",
            "The password of this account expires soon. After that the CPU cannot be monitored.",
        ));
    }
    if !too_much.is_empty() {
        let names = too_much.join(", ");
        found.push(finding(
            Severity::Info,
            "account_rights",
            format!(
                "Hesabın gereğinden çok yetkisi var ({names}). read_diagnostics ve backup_plc yeterlidir."
            ),
            format!(
                "The account has more rights than needed ({names}). read_diagnostics and backup_plc are enough."
            ),
        ));
    }
    found
}

fn about_mode(mode: &str, selector: Option<Selector>) -> Vec<Diagnostic> {
    let mut found = vec![];
    let run_mode = run_mode(mode);
    if run_mode == RunMode::Unknown {
        let shown = clean(mode, 40);
        found.push(finding(
            Severity::Info,
            "operating_mode",
            format!("CPU'nun bildirdiği çalışma kipi: {shown}"),
            format!("Operating mode as the CPU reports it: {shown}"),
        ));
    }
    if run_mode == RunMode::Stop && selector.is_some_and(|s| s.mode_selector == "stop") {
        found.push(finding(
            Severity::Info,
            "mode_selector",
            "Kip anahtarı STOP konumunda.",
            "The mode selector is at STOP.",
        ));
    }
    found
}

fn about_pair(system: SystemState) -> Vec<Diagnostic> {
    if system.state == "run_redundant" {
        return vec![];
    }
    let state = clean(&system.state, 40);
    vec![finding(
        Severity::Warning,
        NOT_REDUNDANT,
        format!("R/H sistemi yedekli çalışmıyor ({state})."),
        format!("The R/H system does not run redundantly ({state})."),
    )]
}

/// `own` can be good while the CPU is in STOP: it is about the hardware.
fn about_status(status: ModuleStatus) -> Told {
    let own = clean(&status.status.own, 40);
    let (mut found, mut open) = (vec![], vec![]);
    let severity = match own.as_str() {
        "good" => None,
        "error" => Some(Severity::Fault),
        "maintenance_required" | "maintenance_demanded" | "io_not_available" | "not_reachable" => {
            Some(Severity::Warning)
        }
        _ => Some(Severity::Info),
    };
    if let Some(severity) = severity {
        found.push(finding(
            severity,
            &format!("{STATUS_CODE}{own}"),
            format!("CPU'nun donanım durumu: {own}"),
            format!("Hardware status of the CPU: {own}"),
        ));
    }
    // There is one word only. The others do not say that an error or a need for maintenance
    // is over: an error hides the need, and the rest is about something else.
    if !matches!(
        own.as_str(),
        "good" | "deactivated" | "maintenance_required" | "maintenance_demanded"
    ) {
        open.push(STATUS_CODE.into());
    }
    match status.status.subordinate.as_deref() {
        Some("error") => found.push(finding(
            Severity::Warning,
            BELOW,
            "CPU'ya bağlı bir modülde hata var.",
            "There is an error in a module below the CPU.",
        )),
        Some("good" | "deactivated" | "maintenance_required" | "maintenance_demanded") => {}
        _ => open.push(BELOW.into()),
    }
    let messages = status.messages.iter().take(MOST_MESSAGES);
    found.extend(messages.map(|m| said(Severity::Info, "message", &m.text)));
    (found, open)
}

fn about_alarm(alarm: &Alarm) -> Diagnostic {
    let number = alarm.alarm_number;
    // The number is what a person looks up in the project.
    let text = match alarm.alarm_text.trim() {
        "" => format!("Alarm {number}"),
        text => format!("Alarm {number}: {text}"),
    };
    said(Severity::Warning, &format!("{ALARM_CODE}{number}"), &text)
}

fn about_alarms(alarms: Alarms) -> Told {
    let (read, all) = (alarms.entries.len() as u64, alarms.count_current);
    let active = alarms.entries.iter().filter(|a| a.is_active());
    let (mut found, mut open): (Vec<_>, _) = (active.map(about_alarm).collect(), vec![]);
    if all > read {
        // An alarm that is not in this part may still stand.
        open.push(ALARM_CODE.into());
        found.push(finding(
            Severity::Warning,
            MORE_ALARMS,
            format!("CPU'da {all} alarm var, burada {read} tanesine bakıldı."),
            format!("The CPU has {all} alarms, {read} of them were looked at here."),
        ));
    }
    (found, open)
}

/// Turkish if the project has it, then English, then whatever there is. An unknown language
/// is no error: the CPU then sends numbers instead of texts.
fn language_of(offered: Option<Languages>) -> String {
    let offered = offered.into_iter().flat_map(|l| l.languages);
    let active: Vec<_> = offered.filter(|l| l.active).map(|l| l.language).collect();
    let starts = |with: &str| active.iter().find(|l| l.starts_with(with));
    let chosen = starts("tr").or_else(|| starts("en")).or(active.first());
    chosen.cloned().unwrap_or_else(|| "en-US".into())
}

fn metrics(card: Option<CardInfo>, runtime: Option<Runtime>) -> Vec<Metric> {
    let mut all = vec![];
    if let Some(cycle) = runtime.map(|r| r.cycle_time.actual) {
        for (id, tr, en, span) in [
            ("scan_time", "Çevrim süresi", "Cycle time", cycle.current),
            (
                "scan_time_min",
                "En kısa çevrim süresi",
                "Shortest cycle time",
                cycle.shortest,
            ),
            (
                "scan_time_max",
                "En uzun çevrim süresi",
                "Longest cycle time",
                cycle.longest,
            ),
        ] {
            if let Some(seconds) = seconds(&span) {
                all.push(metric(id, (tr, en), seconds * 1000.0, "ms"));
            }
        }
    }
    let Some(card) = card.and_then(|c| c.load_memory) else {
        return all;
    };
    if let Some(used) = card.used().filter(|_| card.total_bytes > 0) {
        let percent = used as f64 / card.total_bytes as f64 * 100.0;
        let label = ("Yükleme belleği dolu", "Load memory in use");
        all.push(metric("load_memory_used", label, percent, "%"));
    }
    if let Some(worn) = card.aging.and_then(|a| a.service_life_used_percentage) {
        let label = (
            "Bellek kartının tükenen ömrü",
            "Used life of the memory card",
        );
        all.push(metric("memory_card_worn", label, worn, "%"));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_documented_modes_are_known() {
        for (text, mode) in [
            ("run", RunMode::Run),
            ("run_redundant", RunMode::Run),
            ("run_syncup", RunMode::Run),
            ("stop", RunMode::Stop),
            ("stop_self_init", RunMode::Stop),
            ("stop_fwupdate", RunMode::Stop),
            ("startup", RunMode::Startup),
            ("hold", RunMode::Pause),
            ("syncup", RunMode::Unknown),
            ("remote_unknown", RunMode::Unknown),
            ("unknown", RunMode::Unknown),
            ("RUN", RunMode::Unknown),
            ("", RunMode::Unknown),
        ] {
            assert_eq!(run_mode(text), mode, "{text}");
        }
    }

    #[test]
    fn a_language_is_chosen_from_the_active_ones() {
        let choose = |list: &str| language_of(serde_json::from_str(list).ok());
        let list = r#"{"languages":[{"language":"de-DE"},{"language":"en-GB"}]}"#;
        assert_eq!(choose(list), "en-GB");
        let list = r#"{"languages":[{"language":"tr-TR","active":false},{"language":"de-DE","active":true}]}"#;
        assert_eq!(choose(list), "de-DE");
        assert_eq!(choose(r#"{"languages":[]}"#), "en-US");
    }
}
