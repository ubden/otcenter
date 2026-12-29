//! What is wrong with a device, and who else could switch it.

use otc_core::{Diagnostic, HealthReport, Metric, Severity};
use serde_json::Value;

use super::parts::{name_of, number, parts};
use crate::boards::{
    some_of,
    text::{clean, finding, is_signal, metric},
};

const WEAK_SIGNAL: f64 = -80.0;
const LOW_BATTERY: f64 = 20.0;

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

fn error(word: &str, places: &[&str]) -> Diagnostic {
    // Without a place it is the device as a whole.
    let places = match places {
        [] => String::new(),
        places => format!(": {}", some_of(places)),
    };
    match ERRORS.iter().find(|(known, ..)| *known == word) {
        Some((known, severity, tr, en)) => finding(
            *severity,
            &format!("shelly.{known}"),
            format!("{tr}{places}."),
            format!("{en}{places}."),
        ),
        None => finding(
            Severity::Warning,
            "shelly.error",
            format!("Cihaz bir hata bildiriyor ({word}){places}."),
            format!("The device reports an error ({word}){places}."),
        ),
    }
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
    if !has_password {
        found.push(no_password());
    }
    let mqtt = &config["mqtt"];
    let uses_mqtt = mqtt["enable"].as_bool() == Some(true);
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
    if uses_mqtt && status["mqtt"]["connected"].as_bool() == Some(false) {
        found.push(mqtt_lost());
    }

    let all = parts(status);
    let shown: Vec<String> = all
        .iter()
        .map(|p| match name_of(config, p.key) {
            name if name.is_empty() => p.key.to_owned(),
            name => format!("{name} ({})", p.key),
        })
        .collect();
    let mut errors: Vec<(String, Vec<&str>)> = Vec::new();
    for (part, shown) in all.iter().zip(&shown) {
        let words = part.status.get("errors").and_then(Value::as_array);
        for word in words.into_iter().flatten().filter_map(Value::as_str) {
            // Some name the value as well: `out_of_range:voltage`. With a word that is not
            // known here, that is the only hint.
            let known = word.split(':').next().unwrap_or_default();
            let word = match ERRORS.iter().any(|(w, ..)| *w == known) {
                true => known.to_owned(),
                false => clean(word, 40),
            };
            let has_room = errors.len() < 32;
            match errors.iter_mut().find(|(w, _)| *w == word) {
                Some((_, places)) if places.last() == Some(&shown.as_str()) => {}
                Some((_, places)) => places.push(shown),
                None if has_room => errors.push((word, vec![shown])),
                None => {}
            }
        }
    }
    found.extend(errors.iter().map(|(word, places)| error(word, places)));

    let runs_out = all.iter().any(|p| {
        let battery = p
            .status
            .get("battery")
            .and_then(|b| number(b.get("percent")));
        let external = p
            .status
            .get("external")
            .and_then(|e| e["present"].as_bool());
        p.kind == "devicepower"
            && external != Some(true)
            && battery.is_some_and(|b| b < LOW_BATTERY)
    });
    if runs_out {
        found.push(finding(
            Warning,
            "shelly.battery",
            "Pil zayıf, yakında değiştirin.",
            "The battery is low, replace it soon.",
        ));
    }
    let signal = signal(&status["wifi"]["rssi"]);
    found.extend(signal.filter(|s| *s < WEAK_SIGNAL).map(weak_signal));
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
}

/// The first generation.
pub fn judge_old(has_password: bool, status: &Value, settings: &Value) -> HealthReport {
    let mut found = Vec::new();
    if !has_password {
        found.push(no_password());
    }
    if settings["mqtt"]["enable"].as_bool() == Some(true)
        && status["mqtt"]["connected"].as_bool() == Some(false)
    {
        found.push(mqtt_lost());
    }
    if status["overtemperature"].as_bool() == Some(true) {
        found.push(error("overtemp", &[]));
    }
    let relays = status["relays"].as_array().into_iter().flatten().take(16);
    let too_much: Vec<String> = (0..)
        .zip(relays)
        .filter(|(_, r)| r["overpower"].as_bool() == Some(true))
        .map(|(i, _): (u32, _)| format!("relay:{i}"))
        .collect();
    if !too_much.is_empty() {
        let places: Vec<&str> = too_much.iter().map(String::as_str).collect();
        found.push(error("overpower", &places));
    }
    let signal = signal(&status["wifi_sta"]["rssi"]);
    found.extend(signal.filter(|s| *s < WEAK_SIGNAL).map(weak_signal));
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
                "shelly.error",
                "shelly.out_of_range",
                "shelly.overtemp",
                "shelly.error"
            ]
        );
        let texts: Vec<_> = report.diagnostics.iter().map(|d| &d.text.en).collect();
        // What is behind the colon is the reason here.
        assert!(texts[0].contains("(cal_abort:timeout_open)"), "{texts:?}");
        assert!(texts[1].ends_with(": pm1:0."), "{texts:?}");
        assert!(
            texts[2].ends_with(": switch:0, Fan (switch:1)."),
            "{texts:?}"
        );
        assert!(texts[3].contains("(melted)"), "{texts:?}");
    }

    #[test]
    fn a_battery_counts_only_without_a_cable() {
        let of = |present| {
            let status = json!({"devicepower:0":
                {"battery": {"percent": 9}, "external": {"present": present}}});
            codes(&judge(true, &status, &json!({}))).len()
        };
        assert_eq!((of(false), of(true)), (1, 0));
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
            }
        }
    }
}
