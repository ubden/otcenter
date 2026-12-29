//! What the drivers for ESP boards and relays have in common that are asked directly.

pub mod http;
pub mod sign_in;

use otc_core::{Access, Capability, DriverResult, Evidence, Function, IoPoint, IoRange, Text};

pub(crate) use crate::mqtt::text;

pub fn capability(function: Function, tr: &str, en: &str) -> Capability {
    Capability {
        function,
        access: Access::Automatic,
        evidence: Evidence::Simulated,
        requires_stop: Some(false),
        note: Text::new(tr, en),
    }
}

/// The first few names, and how many more there are. Reads the same in every language.
pub fn some_of(names: &[&str]) -> String {
    const SHOWN: usize = 4;
    let mut text = names[..names.len().min(SHOWN)].join(", ");
    if names.len() > SHOWN {
        text += &format!(" (+{})", names.len() - SHOWN);
    }
    text
}

/// The points somebody asked for; all of them without ranges. A range begins at an
/// address and goes on over the numbers at its end: `GPIO4` and 3 points are GPIO4 to
/// GPIO6. An address without a number stands for itself.
pub fn select(mut points: Vec<IoPoint>, ranges: &[IoRange]) -> DriverResult<Vec<IoPoint>> {
    if ranges.is_empty() {
        return Ok(points);
    }
    IoRange::check(ranges)?;
    let mut wanted = Vec::with_capacity(ranges.len());
    for range in ranges {
        let start = range.start.trim();
        let row = numbered(start).map(|(stem, n)| {
            let last = n.saturating_add(u32::from(range.count) - 1);
            (stem, n..=last)
        });
        if start.is_empty() || (row.is_none() && range.count > 1) {
            return Err(range.invalid());
        }
        wanted.push((start, row));
    }
    points.retain(|p| {
        wanted.iter().any(|(start, row)| {
            p.address.eq_ignore_ascii_case(start)
                || row
                    .as_ref()
                    .zip(numbered(&p.address))
                    .is_some_and(|((stem, row), (name, n))| {
                        stem.eq_ignore_ascii_case(name) && row.contains(&n)
                    })
        })
    });
    Ok(points)
}

fn numbered(address: &str) -> Option<(&str, u32)> {
    let stem = address.trim_end_matches(|c: char| c.is_ascii_digit());
    Some((stem, address[stem.len()..].parse().ok()?))
}

#[cfg(test)]
mod tests {
    use otc_core::Direction;

    use super::*;

    #[test]
    fn long_lists_are_cut() {
        assert_eq!(some_of(&["a", "b"]), "a, b");
        assert_eq!(some_of(&["a", "b", "c", "d", "e", "f"]), "a, b, c, d (+2)");
    }

    #[test]
    fn a_range_goes_on_over_the_number_at_the_end() {
        let of = |start: &str, count| {
            let all = ["GPIO4", "GPIO5", "GPIO16", "switch:0", "sensor.temperature"];
            let points = all.map(|a| IoPoint::silent(a, Direction::Other, ""));
            let found = select(points.to_vec(), &[IoRange::new(start, count)]);
            found.map(|p| p.into_iter().map(|p| p.address).collect::<Vec<_>>())
        };
        assert_eq!(of("gpio4", 2).unwrap(), ["GPIO4", "GPIO5"]);
        assert_eq!(of("GPIO4", 13).unwrap(), ["GPIO4", "GPIO5", "GPIO16"]);
        assert_eq!(of("switch:0", 1).unwrap(), ["switch:0"]);
        assert_eq!(of("sensor.temperature", 1).unwrap(), ["sensor.temperature"]);
        assert!(of("GPIO7", 1).unwrap().is_empty());
        for (start, count) in [("", 1), (" ", 1), ("sensor.temperature", 2), ("GPIO4", 0)] {
            assert!(of(start, count).is_err(), "{start} {count}");
        }
    }
}
