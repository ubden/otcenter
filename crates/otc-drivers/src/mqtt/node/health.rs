//! Judges the health of a board by chapter 5 of the contract.

use std::time::Duration;

use otc_core::{Contact, Diagnostic, HealthReport, Metric, RunMode, Severity};

use super::{
    super::text::{clean, finding, is_signal, metric},
    wire::{Health, Status},
};

const HOUR: u64 = 3600;
/// After this time a new program that nobody confirmed should have gone back by itself.
const CONFIRM: u64 = 180;

/// A start that nobody wanted, with its reason in words.
fn bad_reset(reason: &str) -> Option<(&'static str, &'static str)> {
    Some(match reason {
        "panic" => ("program hatası", "a program error"),
        "int_wdt" | "task_wdt" | "wdt" => (
            "program takıldı, bekçi devreye girdi",
            "the program hung and the watchdog stepped in",
        ),
        "brownout" => (
            "besleme gerilimi düştü; adaptörü ve kabloyu denetleyin",
            "the supply voltage dropped; check power supply and cable",
        ),
        "power_glitch" => (
            "beslemede kısa kesinti; adaptörü ve kabloyu denetleyin",
            "a short break in the supply; check power supply and cable",
        ),
        "cpu_lockup" => ("işlemci kilitlendi", "the processor locked up"),
        _ => return None,
    })
}

/// The last health message.
pub struct Told {
    pub health: Health,
    /// The time since it came.
    pub age: Duration,
    /// By the broker. Nobody knows when the board wrote it.
    pub is_stored: bool,
}

/// `alive` says whether the board has spoken since we listen, or all we have was stored by
/// the broker.
pub fn judge(status: &Status, told: Option<Told>, alive: bool) -> HealthReport {
    use Severity::{Info, Warning};
    let mut found: Vec<Diagnostic> = Vec::new();
    let mut metrics: Vec<Metric> = Vec::new();
    let small = status.chip.as_deref() == Some("esp8266");
    // A stored message may be older than a warning that still stands.
    let fresh = told.as_ref().filter(|t| !t.is_stored);
    let open = unread(status, fresh.map(|t| &t.health));
    if status.returned == Some(true) {
        found.push(finding(
            Warning,
            "node.returned",
            "Yeni program tutunamadı, eskisi çalışıyor. Yüklenen programı denetleyin.",
            "The new program did not hold, the old one is running. Check the program that was loaded.",
        ));
    }
    let known = told.is_some();
    if let Some(Told { health: h, age, .. }) = told {
        let up = h.up.map(|s| s.saturating_add(age.as_secs()));
        let rssi = h.rssi.filter(|r| is_signal(*r));
        if let Some((tr, en)) = h.reset.as_deref().and_then(bad_reset)
            && up.is_some_and(|s| s < HOUR)
        {
            found.push(finding(
                Warning,
                "node.reset",
                format!("Kart son bir saat içinde kendiliğinden yeniden başladı: {tr}."),
                format!("The board restarted by itself within the last hour: {en}."),
            ));
        }
        if status.confirmed == Some(false) && up.is_some_and(|s| s > CONFIRM) {
            found.push(finding(
                Warning,
                "node.unconfirmed",
                "Yeni program üç dakikadır onaylanmadı. Yükleme işine bakın; kart eski programa dönebilir.",
                "The new program has not been confirmed for three minutes. Look at the load job; the board may go back to the old one.",
            ));
        }
        let least = if small { 6 } else { 20 };
        if let Some(free) = h.heap_min.filter(|b| *b < least * 1024) {
            let kb = free / 1024;
            found.push(finding(
                Warning,
                "node.memory",
                format!("Boş bellek {kb} KB'a kadar düştü. Program yakında durabilir; bellek kullanımını denetleyin."),
                format!("Free memory went down to {kb} KB. The program may stop soon; check its use of memory."),
            ));
        }
        if let Some(rssi) = rssi.filter(|r| *r < -80) {
            found.push(finding(
                Warning,
                "node.wifi",
                format!("Wi-Fi sinyali zayıf ({rssi} dBm). Erişim noktasını yaklaştırın veya anteni denetleyin."),
                format!("The Wi-Fi signal is weak ({rssi} dBm). Move the access point closer or check the antenna."),
            ));
        }
        if h.crash == Some(true) {
            found.push(finding(
                Info,
                "node.crash",
                "Kartta bir çökme kaydı duruyor. Programı yazan kişi USB ile okuyabilir.",
                "The board keeps a crash record. Whoever wrote the program can read it over USB.",
            ));
        }
        let mut add = |id: &str, label, value: Option<f64>, unit: &str| {
            metrics.extend(value.map(|v| metric(id, label, v, unit)));
        };
        let bytes = |v: Option<u64>| v.map(|b| b as f64 / 1024.0);
        // What the message said, not what a clock would add since.
        add(
            "uptime",
            ("Çalışma süresi", "Uptime"),
            h.up.map(|s| s as f64),
            "s",
        );
        add(
            "heap_free",
            ("Boş bellek", "Free memory"),
            bytes(h.heap),
            "KB",
        );
        add(
            "heap_min",
            ("En düşük boş bellek", "Lowest free memory"),
            bytes(h.heap_min),
            "KB",
        );
        add(
            "heap_block",
            ("En büyük bellek parçası", "Largest memory block"),
            bytes(h.block),
            "KB",
        );
        add(
            "wifi_signal",
            ("Wi-Fi sinyali", "Wi-Fi signal"),
            rssi.map(f64::from),
            "dBm",
        );
    }
    if known && alive {
        return HealthReport::of_computer(found, metrics).unjudged(open);
    }
    found.push(if known {
        finding(
            Info,
            "mqtt.retained",
            "Kart, izleme başladığından beri henüz konuşmadı. Gösterilenler MQTT sunucusunda saklı son değerlerdir.",
            "The board has not spoken since watching began. What is shown are the last values the MQTT broker kept.",
        )
    } else {
        finding(
            Info,
            "node.no_health",
            "Karttan güncel sağlık bilgisi gelmedi. Bir dakika sonra yeniden bakın; sürerse karttaki programı denetleyin.",
            "No recent health values came from the board. Look again in a minute; if it stays like this, check the program on the board.",
        )
    });
    HealthReport {
        contact: if alive {
            Contact::Device
        } else {
            Contact::Kept
        },
        ..HealthReport::assess(RunMode::Unknown, found, metrics)
    }
    .unjudged(open)
}

/// Codes that nobody can judge: the message did not come or a value is not in it.
fn unread(status: &Status, h: Option<&Health>) -> Vec<String> {
    let up = h.and_then(|h| h.up);
    let has_reason = h.is_some_and(|h| h.reset.is_some());
    [
        ("node.returned", status.returned.is_none()),
        // Whoever has run for an hour is past it, whatever the reason was.
        ("node.reset", up.is_none_or(|s| s < HOUR && !has_reason)),
        (
            "node.unconfirmed",
            status.confirmed.is_none() || (status.confirmed == Some(false) && up.is_none()),
        ),
        ("node.memory", h.is_none_or(|h| h.heap_min.is_none())),
        ("node.wifi", !h.and_then(|h| h.rssi).is_some_and(is_signal)),
    ]
    .into_iter()
    .filter(|(_, is_unread)| *is_unread)
    .map(|(code, _)| code.into())
    .collect()
}

/// Why a board refused, in the fixed words of the contract.
pub fn refusal(why: Option<&str>) -> String {
    match why {
        Some("busy") => "the board is busy".into(),
        Some(other) => format!("the board refused: {}", clean(other, 40)),
        None => "the board refused".into(),
    }
}

#[cfg(test)]
mod tests {
    use otc_core::Condition;

    use super::{super::wire::parse, *};

    fn told(health: &str, is_stored: bool) -> Option<Told> {
        Some(Told {
            health: parse(format!(r#"{{"v":1{health}}}"#).as_bytes()).unwrap(),
            age: Duration::ZERO,
            is_stored,
        })
    }

    fn judged(status: &str, health: &str) -> HealthReport {
        let status = parse(format!(r#"{{"v":1,"online":true{status}}}"#).as_bytes()).unwrap();
        judge(&status, told(health, false), true)
    }

    fn codes(r: &HealthReport) -> Vec<&str> {
        r.diagnostics.iter().map(|d| d.code.as_str()).collect()
    }

    #[test]
    fn every_limit_of_the_contract() {
        for (status, health, expected) in [
            ("", r#","up":86400,"reset":"power_on""#, &[][..]),
            ("", r#","up":3599,"reset":"brownout""#, &["node.reset"]),
            ("", r#","up":3600,"reset":"brownout""#, &[]),
            ("", r#","up":10,"reset":"software""#, &[]),
            ("", r#","reset":"panic""#, &[]),
            ("", r#","heap_min":20479"#, &["node.memory"]),
            ("", r#","heap_min":20480"#, &[]),
            (r#","chip":"esp8266""#, r#","heap_min":6144"#, &[]),
            (
                r#","chip":"esp8266""#,
                r#","heap_min":6143"#,
                &["node.memory"],
            ),
            ("", r#","rssi":-81"#, &["node.wifi"]),
            ("", r#","rssi":-80"#, &[]),
            ("", r#","rssi":31"#, &[]),
            (r#","returned":true"#, "", &["node.returned"]),
            (
                r#","confirmed":false"#,
                r#","up":181"#,
                &["node.unconfirmed"],
            ),
            (r#","confirmed":false"#, r#","up":180"#, &[]),
        ] {
            let report = judged(status, health);
            assert_eq!(codes(&report), expected, "{status} {health}");
            let well = expected.is_empty();
            assert_eq!(report.condition == Condition::Ok, well);
        }
    }

    #[test]
    fn a_missing_value_is_no_metric() {
        // 31 is what the radio of an ESP8266 says without a connection.
        let report = judged("", r#","up":5,"rssi":31"#);
        let ids: Vec<&str> = report.metrics.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["uptime"]);
    }

    #[test]
    fn stored_values_give_no_verdict_but_keep_their_warnings() {
        let status = parse(br#"{"v":1,"online":true}"#).unwrap();
        let quiet = judge(&status, told(r#","up":5"#, true), false);
        assert_eq!(quiet.condition, Condition::Unknown);
        assert_eq!(codes(&quiet), ["mqtt.retained"]);
        let weak = judge(&status, told(r#","rssi":-90"#, true), false);
        assert_eq!(weak.condition, Condition::Warning);
        assert_eq!(codes(&judge(&status, None, true)), ["node.no_health"]);
    }

    #[test]
    fn what_a_board_does_not_tell_is_not_over() {
        let (all, told) = (
            r#","up":5,"heap_min":90000,"rssi":-60,"reset":"power_on""#,
            r#","confirmed":true,"returned":false"#,
        );
        assert_eq!(judged(told, all).unjudged, [""; 0]);
        for (left_out, code) in [
            (r#","up":5"#, "node.reset"),
            (r#","reset":"power_on""#, "node.reset"),
            (r#","heap_min":90000"#, "node.memory"),
            (r#","rssi":-60"#, "node.wifi"),
        ] {
            let report = judged(told, &all.replace(left_out, ""));
            assert_eq!(report.unjudged, [code], "{left_out}");
        }
        assert_eq!(
            judged("", all).unjudged,
            ["node.returned", "node.unconfirmed"]
        );
        // After an hour the reason of the start does not matter.
        let old = r#","up":3600,"heap_min":90000,"rssi":-60"#;
        assert_eq!(judged(told, old).unjudged, [""; 0]);
    }

    /// The board has sent its pins, and its health only comes once a minute.
    #[test]
    fn stored_values_end_no_warning() {
        let status = br#"{"v":1,"online":true,"confirmed":true,"returned":false}"#;
        let well = r#","up":7200,"heap_min":90000,"rssi":-60,"reset":"power_on""#;
        let judged = |is_stored| judge(&parse(status).unwrap(), told(well, is_stored), true);
        assert_eq!(judged(false).unjudged, [""; 0]);
        let report = judged(true);
        assert_eq!(
            (report.contact, report.condition),
            (Contact::Device, Condition::Ok)
        );
        assert_eq!(report.unjudged, ["node.reset", "node.memory", "node.wifi"]);
    }
}
