//! Words that both drivers use for what they find.

use std::time::Duration;

use otc_core::{Contact, Diagnostic, HealthReport, Metric, RunMode, Severity, Text};

use super::super::text::finding;

/// Zigbee2MQTT itself waits this long before it gives up a device with a battery.
pub const LONG_SILENCE: Duration = Duration::from_secs(25 * 3600);

/// What is known although nobody has just spoken. It is no verdict.
pub fn kept(found: Vec<Diagnostic>, metrics: Vec<Metric>) -> HealthReport {
    HealthReport {
        contact: Contact::Kept,
        ..HealthReport::assess(RunMode::Unknown, found, metrics)
    }
}

pub fn no_installation() -> Diagnostic {
    finding(
        Severity::Info,
        "zigbee.no_bridge",
        "Bu ana konuda Zigbee2MQTT duyulmadı. Ana konu yanlış olabilir, hesabın okuma yetkisi eksik olabilir ya da kalıcı iletiler kapalı olabilir.",
        "No Zigbee2MQTT was heard under this base topic. The topic may be wrong, the account may not be allowed to read it, or retained messages may be turned off.",
    )
}

/// `Zigbee2MQTT` writes `online` once, and the broker repeats it for ever.
pub fn not_live() -> Diagnostic {
    finding(
        Severity::Info,
        "zigbee.not_live",
        "Zigbee2MQTT çevrimiçi yazmış, ama şu anda canlı ileti duyulmuyor.",
        "Zigbee2MQTT has written that it is online, but nothing live is heard at the moment.",
    )
}

/// In whole minutes, hours or days.
pub fn duration(time: Duration) -> Text {
    let minutes = time.as_secs() / 60;
    let of = |n: u64, tr: &str, en: &str| {
        let plural = if n == 1 { "" } else { "s" };
        Text::new(format!("{n} {tr}"), format!("{n} {en}{plural}"))
    };
    match minutes {
        0..120 => of(minutes, "dakika", "minute"),
        120..2880 => of(minutes / 60, "saat", "hour"),
        _ => of(minutes / 1440, "gün", "day"),
    }
}

/// The first few names, and how many more there are.
pub fn some_of(names: &[String]) -> Text {
    const SHOWN: usize = 3;
    let list = names[..names.len().min(SHOWN)].join(", ");
    match names.len().saturating_sub(SHOWN) {
        0 => Text::new(&list, &list),
        more => Text::new(
            format!("{list} ve {more} tane daha"),
            format!("{list} and {more} more"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_told_in_a_fitting_unit() {
        let of = |minutes: u64| duration(Duration::from_secs(minutes * 60));
        assert_eq!(of(1), Text::new("1 dakika", "1 minute"));
        assert_eq!(of(119), Text::new("119 dakika", "119 minutes"));
        assert_eq!(of(26 * 60), Text::new("26 saat", "26 hours"));
        assert_eq!(of(3 * 24 * 60), Text::new("3 gün", "3 days"));
    }

    #[test]
    fn long_lists_are_cut() {
        let names: Vec<String> = ["a", "b", "c", "d", "e"].map(String::from).into();
        assert_eq!(some_of(&names[..2]).tr, "a, b");
        assert_eq!(some_of(&names).en, "a, b, c and 2 more");
    }
}
