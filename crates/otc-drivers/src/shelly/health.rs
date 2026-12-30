//! What is wrong with a device, and who else could switch it.

use otc_core::{Diagnostic, HealthReport, Metric, Severity};
use serde_json::Value;

use super::parts::{name_of, number, parts};
use crate::boards::text::{clean, finding, is_signal, metric};

const WEAK_SIGNAL: f64 = -80.0;
const LOW_BATTERY: f64 = 20.0;
const MAX_ERRORS: usize = 32;

/// Errors a part of the device reports: the word of the documentation, how bad it is, and
/// what it means for a person.
const ERRORS: [(&str, Severity, &str, &str); 10] = {
    use Severity::{Fault, Warning};
    [
        (
            "overtemp",
            Fault,
            "Aşırı ısındı, kendini kapattı. Yükü ve havalandırmayı denetleyin",
            "Too hot, it has switched off. Check load and ventilation",
        ),
        (
            "overpower",
            Fault,
            "Bağlı yük izin verilenden fazla güç çekiyor",
            "The load takes more power than allowed",
        ),
        (
            "overcurrent",
            Fault,
            "Bağlı yük izin verilenden fazla akım çekiyor",
            "The load takes more current than allowed",
        ),
        (
            "overvoltage",
            Fault,
            "Şebeke gerilimi çok yüksek",
            "The mains voltage is too high",
        ),
        (
            "undervoltage",
            Fault,
            "Şebeke gerilimi çok düşük",
            "The mains voltage is too low",
        ),
        (
            "obstruction",
            Fault,
            "Hareket bir engele takıldı",
            "Something blocks the movement",
        ),
        (
            "power_meter_failure",
            Fault,
            "Güç ölçümü bozuk",
            "The power meter has failed",
        ),
        (
            "read",
            Warning,
            "Sensör okunamıyor. Kablosunu denetleyin",
            "The sensor cannot be read. Check its wiring",
        ),
        (
            "out_of_range",
            Warning,
            "Ölçülen değer aralık dışında",
            "The measured value is out of range",
        ),
        (
            "cable_unplugged",
            Warning,
            "Sensör kablosu çıkmış",
            "The sensor cable is unplugged",
        ),
    ]
};

fn no_password() -> Diagnostic {
    finding(
        Severity::Warning,
        "shelly.no_password",
        "Parola yok: ağdaki herkes bu cihazı açıp kapatabilir ve ayarlarını değiştirebilir. Cihazın web sayfasında parola korumasını açın.",
        "There is no password: everybody on the network can switch this device and change its settings. Turn on the password protection on its web page.",
    )
}

/// An error of one part, by its key and the name to show. Every part has a code of its own:
/// one that recovers must not end the trouble of another.
fn error(word: &str, (key, shown): (&str, &str)) -> Diagnostic {
    match ERRORS.iter().find(|(known, ..)| *known == word) {
        Some((known, severity, tr, en)) => finding(
            *severity,
            &format!("shelly.{known}.{key}"),
            format!("{tr}: {shown}."),
            format!("{en}: {shown}."),
        ),
        None => finding(
            Severity::Warning,
            &format!("shelly.error.{word}.{key}"),
            format!("Cihaz bir hata bildiriyor ({word}): {shown}."),
            format!("The device reports an error ({word}): {shown}."),
        ),
    }
}

/// The device as a whole.
fn too_hot() -> Diagnostic {
    finding(
        Severity::Fault,
        "shelly.overtemp",
        "Aşırı ısındı, kendini kapattı. Yükü ve havalandırmayı denetleyin.",
        "Too hot, it has switched off. Check load and ventilation.",
    )
}

fn weak_signal(dbm: f64) -> Diagnostic {
    finding(
        Severity::Warning,
        "shelly.wifi",
        format!("Wi-Fi sinyali zayıf ({dbm} dBm). Erişim noktasını yaklaştırın."),
        format!("The Wi-Fi signal is weak ({dbm} dBm). Move the access point closer."),
    )
}

fn mqtt_lost() -> Diagnostic {
    finding(
        Severity::Warning,
        "shelly.mqtt_lost",
        "MQTT açık ama sunucuya bağlı değil. Sunucunun adresini, hesabı ve ağı denetleyin.",
        "MQTT is on but there is no connection to the broker. Check its address, the account and the network.",
    )
}

fn update(version: &str) -> Diagnostic {
    let version = clean(version, 40);
    finding(
        Severity::Info,
        "shelly.update",
        format!("Yeni bir sürüm var: {version}."),
        format!("A newer version is available: {version}."),
    )
}

fn metrics(uptime: &Value, free: &Value, signal: Option<f64>, hottest: Option<f64>) -> Vec<Metric> {
    let positive = |v: &Value| number(Some(v)).filter(|v| *v >= 0.0);
    [
        positive(uptime).map(|s| metric("uptime", ("Çalışma süresi", "Uptime"), s, "s")),
        positive(free).map(|bytes| {
            let kb = (bytes / 102.4).round() / 10.0;
            metric("heap_free", ("Boş bellek", "Free memory"), kb, "KB")
        }),
        signal.map(|s| metric("wifi_signal", ("Wi-Fi sinyali", "Wi-Fi signal"), s, "dBm")),
        hottest.map(|t| {
            let label = ("Cihaz sıcaklığı", "Device temperature");
            metric("temperature", label, t, "°C")
        }),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn signal(rssi: &Value) -> Option<f64> {
    let dbm = rssi.as_i64().and_then(|s| i32::try_from(s).ok());
    dbm.filter(|s| is_signal(*s)).map(f64::from)
}

/// The second generation and later.
pub fn judge(has_password: bool, status: &Value, config: &Value) -> HealthReport {
    use Severity::{Info, Warning};
    let mut found = Vec::new();
    // Codes that nobody could look for this time.
    let mut unjudged = Vec::new();
    if !has_password {
        found.push(no_password());
    }
    let mqtt = &config["mqtt"];
    let uses_mqtt = mqtt["enable"].as_bool() == Some(true);
    let connected = status["mqtt"]["connected"].as_bool();
    if mqtt["enable"].as_bool().is_none() {
        unjudged.extend(["shelly.mqtt_control", "shelly.mqtt_lost"].map(String::from));
    } else if uses_mqtt && connected.is_none() {
        unjudged.push("shelly.mqtt_lost".into());
    }
    // Two doors to the same relay; both are open as delivered.
    let doors = ["enable_control", "enable_rpc"];
    let open: Vec<&str> = doors
        .into_iter()
        .filter(|door| uses_mqtt && mqtt[*door].as_bool() == Some(true))
        .collect();
    if !open.is_empty() {
        let open = open.join(", ");
        found.push(finding(
            Warning,
            "shelly.mqtt_control",
            format!("MQTT sunucusuna yazabilen herkes bu cihazı parolasız yönetebilir ({open} açık). Gerekmiyorsa cihazın MQTT ayarlarında kapatın."),
            format!("Whoever may write to the MQTT broker can control this device without its password ({open} is on). Turn it off in the MQTT settings of the device if nobody needs it."),
        ));
    }
    if uses_mqtt && connected == Some(false) {
        found.push(mqtt_lost());
    }

    let all = parts(status);
    let mut errors: Vec<Diagnostic> = Vec::new();
    for part in &all {
        let shown = match name_of(config, part.key) {
            name if name.is_empty() => part.key.to_owned(),
            name => format!("{name} ({})", part.key),
        };
        let words = part.status.get("errors").and_then(Value::as_array);
        for word in words.into_iter().flatten().filter_map(Value::as_str) {
            // Some name the value as well: `out_of_range:voltage`. With a word that is not
            // known here, that is the only hint.
            let known = word.split(':').next().unwrap_or_default();
            let word = match ERRORS.iter().any(|(w, ..)| *w == known) {
                true => known.to_owned(),
                false => clean(word, 40),
            };
            let error = error(&word, (part.key, &shown));
            if !errors.iter().any(|e| e.code == error.code) {
                errors.push(error);
            }
        }
    }
    if errors.len() > MAX_ERRORS {
        errors.truncate(MAX_ERRORS);
        unjudged.push("shelly.error.".into());
        unjudged.extend(ERRORS.iter().map(|(word, ..)| format!("shelly.{word}.")));
    }
    found.extend(errors);

    for part in all.iter().filter(|p| p.kind == "devicepower") {
        let external = part.status.get("external");
        if external.and_then(|e| e["present"].as_bool()) == Some(true) {
            continue;
        }
        let code = format!("shelly.battery.{}", part.key);
        let battery = part.status.get("battery");
        match battery.and_then(|b| number(b.get("percent"))) {
            Some(percent) if percent < LOW_BATTERY => found.push(finding(
                Warning,
                &code,
                "Pil zayıf, yakında değiştirin.",
                "The battery is low, replace it soon.",
            )),
            Some(_) => {}
            None => unjudged.push(code),
        }
    }
    let signal = signal(&status["wifi"]["rssi"]);
    found.extend(signal.filter(|s| *s < WEAK_SIGNAL).map(weak_signal));
    unjudged.extend(signal.is_none().then(|| "shelly.wifi".into()));
    let sys = &status["sys"];
    if sys["restart_required"].as_bool() == Some(true) {
        found.push(finding(
            Info,
            "shelly.restart",
            "Bir ayar değişikliği yeniden başlatmayı bekliyor.",
            "A changed setting waits for a restart.",
        ));
    }
    let newer = sys["available_updates"]["stable"]["version"].as_str();
    found.extend(newer.map(update));

    let own = all.iter().filter(|p| {
        matches!(
            p.kind,
            "switch" | "light" | "rgb" | "rgbw" | "cct" | "rgbcct" | "cover"
        )
    });
    let hottest = own
        .filter_map(|p| number(p.status.get("temperature")?.get("tC")))
        .reduce(f64::max);
    HealthReport::of_computer(
        found,
        metrics(&sys["uptime"], &sys["ram_free"], signal, hottest),
    )
    .unjudged(unjudged)
}

/// The first generation.
pub fn judge_old(has_password: bool, status: &Value, settings: &Value) -> HealthReport {
    let mut found = Vec::new();
    // Codes that nobody could look for this time.
    let mut unjudged = Vec::new();
    if !has_password {
        found.push(no_password());
    }
    let connected = status["mqtt"]["connected"].as_bool();
    match (settings["mqtt"]["enable"].as_bool(), connected) {
        (Some(true), Some(false)) => found.push(mqtt_lost()),
        (None, _) | (Some(true), None) => unjudged.push("shelly.mqtt_lost".into()),
        _ => {}
    }
    match status["overtemperature"].as_bool() {
        Some(true) => found.push(too_hot()),
        Some(false) => {}
        None => unjudged.push("shelly.overtemp".into()),
    }
    let relays = status["relays"].as_array();
    if relays.is_none() {
        unjudged.push("shelly.overpower.".into());
    }
    for (i, relay) in (0..16).zip(relays.into_iter().flatten()) {
        let key = format!("relay:{i}");
        match relay["overpower"].as_bool() {
            Some(true) => found.push(error("overpower", (&key, &key))),
            Some(false) => {}
            None => unjudged.push(format!("shelly.overpower.{key}")),
        }
    }
    let signal = signal(&status["wifi_sta"]["rssi"]);
    found.extend(signal.filter(|s| *s < WEAK_SIGNAL).map(weak_signal));
    unjudged.extend(signal.is_none().then(|| "shelly.wifi".into()));
    if status["has_update"].as_bool() == Some(true) {
        let newer = status["update"]["new_version"].as_str();
        found.extend(newer.map(update));
    }
    let valid = status["tmp"]["is_valid"].as_bool() == Some(true);
    let hottest = number(status["tmp"].get("tC")).filter(|_| valid);
    HealthReport::of_computer(
        found,
        metrics(&status["uptime"], &status["ram_free"], signal, hottest),
    )
    .unjudged(unjudged)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn codes(report: &HealthReport) -> Vec<&str> {
        report.diagnostics.iter().map(|d| d.code.as_str()).collect()
    }

    #[test]
    fn control_over_mqtt_only_counts_while_mqtt_is_on() {
        let of = |enable, control, rpc| {
            let mqtt = json!({"enable": enable, "enable_control": control, "enable_rpc": rpc});
            let report = judge(true, &json!({}), &json!({"mqtt": mqtt}));
            report.diagnostics.first().map(|d| d.text.en.clone())
        };
        assert!(
            of(true, true, true)
                .unwrap()
                .contains("enable_control, enable_rpc")
        );
        assert!(
            of(true, false, true)
                .unwrap()
                .contains("(enable_rpc is on)")
        );
        assert_eq!(
            (of(true, false, false), of(false, true, true)),
            (None, None)
        );
    }

    #[test]
    fn errors_name_the_part_and_unknown_ones_are_shown_as_they_are() {
        let status = json!({
            "switch:0": {"errors": ["overtemp", "melted\u{202e}"]},
            "switch:1": {"errors": ["overtemp"]},
            "pm1:0": {"errors": ["out_of_range:voltage", "out_of_range:apower"]},
            "cover:0": {"errors": ["cal_abort:timeout_open"]},
        });
        let config = json!({"switch:1": {"name": "Fan"}});
        let report = judge(true, &status, &config);
        assert_eq!(
            codes(&report),
            [
                // What is behind the colon is the reason here.
                "shelly.error.cal_abort:timeout_open.cover:0",
                "shelly.out_of_range.pm1:0",
                "shelly.overtemp.switch:0",
                "shelly.error.melted.switch:0",
                "shelly.overtemp.switch:1"
            ]
        );
        let texts: Vec<_> = report.diagnostics.iter().map(|d| &d.text.en).collect();
        assert!(texts[0].contains("(cal_abort:timeout_open)"), "{texts:?}");
        assert!(texts[1].ends_with(": pm1:0."), "{texts:?}");
        assert!(texts[4].ends_with(": Fan (switch:1)."), "{texts:?}");
    }

    #[test]
    fn what_a_long_list_of_errors_leaves_out_stays_open() {
        let of = |n: usize| {
            let words: Vec<String> = (0..n).map(|i| format!("e{i}")).collect();
            judge(true, &json!({"switch:0": {"errors": words}}), &json!({}))
        };
        let last = format!("shelly.error.e{MAX_ERRORS}.switch:0");
        assert!(!of(MAX_ERRORS).leaves_open(&last));
        let cut = of(MAX_ERRORS + 1);
        assert_eq!(cut.diagnostics.len(), MAX_ERRORS);
        assert!(cut.leaves_open(&last) && cut.leaves_open("shelly.overtemp.switch:0"));
        assert!(!cut.leaves_open("shelly.no_password"));
    }

    #[test]
    fn a_battery_counts_only_without_a_cable() {
        let of = |present| {
            let status = json!({"devicepower:0":
                {"battery": {"percent": 9}, "external": {"present": present}}});
            codes(&judge(true, &status, &json!({}))).len()
        };
        assert_eq!((of(false), of(true)), (1, 0));
        let unknown = json!({"devicepower:0": {"battery": {"percent": null}}});
        assert!(judge(true, &unknown, &json!({})).leaves_open("shelly.battery.devicepower:0"));
    }

    #[test]
    fn relays_of_the_first_generation_have_a_finding_each() {
        let relays = json!([{"overpower": true}, {"overpower": false}, {}, {"overpower": true}]);
        let report = judge_old(true, &json!({"relays": relays}), &json!({}));
        assert_eq!(
            codes(&report),
            ["shelly.overpower.relay:0", "shelly.overpower.relay:3"]
        );
        assert!(!report.leaves_open("shelly.overpower.relay:1"));
        assert!(report.leaves_open("shelly.overpower.relay:2"));
    }

    #[test]
    fn nothing_is_said_about_values_that_are_missing() {
        for odd in [
            json!({}),
            json!([]),
            json!({"sys": 1, "wifi": {"rssi": "x"}, "mqtt": []}),
        ] {
            for report in [judge(true, &odd, &odd), judge_old(true, &odd, &odd)] {
                assert!(report.metrics.is_empty() && report.diagnostics.is_empty());
                assert!(
                    report.leaves_open("shelly.wifi") && report.leaves_open("shelly.mqtt_lost")
                );
            }
            assert!(judge(true, &odd, &odd).leaves_open("shelly.mqtt_control"));
            let old = judge_old(true, &odd, &odd);
            assert!(
                old.leaves_open("shelly.overtemp") && old.leaves_open("shelly.overpower.relay:0")
            );
        }
        // It is on, and the status does not tell whether it is connected.
        let report = judge(true, &json!({}), &json!({"mqtt": {"enable": true}}));
        assert!(report.leaves_open("shelly.mqtt_lost"));
        assert!(!report.leaves_open("shelly.mqtt_control"));
    }
}
