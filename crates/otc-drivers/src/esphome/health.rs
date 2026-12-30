//! What an ESPHome device says about its own condition. It reports only what somebody put
//! into its program, so a value is used only when its description leaves no doubt.

use otc_core::{Diagnostic, HealthReport, Metric, Severity};

use super::entities::{Entity, Reading};
use crate::boards::{
    some_of,
    text::{finding, metric},
};

const HOUR: f64 = 3600.0;
const WEAK_SIGNAL: f64 = -80.0;
/// Findings of one kind; each one has a code of its own.
const MAX_ALIKE: usize = 32;

pub fn judge(is_sealed: bool, entities: &[Entity], readings: &[Reading]) -> HealthReport {
    use Severity::{Info, Warning};
    let all = || entities.iter().zip(readings);
    let mut found = Vec::new();
    // Codes that nobody could look for this time.
    let mut open = Vec::new();
    if !is_sealed {
        found.push(finding(
            Warning,
            "esphome.no_encryption",
            "Bağlantı şifresiz: ağdaki herkes bu kartı okuyabilir ve yönetebilir. ESPHome ayarında api: altına encryption: key: ekleyin, aynı anahtarı burada parola olarak girin.",
            "The connection is not encrypted: everybody on the network can read and control this board. Add encryption: key: below api: in its ESPHome configuration and enter the same key here as the password.",
        ));
    }
    let is_silent = |r: &Reading| matches!(r, Reading::Missing | Reading::Silent);
    let (mut problems, mut failed) = (Vec::new(), Vec::new());
    for (e, reading) in all() {
        let (name, address) = (&e.name, &e.address);
        if e.is("binary_sensor") && e.class == "problem" {
            let code = format!("esphome.problem.{address}");
            match reading {
                Reading::Level(1.0) => problems.push(finding(
                    Warning,
                    &code,
                    format!("Kart bir sorun bildiriyor: {name}."),
                    format!("The board reports a problem: {name}."),
                )),
                r => open.extend(is_silent(r).then_some(code)),
            }
        } else if e.is("sensor") {
            let code = format!("esphome.sensor_failed.{address}");
            match reading {
                Reading::Failed => failed.push(finding(
                    Warning,
                    &code,
                    format!("Sensör okunamıyor: {name}. Kablosunu ve beslemesini denetleyin."),
                    format!("The sensor cannot be read: {name}. Check its wiring and supply."),
                )),
                r => open.extend(is_silent(r).then_some(code)),
            }
        }
    }
    for (mut alike, group) in [
        (problems, "esphome.problem."),
        (failed, "esphome.sensor_failed."),
    ] {
        if alike.len() > MAX_ALIKE {
            alike.truncate(MAX_ALIKE);
            open.push(group.into());
        }
        found.extend(alike);
    }
    let silent = all().filter(|(_, r)| is_silent(r));
    let silent: Vec<&str> = silent.map(|(e, _)| e.name.as_str()).collect();
    if !silent.is_empty() {
        let list = some_of(&silent);
        found.push(finding(
            Info,
            "esphome.no_value",
            format!("Henüz değer bildirmeyenler: {list}."),
            format!("No value reported yet: {list}."),
        ));
    }

    let uptime = only(all(), |e| {
        e.class == "duration" && e.unit == "s" && e.only_grows
    });
    let signal = only(all(), |e| e.class == "signal_strength" && e.unit == "dBm");
    if let Some(dbm) = signal.filter(|dbm| *dbm < WEAK_SIGNAL) {
        found.push(finding(
            Warning,
            "esphome.wifi",
            format!("Wi-Fi sinyali zayıf ({dbm} dBm). Erişim noktasını yaklaştırın veya anteni denetleyin."),
            format!("The Wi-Fi signal is weak ({dbm} dBm). Move the access point closer or check the antenna."),
        ));
    }
    open.extend(signal.is_none().then(|| "esphome.wifi".into()));
    found.extend(restart(all(), uptime));
    let knows_reason = !all().any(|(e, r)| is_reason(e) && is_silent(r));
    // Whoever has run for an hour is past it, whatever the reason was.
    if !knows_reason && uptime.is_none_or(|s| s < HOUR) {
        open.push("esphome.reset".into());
    }
    let metrics: Vec<Metric> = [
        uptime.map(|s| metric("uptime", ("Çalışma süresi", "Uptime"), s, "s")),
        signal.map(|s| metric("wifi_signal", ("Wi-Fi sinyali", "Wi-Fi signal"), s, "dBm")),
    ]
    .into_iter()
    .flatten()
    .collect();
    HealthReport::of_computer(found, metrics).unjudged(open)
}

/// Where the component `debug` tells the reason of the last start.
fn is_reason(e: &Entity) -> bool {
    e.is("text_sensor") && e.is_diagnostic
}

/// The value of the one diagnostic sensor that fits. Two of them could be anything.
fn only<'a>(
    all: impl Iterator<Item = (&'a Entity, &'a Reading)>,
    fits: impl Fn(&Entity) -> bool,
) -> Option<f64> {
    let mut found = all.filter(|(e, _)| e.is("sensor") && e.is_diagnostic && fits(e));
    match (found.next(), found.next()) {
        (Some((_, Reading::Level(value))), None) => Some(*value),
        _ => None,
    }
}

/// Texts of the component `debug` for restarts that nobody wanted, first those of the
/// ESP32 and then those of the ESP8266.
const BAD_STARTS: [(&[&str], &str, &str); 3] = [
    (
        &["brownout", "power glitch detected"],
        "besleme gerilimi düştü; adaptörü ve kabloyu denetleyin",
        "the supply voltage dropped; check power supply and cable",
    ),
    (
        &[
            "interrupt watchdog",
            "task watchdog",
            "other watchdogs",
            "cpu lock up",
            "hardware watchdog",
            "software watchdog",
        ],
        "program takıldı, bekçi devreye girdi",
        "the program hung and the watchdog stepped in",
    ),
    (
        &["exception/panic", "exception"],
        "program hatası",
        "a program error",
    ),
];

fn restart<'a>(
    all: impl Iterator<Item = (&'a Entity, &'a Reading)>,
    uptime: Option<f64>,
) -> Option<Diagnostic> {
    let mut reasons = all.filter_map(|(e, r)| match r {
        Reading::Words(words) if is_reason(e) => {
            let words = words.to_ascii_lowercase();
            let known = |(texts, ..): &&(&[&str], _, _)| texts.contains(&words.as_str());
            BAD_STARTS.iter().find(known)
        }
        _ => None,
    });
    let (_, tr, en) = reasons.next()?;
    match uptime {
        Some(s) if s >= HOUR => None,
        Some(_) => Some(finding(
            Severity::Warning,
            "esphome.reset",
            format!("Kart son bir saat içinde kendiliğinden yeniden başladı: {tr}."),
            format!("The board restarted by itself within the last hour: {en}."),
        )),
        // Without the time of the start it may have been months ago.
        None => Some(finding(
            Severity::Info,
            "esphome.reset",
            format!("Kart en son kendiliğinden yeniden başladı: {tr}."),
            format!("The last restart of the board was not wanted: {en}."),
        )),
    }
}
