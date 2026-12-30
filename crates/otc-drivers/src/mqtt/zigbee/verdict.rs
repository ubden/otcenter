//! What can be said about one device. It cannot be asked anything: a question would cost
//! its battery, and a sleeping device would not hear it. So the last messages count, and
//! silence is never taken for a defect.

use std::time::Duration;

use otc_core::{Condition, Diagnostic, HealthReport, IoPoint, LAST_HEARD, Metric, Severity, Text};
use tokio::time::Instant;

use super::{
    super::text::{finding, metric},
    bridge::{Bridge, Voice},
    health::{LONG_SILENCE, duration, kept, not_live},
    member::{Interview, Kind, Member},
    readings::Readings,
    wire::Info,
};

/// After its start Zigbee2MQTT repeats values that it had stored; they do not show that a
/// device has spoken.
const REPEATING: Duration = Duration::from_secs(60);
/// Percent.
const LOW_BATTERY: f64 = 10.0;
const MAX_METRICS: usize = 24;
const LINK_QUALITY: &str = "linkquality";
const BATTERY: &str = "zigbee.battery";

/// What the installation knows about one device.
pub struct Behind {
    pub online: Option<bool>,
    pub has_list: bool,
    pub member: Option<Member>,
    /// Zigbee2MQTT decides whether it can be reached.
    pub watched: bool,
    pub splits_values: bool,
    voice: Voice,
    longest_silence: Duration,
    /// Values that came before may only have been repeated.
    news_from: Instant,
    /// The same, if somebody saw it start.
    repeated_until: Option<Instant>,
    counted: Option<Duration>,
    stood_still: Option<Duration>,
}

impl Behind {
    /// `listening` is for how long we would have heard the installation.
    pub fn of(bridge: &Bridge, ieee: &str, listening: Duration) -> Self {
        let info = bridge.info.as_ref();
        let members = bridge.members.as_ref();
        let member = members.and_then(|m| m.all.get(ieee)).cloned();
        // It may have started just before we came, and then nobody saw it.
        let opened = Instant::now() - listening;
        let start = bridge.woke.map_or(opened, |woke| woke.max(opened));
        Self {
            online: bridge.online,
            has_list: members.is_some(),
            watched: member.as_ref().is_some_and(|m| !m.disabled)
                && info.is_some_and(|i| i.watches(ieee)),
            member,
            splits_values: info.is_some_and(Info::splits_values),
            voice: bridge.voice(listening),
            longest_silence: info.and_then(Info::longest_silence).unwrap_or(LONG_SILENCE),
            news_from: start + REPEATING,
            repeated_until: bridge.woke.map(|woke| woke + REPEATING),
            counted: bridge.counted(ieee),
            stood_still: bridge.stood_still(ieee),
        }
    }

    /// Marks what is only known from stored messages while the installation is not heard.
    pub fn mark(&self, report: HealthReport) -> HealthReport {
        match self.voice {
            Voice::Live => report,
            _ => report.unsure(),
        }
    }

    /// Whether the installation speaks. A message of the device, even a repeated one, shows
    /// it as well.
    pub fn voice(&self, readings: &Readings) -> Voice {
        match readings.live {
            Some(at) if at.elapsed() <= self.longest_silence => Voice::Live,
            _ => self.voice,
        }
    }

    /// The inputs and outputs of the device. `None` when the installation has been silent
    /// for too long, because then their values may be old.
    pub fn points(&self, member: &Member, readings: &Readings) -> Option<Vec<IoPoint>> {
        let points = member.exposes.iter().filter_map(|e| readings.point(e));
        match self.voice(readings) {
            Voice::Overdue(_) => None,
            Voice::Live | Voice::NotYet => Some(points.collect()),
        }
    }
}

/// `reach` is what Zigbee2MQTT says about reaching the device, if it watches it and speaks.
pub fn judge(
    behind: &Behind,
    member: &Member,
    readings: &Readings,
    reach: Option<bool>,
) -> HealthReport {
    let news = readings.live.filter(|at| *at >= behind.news_from);
    let heard = [readings.seen(), behind.counted, news.map(|at| at.elapsed())];
    let heard = heard.into_iter().flatten().min();

    let mut found = about(member, readings, behind);
    let mut metrics = metrics(member, readings);
    metrics.extend(heard.map(|t| {
        let label = ("Son duyulmasından beri", "Since last heard");
        metric(LAST_HEARD, label, t.as_secs_f64().round(), "s")
    }));
    if member.disabled {
        found.push(finding(
            Severity::Info,
            "zigbee.disabled",
            "Cihaz Zigbee2MQTT'de devre dışı bırakılmış; durumu değerlendirilmez.",
            "The device is disabled in Zigbee2MQTT; its state is not judged.",
        ));
        return behind.mark(kept(found, metrics));
    }
    // A stored message may say that the device spoke this morning although the computer of
    // the installation broke down at noon.
    if reach.is_none() && behind.voice(readings) != Voice::Live {
        found.push(not_live());
        return kept(found, metrics).unsure();
    }
    if reach == Some(true) || heard.is_some_and(|t| t <= LONG_SILENCE) {
        // A value that somebody had stored may be older than an alarm that still stands.
        let has_said = |property: &str| readings.has_said(property, behind.repeated_until);
        let (mut open, mut is_blind) = (vec![], false);
        for e in member.exposes.iter().filter(|e| alarm(&e.name).is_some()) {
            let is_on = readings.is_on(e);
            is_blind |= is_on.is_none();
            let is_over = is_on == Some(false) && has_said(&e.property);
            if is_on != Some(true) && !is_over {
                open.push(alarm_code(&e.property));
            }
        }
        if is_blind && !behind.splits_values {
            found.push(finding(
                Severity::Info,
                "zigbee.no_value",
                "Sensörün alarm değeri henüz gelmedi, bu yüzden tehlike olup olmadığı bilinmiyor. Zigbee2MQTT'de bu cihaz için retain açılırsa son değer hemen okunur.",
                "The alarm value of the sensor has not arrived yet, so nobody knows whether there is danger. With retain turned on for this device in Zigbee2MQTT, the last value can be read at once.",
            ));
        }
        let percent = readings.number("battery").map(|_| "battery");
        let word = readings.knows("battery_low").then_some("battery_low");
        let told: Vec<_> = percent.into_iter().chain(word).collect();
        if told.is_empty() || !told.into_iter().all(has_said) {
            open.push(BATTERY.into());
        }
        // Without its description nobody knows which of its values are alarms.
        if member.exposes.is_empty() {
            open.push(alarm_code(""));
        }
        let report = HealthReport::of_computer(found, metrics).unjudged(open);
        return match report.condition {
            Condition::Ok if is_blind => HealthReport {
                condition: Condition::Reachable,
                ..report
            },
            _ => report,
        };
    }
    // A time or a counter proves silence. That no value came does not: many messages of a
    // device carry none.
    let silent = readings.seen().or(behind.stood_still);
    if let Some(time) = silent.filter(|t| *t > LONG_SILENCE).map(duration) {
        found.push(finding(
            Severity::Info,
            "zigbee.quiet",
            format!(
                "{} boyunca duyulmadı. Bazı cihazlar yalnızca bir şey değişince konuşur.",
                time.tr
            ),
            format!(
                "Not heard for {}. Some devices speak only when something changes.",
                time.en
            ),
        ));
    } else if heard.is_none() {
        found.push(finding(
            Severity::Info,
            "zigbee.not_heard",
            "Zigbee2MQTT cihazı listeliyor, cihaz henüz duyulmadı.",
            "Zigbee2MQTT lists the device, but it has not been heard yet.",
        ));
    }
    kept(found, metrics)
}

/// Findings that do not depend on when the device last spoke.
fn about(member: &Member, readings: &Readings, behind: &Behind) -> Vec<Diagnostic> {
    use Severity::{Info, Warning};
    let mut found = Vec::new();
    // An event keeps these words for ever, so they name no time that runs on.
    let age = |property: &str| match readings.age(property) {
        Some(_) => Text::default(),
        None => Text::new(
            " Eski bir kayıt, yaşı bilinmiyor.",
            " A stored value of unknown age.",
        ),
    };
    for expose in &member.exposes {
        if let Some(what) = alarm(&expose.name).filter(|_| readings.is_on(expose) == Some(true)) {
            let age = age(&expose.property);
            // Gas and water are two alarms, and each of them has its own end.
            found.push(finding(
                Warning,
                &alarm_code(&expose.property),
                format!("{}.{}", what.tr, age.tr),
                format!("{}.{}", what.en, age.en),
            ));
        }
    }
    let percent = readings.number("battery").filter(|b| *b <= LOW_BATTERY);
    let low = readings.is_true("battery_low");
    if percent.is_some() || low {
        let property = if percent.is_some() {
            "battery"
        } else {
            "battery_low"
        };
        let age = age(property);
        let level = percent.map(|b| Text::new(format!(" (%{b})"), format!(" ({b}%)")));
        let level = level.unwrap_or_default();
        found.push(finding(
            Warning,
            BATTERY,
            format!("Pil zayıf{}. Pili değiştirin.{}", level.tr, age.tr),
            format!("The battery is low{}. Replace it.{}", level.en, age.en),
        ));
    }
    if member.interview == Interview::Failed {
        found.push(finding(
            Warning,
            "zigbee.interview",
            "Zigbee2MQTT cihazı tam tanıyamadı; değerler eksik olabilir. Zigbee2MQTT arayüzünde yeniden tanıtın.",
            "Zigbee2MQTT could not finish the interview of the device; values may be missing. Repeat it in the interface of Zigbee2MQTT.",
        ));
    }
    if !member.supported {
        found.push(finding(
            Info,
            "zigbee.unsupported",
            "Zigbee2MQTT bu cihaz modelini tam desteklemiyor.",
            "Zigbee2MQTT does not fully support this model.",
        ));
    }
    if behind.splits_values {
        found.push(finding(
            Info,
            "zigbee.output",
            "Zigbee2MQTT her değeri ayrı bir konuda yayınlıyor (advanced.output: attribute), bu yüzden değerler okunamıyor. json ya da attribute_and_json seçin.",
            "Zigbee2MQTT writes every value to a topic of its own (advanced.output: attribute), so the values cannot be read. Choose json or attribute_and_json.",
        ));
    }
    found
}

fn alarm_code(property: &str) -> String {
    format!("zigbee.alarm.{property}")
}

/// A sensor that exists to raise an alarm. A motion or an open door is no trouble by itself.
fn alarm(name: &str) -> Option<Text> {
    Some(match name {
        "water_leak" => Text::new("Sensör su algıladı", "The sensor found water"),
        "smoke" => Text::new("Sensör duman algıladı", "The sensor found smoke"),
        "gas" => Text::new("Sensör gaz algıladı", "The sensor found gas"),
        "carbon_monoxide" => Text::new(
            "Sensör karbonmonoksit algıladı",
            "The sensor found carbon monoxide",
        ),
        _ => return None,
    })
}

fn metrics(member: &Member, readings: &Readings) -> Vec<Metric> {
    let shown = member.exposes.iter().filter_map(|e| {
        let Kind::Number { unit } = &e.kind else {
            return None;
        };
        let value = readings.number(&e.property)?;
        let tr = turkish(&e.property).unwrap_or(&e.label);
        Some(metric(&e.property, (tr, &e.label), value, unit))
    });
    let mut shown: Vec<Metric> = shown.take(MAX_METRICS).collect();
    // Belongs to the radio and not to the model, so not every description names it.
    if let Some(quality) = readings.number(LINK_QUALITY)
        && shown.iter().all(|m| m.id != LINK_QUALITY)
    {
        let label = (turkish(LINK_QUALITY).unwrap_or_default(), "Link quality");
        shown.push(metric(LINK_QUALITY, label, quality, "lqi"));
    }
    shown
}

/// The usual names; everything else keeps the word of Zigbee2MQTT.
fn turkish(property: &str) -> Option<&'static str> {
    Some(match property {
        "battery" => "Pil",
        LINK_QUALITY => "Bağlantı kalitesi",
        "voltage" => "Gerilim",
        "current" => "Akım",
        "power" => "Güç",
        "energy" => "Enerji",
        "temperature" => "Sıcaklık",
        "device_temperature" => "Cihaz sıcaklığı",
        "humidity" => "Nem",
        "pressure" => "Basınç",
        "illuminance" => "Aydınlık",
        "brightness" => "Parlaklık",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use otc_core::Contact;
    use serde_json::{Value, json};
    use tokio::time::advance;

    use super::{super::super::hub::Picture, *};

    const LEAK: &str = "0xa4c13800000000b1";
    const SECOND: Duration = Duration::from_secs(1);
    const HOUR: Duration = Duration::from_secs(3600);

    /// An installation whose stored messages arrive now.
    fn stored(version: &str) -> Bridge {
        let sensor = json!({ "type": "binary", "name": "water_leak", "property": "water_leak",
            "access": 1, "value_on": "ON", "value_off": "OFF" });
        let mut bridge = Bridge::default();
        for (topic, content) in [
            ("state", json!({ "state": "online" })),
            ("info", json!({ "version": version, "coordinator": {} })),
            (
                "devices",
                json!([{ "ieee_address": LEAK, "friendly_name": "su",
                    "definition": { "exposes": [sensor] } }]),
            ),
        ] {
            say(&mut bridge, topic, content, true);
        }
        bridge
    }

    fn say(to: &mut impl Picture, topic: &str, content: Value, retained: bool) {
        let text = content.to_string();
        assert!(to.take(topic, text.as_bytes(), Instant::now(), retained));
    }

    fn pulse() -> Value {
        json!({ "process": { "uptime_sec": 5 } })
    }

    fn told(bridge: &Bridge, readings: &Readings, listening: Duration) -> HealthReport {
        let behind = Behind::of(bridge, LEAK, listening);
        judge(&behind, behind.member.as_ref().unwrap(), readings, None)
    }

    fn codes(report: &HealthReport) -> Vec<&str> {
        report.diagnostics.iter().map(|d| &*d.code).collect()
    }

    /// Both came back after the broker did, Zigbee2MQTT a moment before us: nobody saw it
    /// write `online`, and what follows are the values it had stored.
    #[tokio::test(start_paused = true)]
    async fn repeated_values_are_no_news_even_if_its_start_was_missed() {
        let begin = Instant::now();
        let mut bridge = stored("2.14.4");
        let mut readings = Readings::default();
        advance(2 * SECOND).await;
        say(&mut bridge, "health", pulse(), false);
        say(&mut readings, "", json!({ "battery": 80 }), false);
        let report = told(&bridge, &readings, begin.elapsed());
        assert_eq!(report.contact, Contact::Kept);
        assert_eq!(codes(&report), ["zigbee.not_heard"]);
        advance(REPEATING).await;
        say(&mut readings, "", json!({ "battery": 80 }), false);
        let report = told(&bridge, &readings, begin.elapsed());
        assert_eq!(report.contact, Contact::Device);
    }

    /// The broker still holds what the installation wrote before its computer broke down.
    #[tokio::test(start_paused = true)]
    async fn a_dead_installation_makes_no_device_well() {
        let begin = Instant::now();
        let mut bridge = stored("2.14.4");
        let mut readings = Readings::default();
        let morning = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(20);
        let last = json!({ "water_leak": "OFF", "last_seen": morning.to_string() });
        say(&mut readings, "", last, true);
        let points = |bridge: &Bridge, readings: &Readings| {
            let behind = Behind::of(bridge, LEAK, begin.elapsed());
            let points = behind.points(behind.member.as_ref().unwrap(), readings);
            points.map(|all| all[0].value)
        };
        assert_eq!(points(&bridge, &readings), Some(Some(0.0)));
        for time in [SECOND, HOUR] {
            advance(time).await;
            let report = told(&bridge, &readings, begin.elapsed());
            assert_eq!(report.contact, Contact::Kept, "{time:?}");
            assert_eq!(codes(&report), ["zigbee.not_live"]);
            assert_eq!(report.metrics[0].id, "last_heard");
        }
        say(&mut bridge, "health", pulse(), false);
        let report = told(&bridge, &readings, begin.elapsed());
        assert_eq!(report.contact, Contact::Device);
        assert_eq!(points(&bridge, &readings), Some(Some(0.0)));
        // It hangs, and its connection does not break.
        advance(HOUR).await;
        assert_eq!(points(&bridge, &readings), None);
        let report = told(&bridge, &readings, begin.elapsed());
        assert_eq!(codes(&report), ["zigbee.not_live"]);
    }

    /// Before 2.5 it does not report about itself, but its devices show that it runs.
    #[tokio::test(start_paused = true)]
    async fn a_device_that_speaks_shows_that_the_installation_runs() {
        for (version, after_an_hour) in [("1.42.0", Contact::Device), ("2.14.4", Contact::Kept)] {
            let begin = Instant::now();
            let bridge = stored(version);
            let mut readings = Readings::default();
            assert_eq!(
                codes(&told(&bridge, &readings, begin.elapsed())),
                ["zigbee.not_live"]
            );
            advance(2 * REPEATING).await;
            say(&mut readings, "", json!({ "water_leak": "OFF" }), false);
            let report = told(&bridge, &readings, begin.elapsed());
            assert_eq!(report.contact, Contact::Device);
            advance(HOUR).await;
            let report = told(&bridge, &readings, begin.elapsed());
            assert_eq!(report.contact, after_an_hour, "{version}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_time_or_a_counter_proves_silence() {
        let counted = json!({ "process": { "uptime_sec": 5 },
            "devices": { LEAK: { "messages": 3 } } });
        for (pulse, wanted) in [(pulse(), vec![]), (counted, vec!["zigbee.quiet"])] {
            let begin = Instant::now();
            let mut bridge = stored("2.14.4");
            say(&mut bridge, "health", pulse.clone(), false);
            advance(2 * REPEATING).await;
            let mut readings = Readings::default();
            say(&mut readings, "", json!({ "water_leak": "OFF" }), false);
            advance(26 * HOUR).await;
            say(&mut bridge, "health", pulse, false);
            let report = told(&bridge, &readings, begin.elapsed());
            assert_eq!(report.contact, Contact::Kept);
            assert_eq!(codes(&report), wanted);
        }
    }

    /// Without `retain` the broker has nothing for us after a restart, although the water may
    /// still be running.
    #[tokio::test(start_paused = true)]
    async fn a_value_that_did_not_come_is_no_all_clear() {
        let mut bridge = stored("2.14.4");
        say(&mut bridge, "health", pulse(), false);
        let behind = Behind::of(&bridge, LEAK, SECOND);
        let member = behind.member.as_ref().unwrap();
        let told = |readings: &Readings| judge(&behind, member, readings, Some(true));
        let mut readings = Readings::default();
        let report = told(&readings);
        assert_eq!(report.contact, Contact::Device);
        assert_eq!(report.condition, Condition::Reachable);
        assert_eq!(codes(&report), ["zigbee.no_value"]);
        for code in ["zigbee.alarm.water_leak", "zigbee.battery"] {
            assert!(report.leaves_open(code), "{code}");
        }
        // It speaks, but not about the water.
        say(&mut readings, "", json!({ "battery": 80 }), false);
        let report = told(&readings);
        assert!(report.leaves_open("zigbee.alarm.water_leak"));
        assert!(!report.leaves_open("zigbee.battery"));
        say(&mut readings, "", json!({ "water_leak": "OFF" }), false);
        let report = told(&readings);
        assert_eq!((report.condition, report.unjudged), (Condition::Ok, vec![]));
    }

    /// The broker may have missed the water, and so may Zigbee2MQTT before its computer went off.
    #[tokio::test(start_paused = true)]
    async fn a_stored_value_of_unknown_age_ends_no_alarm() {
        let mut bridge = stored("2.14.4");
        say(&mut bridge, "health", pulse(), false);
        let judged = |bridge: &Bridge, readings: &Readings| {
            let behind = Behind::of(bridge, LEAK, HOUR);
            judge(
                &behind,
                behind.member.as_ref().unwrap(),
                readings,
                Some(true),
            )
        };
        let dry = || json!({ "water_leak": "OFF", "battery": 80, "battery_low": false });
        let both = ["zigbee.alarm.water_leak", "zigbee.battery"];

        let mut readings = Readings::default();
        say(&mut readings, "", dry(), true);
        let report = judged(&bridge, &readings);
        assert_eq!(
            (report.contact, report.condition, report.diagnostics.len()),
            (Contact::Device, Condition::Ok, 0)
        );
        assert_eq!(report.unjudged, both);
        // The sensor speaks.
        say(&mut readings, "", dry(), false);
        assert_eq!(judged(&bridge, &readings).unjudged, [""; 0]);

        let mut dated = dry();
        dated["last_seen"] = json!(jiff::Timestamp::now().as_millisecond());
        let mut readings = Readings::default();
        say(&mut readings, "", dated, true);
        assert_eq!(judged(&bridge, &readings).unjudged, [""; 0]);

        say(&mut bridge, "state", json!({ "state": "online" }), false);
        let mut readings = Readings::default();
        advance(SECOND).await;
        say(&mut readings, "", dry(), false);
        assert_eq!(judged(&bridge, &readings).unjudged, both);
        advance(REPEATING).await;
        say(&mut readings, "", dry(), false);
        assert_eq!(judged(&bridge, &readings).unjudged, [""; 0]);

        // Bad news counts, however old it is.
        let mut readings = Readings::default();
        say(
            &mut readings,
            "",
            json!({ "water_leak": "ON", "battery": 5 }),
            true,
        );
        let report = judged(&bridge, &readings);
        assert_eq!(codes(&report), both);
        assert_eq!(report.condition, Condition::Warning);
    }

    #[tokio::test(start_paused = true)]
    async fn an_alarm_counts_in_the_words_it_was_announced_with() {
        let mut bridge = stored("2.14.4");
        say(&mut bridge, "health", pulse(), false);
        for (value, alarm) in [
            (json!("ON"), true),
            (json!(true), true),
            (json!("OFF"), false),
            (json!("on"), false),
            (json!(false), false),
        ] {
            let mut readings = Readings::default();
            say(&mut readings, "", json!({ "water_leak": value }), false);
            let report = told(&bridge, &readings, SECOND);
            assert_eq!(
                codes(&report).contains(&"zigbee.alarm.water_leak"),
                alarm,
                "{value}"
            );
        }
    }

    /// Zigbee2MQTT writes `null` when it does not know the device, such as after an update.
    #[tokio::test(start_paused = true)]
    async fn a_device_without_a_description_ends_no_alarm() {
        let begin = Instant::now();
        let mut bridge = stored("2.14.4");
        say(&mut bridge, "health", pulse(), false);
        advance(2 * REPEATING).await;
        let mut readings = Readings::default();
        say(&mut readings, "", json!({ "water_leak": "ON" }), false);
        let report = told(&bridge, &readings, begin.elapsed());
        assert_eq!(codes(&report), ["zigbee.alarm.water_leak"]);
        let bare = json!([{ "ieee_address": LEAK, "friendly_name": "su", "definition": null }]);
        say(&mut bridge, "devices", bare, false);
        let report = told(&bridge, &readings, begin.elapsed());
        assert_eq!((report.contact, codes(&report)), (Contact::Device, vec![]));
        assert!(report.leaves_open("zigbee.alarm.water_leak"));
    }
}
