//! The entities of a device and their values. ESPHome does not tell which GPIO is behind
//! an entity, so the address is its own name: `sensor.temperature`.

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use otc_core::{Direction, DriverError, DriverResult, IoPoint, MAX_POINTS};
use tokio::time::{Instant, timeout, timeout_at};

use super::{
    About,
    link::Link,
    permit::{LIST_ENTITIES, SUBSCRIBE_STATES},
    proto::Message,
};
use crate::boards::text::clean;

/// `ListEntitiesDoneResponse`.
const DONE: u16 = 19;
const DIAGNOSTIC: u64 = 2;
const TOTAL_INCREASING: u64 = 2;
/// The whole list may take this many times as long as one answer.
const PATIENCE: u32 = 4;

/// Where a state keeps its value, and what the value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    OnOff,
    Number,
    /// From 0 to 1 in this field; shown in percent.
    Share(u32),
    /// Words or a choice, which are no level.
    Words,
}

/// Numbers of the messages and fields of one kind of entity in `api.proto`; 0 stands for a
/// field it does not have.
#[derive(Debug)]
struct Kind {
    name: &'static str,
    list: u16,
    class: u32,
    unit: u32,
    category: u32,
    device: u32,
    state: u16,
    missing: u32,
    state_device: u32,
    direction: Direction,
    level: Level,
}

#[rustfmt::skip]
const KINDS: [Kind; 11] = {
    use Direction::{Input, Output};
    use Level::*;
    [
        Kind { name: "binary_sensor", list: 12, class: 5, unit: 0, category: 9, device: 10, state: 21, missing: 3, state_device: 4, direction: Input, level: OnOff },
        Kind { name: "cover", list: 13, class: 8, unit: 0, category: 11, device: 13, state: 22, missing: 0, state_device: 6, direction: Output, level: Share(3) },
        Kind { name: "fan", list: 14, class: 0, unit: 0, category: 11, device: 13, state: 23, missing: 0, state_device: 8, direction: Output, level: OnOff },
        Kind { name: "light", list: 15, class: 0, unit: 0, category: 15, device: 16, state: 24, missing: 0, state_device: 14, direction: Output, level: OnOff },
        Kind { name: "sensor", list: 16, class: 9, unit: 6, category: 13, device: 14, state: 25, missing: 3, state_device: 4, direction: Input, level: Number },
        Kind { name: "switch", list: 17, class: 9, unit: 0, category: 8, device: 10, state: 26, missing: 4, state_device: 3, direction: Output, level: OnOff },
        Kind { name: "text_sensor", list: 18, class: 8, unit: 0, category: 7, device: 9, state: 27, missing: 3, state_device: 4, direction: Input, level: Words },
        Kind { name: "number", list: 49, class: 13, unit: 11, category: 10, device: 14, state: 50, missing: 3, state_device: 4, direction: Output, level: Number },
        Kind { name: "select", list: 52, class: 0, unit: 0, category: 8, device: 9, state: 53, missing: 3, state_device: 4, direction: Output, level: Words },
        Kind { name: "lock", list: 58, class: 0, unit: 0, category: 7, device: 12, state: 59, missing: 0, state_device: 3, direction: Output, level: Words },
        Kind { name: "valve", list: 109, class: 8, unit: 0, category: 7, device: 12, state: 110, missing: 0, state_device: 4, direction: Output, level: Share(2) },
    ]
};

#[derive(Debug)]
pub struct Entity {
    kind: &'static Kind,
    key: u32,
    /// Number of the sub-device; 0 is the device itself.
    device: u32,
    pub address: String,
    pub name: String,
    pub class: String,
    pub unit: String,
    pub is_diagnostic: bool,
    /// A counter that only goes up, such as the time since the start.
    pub only_grows: bool,
}

impl Entity {
    pub fn is(&self, kind: &str) -> bool {
        self.kind.name == kind
    }
}

/// What a device said about one entity.
#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    /// Nothing within the time.
    Silent,
    /// The device has no value itself yet.
    Missing,
    Level(f64),
    /// A sensor that could not be read; ESPHome sends it as "not a number". Also a position
    /// that cannot be.
    Failed,
    Words(String),
}

pub async fn list(link: &mut Link, about: &About, wait: Duration) -> DriverResult<Vec<Entity>> {
    link.send(LIST_ENTITIES, &[]).await?;
    let mut found = Vec::new();
    let mut taken = HashSet::new();
    let read = async {
        loop {
            let frame = match link.receive().await {
                Err(DriverError::Protocol(_) | DriverError::Unreachable(_))
                    if found.is_empty() && about.is_too_old() =>
                {
                    return Err(DriverError::Unsupported(
                        "the device ended the connection when asked for its entities; \
                         versions before ESPHome 2025.8 have to be updated for this"
                            .into(),
                    ));
                }
                other => other?,
            };
            if frame.kind == DONE {
                return Ok(());
            }
            let Some(kind) = KINDS.iter().find(|k| k.list == frame.kind) else {
                continue;
            };
            if found.len() == MAX_POINTS {
                return Err(DriverError::protocol("the device names too many entities"));
            }
            found.push(entity(
                kind,
                &Message::parse(&frame.data)?,
                about.shown_name(),
                &mut taken,
            ));
        }
    };
    timeout(wait * PATIENCE, read)
        .await
        .map_err(|_| DriverError::Timeout)??;
    Ok(found)
}

fn entity(kind: &'static Kind, m: &Message, device: &str, taken: &mut HashSet<String>) -> Entity {
    let name = clean(&m.text(3), 120);
    // An entity without a name stands for the device and carries its name.
    let name = if name.is_empty() {
        device.to_owned()
    } else {
        name
    };
    // New versions no longer send the identifier; it follows from the name.
    let id = match m.text(1) {
        id if id.is_empty() => object_id(&name),
        id => object_id(&clean(&id, 120)),
    };
    let first = format!("{}.{id}", kind.name);
    let mut address = first.clone();
    let mut n = 2;
    while !taken.insert(address.clone()) {
        address = format!("{first}_{n}");
        n += 1;
    }
    Entity {
        kind,
        key: m.fixed(2),
        device: m.number(kind.device) as u32,
        address,
        name,
        class: clean(&m.text(kind.class), 40),
        unit: clean(&m.text(kind.unit), 16),
        is_diagnostic: m.number(kind.category) == DIAGNOSTIC,
        only_grows: kind.name == "sensor" && m.number(10) == TOTAL_INCREASING,
    }
}

/// How ESPHome makes an identifier from a name.
fn object_id(name: &str) -> String {
    let letter = |c: char| match c.to_ascii_lowercase() {
        c @ ('a'..='z' | '0'..='9' | '-' | '_') => c,
        _ => '_',
    };
    name.chars().map(letter).collect()
}

/// The first value of every entity, in the same order. There is no sign that all have
/// arrived, so what does not come within `wait` stays silent.
pub async fn read(
    link: &mut Link,
    entities: &[Entity],
    wait: Duration,
) -> DriverResult<Vec<Reading>> {
    let place = |(i, e): (usize, &Entity)| ((e.kind.state, e.key, e.device), i);
    let places: HashMap<_, _> = entities.iter().enumerate().map(place).collect();
    let mut readings = vec![Reading::Silent; entities.len()];
    let mut open = places.len();
    link.send(SUBSCRIBE_STATES, &[]).await?;
    let end = Instant::now() + wait;
    while open > 0 {
        let frame = match timeout_at(end, link.receive()).await {
            Err(_) | Ok(Err(DriverError::Timeout)) => break,
            Ok(frame) => frame?,
        };
        let Some(kind) = KINDS.iter().find(|k| k.state == frame.kind) else {
            continue;
        };
        let m = Message::parse(&frame.data)?;
        let device = m.number(kind.state_device) as u32;
        let Some(i) = places.get(&(kind.state, m.fixed(1), device)) else {
            continue;
        };
        if readings[*i] == Reading::Silent {
            open -= 1;
        }
        readings[*i] = reading(kind, &m);
    }
    Ok(readings)
}

fn reading(kind: &Kind, m: &Message) -> Reading {
    if m.flag(kind.missing) {
        return Reading::Missing;
    }
    let number = match kind.level {
        Level::OnOff => f64::from(m.flag(2)),
        Level::Number => m.float(2),
        Level::Share(field) => match m.float(field) {
            share @ 0.0..=1.0 => (share * 1000.0).round() / 10.0,
            _ => return Reading::Failed,
        },
        Level::Words => return Reading::Words(clean(&m.text(2), 80)),
    };
    match number.is_finite() {
        true => Reading::Level(number),
        false => Reading::Failed,
    }
}

pub fn point(entity: &Entity, reading: &Reading) -> IoPoint {
    let direction = entity.kind.direction;
    let mut point = match (reading, entity.kind.level) {
        (Reading::Level(v), Level::OnOff) => {
            IoPoint::digital(&*entity.address, direction, *v != 0.0)
        }
        (Reading::Level(v), _) => IoPoint::analog(&*entity.address, direction, *v),
        _ => IoPoint::silent(&*entity.address, direction, ""),
    };
    point.analog = matches!(entity.kind.level, Level::Number | Level::Share(_));
    point.unit = match entity.kind.level {
        Level::Share(_) => "%".into(),
        _ => entity.unit.clone(),
    };
    point.label = entity.name.clone();
    point
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_follow_the_rule_of_esphome() {
        assert_eq!(object_id("Kazan Sıcaklığı 2"), "kazan_s_cakl____2");
        assert_eq!(object_id("Wi-Fi_Signal"), "wi-fi_signal");
    }

    #[test]
    fn equal_names_get_different_addresses() {
        let m = Message::parse(&[]).unwrap();
        let mut taken = HashSet::new();
        let addresses: Vec<String> = (0..3)
            .map(|_| entity(&KINDS[0], &m, "Depo", &mut taken).address)
            .collect();
        assert_eq!(
            addresses,
            [
                "binary_sensor.depo",
                "binary_sensor.depo_2",
                "binary_sensor.depo_3"
            ]
        );
    }

    #[test]
    fn a_position_that_cannot_be_is_no_value() {
        let of = |name: &str, position: f32| {
            let kind = KINDS.iter().find(|k| k.name == name).unwrap();
            let Level::Share(field) = kind.level else {
                panic!("{kind:?}");
            };
            let data = [&[(field << 3 | 5) as u8][..], &position.to_le_bytes()].concat();
            reading(kind, &Message::parse(&data).unwrap())
        };
        for name in ["cover", "valve"] {
            assert_eq!(of(name, 0.35), Reading::Level(35.0));
            assert_eq!(of(name, 1.0), Reading::Level(100.0));
            for wrong in [1.5, -0.1, 100.0, f32::NAN, f32::INFINITY] {
                assert_eq!(of(name, wrong), Reading::Failed, "{name} {wrong}");
            }
        }
    }

    #[test]
    fn no_text_of_a_device_is_kept_in_full() {
        let long = |field: u8| [&[field << 3 | 2, 0xa0, 0x1f][..], &[b'x'; 4000]].concat();
        let data = [1, 3, 5].map(long).concat();
        let m = Message::parse(&data).unwrap();
        let e = entity(&KINDS[0], &m, "Depo", &mut HashSet::new());
        for text in [&e.address, &e.name, &e.class] {
            assert!(text.len() <= 140, "{}", text.len());
        }
    }

    #[test]
    fn a_field_a_kind_does_not_have_is_never_read() {
        // Fan: "missing" does not exist, so nothing the device sends can set it.
        let fan = KINDS.iter().find(|k| k.name == "fan").unwrap();
        let on = Message::parse(&[0x10, 1]).unwrap();
        assert_eq!(reading(fan, &on), Reading::Level(1.0));
    }
}
