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

pub fn judge(is_sealed: bool, entities: &[Entity], readings: &[Reading]) -> HealthReport {
    use Severity::{Info, Warning};
    let all = || entities.iter().zip(readings);
    let names = |wanted: &dyn Fn(&Entity, &Reading) -> bool| {
        let found = all().filter(|(e, r)| wanted(e, r));
        found.map(|(e, _)| e.name.as_str()).collect::<Vec<_>>()
    };
    let mut found = Vec::new();
    if !is_sealed {
        found.push(finding(
            Warning,
            "esphome.no_encryption",
            "Bağlantı şifresiz: ağdaki herkes bu kartı okuyabilir ve yönetebilir. ESPHome ayarında api: altına encryption: key: ekleyin, aynı anahtarı burada parola olarak girin.",
            "The connection is not encrypted: everybody on the network can read and control this board. Add encryption: key: below api: in its ESPHome configuration and enter the same key here as the password.",
        ));
    }
    let problems =
        names(&|e, r| e.is("binary_sensor") && e.class == "problem" && *r == Reading::Level(1.0));
    if !problems.is_empty() {
        let list = some_of(&problems);
        found.push(finding(
            Warning,
            "esphome.problem",
            format!("Kart bir sorun bildiriyor: {list}."),
            format!("The board reports a problem: {list}."),
        ));
    }
    let failed = names(&|e, r| e.is("sensor") && *r == Reading::Failed);
    if !failed.is_empty() {
        let list = some_of(&failed);
        found.push(finding(
            Warning,
            "esphome.sensor_failed",
            format!("Okunamayan sensörler var: {list}. Kablosunu ve beslemesini denetleyin."),
            format!("Some sensors cannot be read: {list}. Check their wiring and supply."),
        ));
    }
    let silent = names(&|_, r| matches!(r, Reading::Missing | Reading::Silent));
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
    found.extend(restart(all(), uptime));
    let metrics: Vec<Metric> = [
        uptime.map(|s| metric("uptime", ("Çalışma süresi", "Uptime"), s, "s")),
        signal.map(|s| metric("wifi_signal", ("Wi-Fi sinyali", "Wi-Fi signal"), s, "dBm")),
    ]
    .into_iter()
    .flatten()
    .collect();
    HealthReport::of_computer(found, metrics)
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
        Reading::Words(words) if e.is("text_sensor") && e.is_diagnostic => {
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
