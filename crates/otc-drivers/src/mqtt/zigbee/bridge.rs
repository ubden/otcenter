//! What is known about an installation, drawn from its four topics.
//!
//! The broker keeps `online` even when the installation has been gone for years, so a stored
//! message proves nothing about today. Every duration here starts when we first saw
//! something while the installation was speaking, and is measured with our own clock.

use std::{collections::HashMap, time::Duration};

use tokio::time::Instant;

use super::{
    super::hub::{Picture, Sort, Subject},
    member::{Interview, Members},
    wire::{Info, Pulse, reach},
};
use crate::mqtt::permit::BRIDGE_TOPICS;

#[derive(Default)]
pub struct Bridge {
    /// What it last wrote: `online` or `offline`.
    pub online: Option<bool>,
    pub info: Option<Info>,
    pub members: Option<Members>,
    pulse: Option<Report>,
    /// When it wrote `online` while we listened.
    pub woke: Option<Instant>,
    /// First and last message that was not stored, since it is online.
    spoken: Option<(Instant, Instant)>,
    pairing: Option<Instant>,
    interviews: HashMap<String, Instant>,
    /// When the message counter of a device last went up.
    rises: HashMap<String, Instant>,
    /// Since when the counters can be compared.
    counting: Option<Instant>,
    /// Reports in a row in which more messages were waiting than in the one before.
    queue_rises: u32,
}

struct Report {
    pulse: Pulse,
    at: Instant,
}

/// Whether the installation speaks, as far as we heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    Live,
    /// Nothing yet, which can be normal.
    NotYet,
    /// It has been silent for longer than it ever is.
    Overdue(Duration),
}

impl Bridge {
    pub fn subject(base: &str) -> Subject {
        let head = format!("{base}/bridge/");
        Subject {
            filters: BRIDGE_TOPICS.iter().map(|t| format!("{head}{t}")).collect(),
            heads: vec![head],
            sort: Sort::Picture(|| Box::new(Self::default())),
        }
    }

    /// Everything that the broker keeps has arrived.
    pub fn is_complete(&self) -> bool {
        self.online.is_some() && self.info.is_some() && self.members.is_some()
    }

    /// `listening` is for how long we would have heard it.
    pub fn voice(&self, listening: Duration) -> Voice {
        let limit = self.info.as_ref().and_then(Info::longest_silence);
        let quiet = self.spoken.map(|(_, last)| last.elapsed());
        match (quiet, limit) {
            (Some(_), None) => Voice::Live,
            (Some(quiet), Some(limit)) if quiet <= limit => Voice::Live,
            (quiet, Some(limit)) => match quiet.unwrap_or(listening) {
                quiet if quiet > limit => Voice::Overdue(quiet),
                _ => Voice::NotYet,
            },
            (None, None) => Voice::NotYet,
        }
    }

    pub fn pulse(&self) -> Option<&Pulse> {
        self.pulse.as_ref().map(|r| &r.pulse)
    }

    pub fn is_queue_growing(&self) -> bool {
        self.queue_rises >= 3
    }

    /// How long the network has been open for new devices. 1.x may leave it open for ever.
    pub fn pairing_for(&self) -> Option<Duration> {
        self.for_how_long(self.pairing?)
    }

    pub fn interviewed_for(&self, ieee: &str) -> Option<Duration> {
        self.for_how_long(*self.interviews.get(ieee)?)
    }

    /// Counts only while the installation speaks: before, a stored message may be old.
    fn for_how_long(&self, seen: Instant) -> Option<Duration> {
        let (first, _) = self.spoken?;
        Some(seen.max(first).elapsed())
    }

    /// When a device last spoke, as its message counter shows. It may have been earlier by
    /// the time between two reports.
    pub fn counted(&self, ieee: &str) -> Option<Duration> {
        self.rises.get(ieee).map(Instant::elapsed)
    }

    /// For how long the counter of a device has provably stood still.
    pub fn stood_still(&self, ieee: &str) -> Option<Duration> {
        let report = self.pulse.as_ref()?;
        // Without an entry the installation says nothing about this device.
        report.pulse.messages.get(ieee)?;
        let since = self.rises.get(ieee).copied().max(self.counting)?;
        Some(report.at.saturating_duration_since(since))
    }

    fn state(&mut self, online: bool, at: Instant, retained: bool) {
        self.online = Some(online);
        if !online {
            *self = Self {
                online: self.online,
                info: self.info.take(),
                members: self.members.take(),
                ..Self::default()
            };
        } else if !retained {
            self.woke = Some(at);
        }
    }

    fn report(&mut self, pulse: Pulse, at: Instant, retained: bool) {
        let starts_again = self.info.as_ref().is_some_and(Info::resets_counters);
        let before = self.pulse.take();
        let before = before.map(|r| r.pulse).filter(|old| {
            // A restart sets everything back to zero.
            matches!((old.uptime, pulse.uptime), (Some(old), Some(new)) if new >= old)
        });
        if before.is_none() {
            self.counting = Some(at);
        }
        for (ieee, count) in &pulse.messages {
            let old = before.as_ref().map(|b| b.messages.get(ieee).copied());
            let spoke = if starts_again {
                *count > 0
            } else {
                old.is_some_and(|old| *count > old.unwrap_or(0))
            };
            // Nobody knows when a stored report was written.
            if spoke && !retained {
                self.rises.insert(ieee.clone(), at);
            }
        }
        // Somebody who may write to the broker could invent new addresses for ever.
        self.rises
            .retain(|ieee, _| pulse.messages.contains_key(ieee));
        let queued = |p: &Pulse| p.queued.unwrap_or(0);
        self.queue_rises = match before {
            Some(old) if queued(&pulse) > queued(&old) => self.queue_rises + 1,
            _ => 0,
        };
        self.pulse = Some(Report { pulse, at });
    }

    fn list(&mut self, members: Members, at: Instant) {
        let open = |ieee: &String| {
            let member = members.all.get(ieee);
            member.is_some_and(|m| m.interview == Interview::Open)
        };
        self.interviews.retain(|ieee, _| open(ieee));
        for ieee in members.all.keys().filter(|ieee| open(ieee)) {
            self.interviews.entry(ieee.clone()).or_insert(at);
        }
        self.members = Some(members);
    }
}

impl Picture for Bridge {
    fn take(&mut self, tail: &str, payload: &[u8], at: Instant, retained: bool) -> bool {
        // What cannot be read changes nothing: a device may bear the name of such a topic.
        let understood = match tail {
            "state" => reach(payload).map(|online| self.state(online, at, retained)),
            "info" => Info::of(payload).map(|info| {
                self.pairing = info.pairing.then(|| self.pairing.unwrap_or(at));
                self.info = Some(info);
            }),
            "devices" => Members::of(payload).map(|members| self.list(members, at)),
            "health" => Pulse::of(payload).map(|pulse| self.report(pulse, at, retained)),
            _ => None,
        };
        // The broker itself writes `offline` when the connection breaks.
        if understood.is_some() && !retained && self.online != Some(false) {
            let first = self.spoken.map_or(at, |(first, _)| first);
            self.spoken = Some((first, at));
        }
        understood.is_some()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use tokio::time::advance;

    use super::*;

    const DOOR: &str = "0x00158d0001020304";
    const MINUTE: Duration = Duration::from_secs(60);

    fn hear(bridge: &mut Bridge, tail: &str, content: Value, retained: bool) {
        let text = content.to_string();
        assert!(
            bridge.take(tail, text.as_bytes(), Instant::now(), retained),
            "{text}"
        );
    }

    fn info(more: Value) -> Value {
        let mut all = json!({ "version": "2.14.4", "coordinator": {} });
        all.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        all
    }

    fn health(uptime: u64, messages: u64, queued: u64) -> Value {
        json!({ "process": { "uptime_sec": uptime }, "mqtt": { "queued": queued },
            "devices": { DOOR: { "messages": messages } } })
    }

    #[tokio::test(start_paused = true)]
    async fn a_stored_online_does_not_prove_that_it_runs() {
        let mut bridge = Bridge::default();
        hear(&mut bridge, "state", json!({ "state": "online" }), true);
        hear(&mut bridge, "info", info(json!({})), true);
        hear(&mut bridge, "health", health(5, 0, 0), true);
        assert_eq!(bridge.voice(20 * MINUTE), Voice::NotYet);
        assert_eq!(bridge.voice(22 * MINUTE), Voice::Overdue(22 * MINUTE));
        hear(&mut bridge, "health", health(10, 0, 0), false);
        assert_eq!(bridge.voice(22 * MINUTE), Voice::Live);
        advance(21 * MINUTE).await;
        assert_eq!(bridge.voice(50 * MINUTE), Voice::Live);
        advance(2 * MINUTE).await;
        assert_eq!(bridge.voice(50 * MINUTE), Voice::Overdue(23 * MINUTE));
        // The last will comes from the broker.
        hear(&mut bridge, "state", json!({ "state": "offline" }), false);
        assert_eq!((bridge.online, bridge.spoken), (Some(false), None));
    }

    #[tokio::test(start_paused = true)]
    async fn an_old_release_may_be_silent_for_days() {
        let mut bridge = Bridge::default();
        hear(
            &mut bridge,
            "info",
            json!({ "version": "2.4.0", "coordinator": {} }),
            true,
        );
        assert_eq!(bridge.voice(9000 * MINUTE), Voice::NotYet);
        hear(&mut bridge, "devices", json!([]), false);
        advance(9000 * MINUTE).await;
        assert_eq!(bridge.voice(9000 * MINUTE), Voice::Live);
    }

    #[tokio::test(start_paused = true)]
    async fn times_count_from_the_first_live_sight() {
        let half =
            json!([{ "ieee_address": DOOR, "friendly_name": "a", "interview_state": "PENDING" }]);
        let mut bridge = Bridge::default();
        hear(
            &mut bridge,
            "info",
            info(json!({ "permit_join": true })),
            true,
        );
        hear(&mut bridge, "devices", half, true);
        advance(600 * MINUTE).await;
        assert_eq!(
            (bridge.pairing_for(), bridge.interviewed_for(DOOR)),
            (None, None)
        );
        hear(&mut bridge, "health", health(5, 0, 0), false);
        advance(6 * MINUTE).await;
        // The same news again does not start the time again.
        hear(
            &mut bridge,
            "info",
            info(json!({ "permit_join": true })),
            false,
        );
        assert_eq!(bridge.pairing_for(), Some(6 * MINUTE));
        assert_eq!(bridge.interviewed_for(DOOR), Some(6 * MINUTE));
        hear(
            &mut bridge,
            "info",
            info(json!({ "permit_join": false })),
            false,
        );
        hear(&mut bridge, "devices", json!([]), false);
        assert_eq!(
            (bridge.pairing_for(), bridge.interviewed_for(DOOR)),
            (None, None)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_counter_that_rises_shows_a_device_that_speaks() {
        let mut bridge = Bridge::default();
        hear(&mut bridge, "health", health(100, 7, 0), true);
        // An entry alone proves nothing.
        assert_eq!(bridge.counted(DOOR), None);
        advance(10 * MINUTE).await;
        hear(&mut bridge, "health", health(700, 8, 0), false);
        advance(10 * MINUTE).await;
        hear(&mut bridge, "health", health(1300, 8, 0), false);
        assert_eq!(bridge.counted(DOOR), Some(10 * MINUTE));
        assert_eq!(bridge.stood_still(DOOR), Some(10 * MINUTE));
        assert_eq!(bridge.stood_still("0x0"), None);
        // A restart: smaller or larger, the number says nothing about the time between.
        advance(MINUTE).await;
        hear(&mut bridge, "health", health(5, 20, 0), false);
        assert_eq!(bridge.counted(DOOR), Some(11 * MINUTE));
        assert_eq!(bridge.stood_still(DOOR), Some(Duration::ZERO));
    }

    #[tokio::test(start_paused = true)]
    async fn counters_that_start_again_count_from_zero() {
        let mut bridge = Bridge::default();
        let resets = json!({ "config": { "health": { "reset_on_check": true } } });
        hear(&mut bridge, "info", info(resets), true);
        hear(&mut bridge, "health", health(100, 0, 0), false);
        assert_eq!(bridge.counted(DOOR), None);
        hear(&mut bridge, "health", health(700, 2, 0), false);
        assert_eq!(bridge.counted(DOOR), Some(Duration::ZERO));
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_queue_that_keeps_growing_is_told() {
        let mut bridge = Bridge::default();
        for (i, queued) in [0, 1, 2, 3].into_iter().enumerate() {
            assert!(!bridge.is_queue_growing());
            hear(&mut bridge, "health", health(i as u64, 0, queued), false);
        }
        assert!(bridge.is_queue_growing());
        hear(&mut bridge, "health", health(9, 0, 3), false);
        assert!(!bridge.is_queue_growing());
    }

    #[test]
    fn a_device_with_the_name_of_a_topic_changes_nothing() {
        let mut bridge = Bridge::default();
        let now = Instant::now();
        for (tail, text) in [
            ("info", r#"{"temperature":21}"#),
            ("devices", r#"{"contact":true}"#),
            ("state", r#"{"state":"ON"}"#),
            ("health", r#"{"battery":5}"#),
            ("logging", "{}"),
        ] {
            assert!(!bridge.take(tail, text.as_bytes(), now, false));
        }
        assert!(!bridge.is_complete() && bridge.spoken.is_none());
    }
}
