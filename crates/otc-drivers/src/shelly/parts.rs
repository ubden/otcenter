//! Inputs, outputs and measured values in the answers of both API families. The device
//! numbers its parts itself: `switch:0` is its first output, whatever GPIO is behind it.

use otc_core::{Direction, IoPoint, MAX_POINTS};
use serde_json::{Map, Value};

use crate::boards::text::clean;

/// A sensor of the first generation without a value says 999.
const NO_VALUE: f64 = 999.0;

/// `switch:0` with its status.
pub struct Part<'v> {
    pub key: &'v str,
    pub kind: &'v str,
    number: u32,
    pub status: &'v Map<String, Value>,
}

/// The numbered parts of a status, ordered by kind and number.
pub fn parts(status: &Value) -> Vec<Part<'_>> {
    let all = status.as_object().into_iter().flatten();
    let mut parts: Vec<Part> = all
        .filter_map(|(key, value)| {
            let (kind, number) = key.split_once(':')?;
            let fits = key.len() <= 40 && kind.bytes().all(|b| b.is_ascii_alphanumeric());
            Some(Part {
                key,
                kind,
                number: number.parse().ok().filter(|_| fits)?,
                status: value.as_object()?,
            })
        })
        .collect();
    parts.sort_by_key(|p| (p.kind, p.number));
    parts
}

pub fn number(value: Option<&Value>) -> Option<f64> {
    value?.as_f64().filter(|v| v.is_finite())
}

/// Name that somebody gave the part in the settings.
pub fn name_of(config: &Value, key: &str) -> String {
    let name = config.get(key).and_then(|c| c["name"].as_str());
    clean(name.unwrap_or_default(), 60)
}

fn digital(address: String, direction: Direction, on: Option<bool>) -> IoPoint {
    match on {
        Some(on) => IoPoint::digital(address, direction, on),
        None => IoPoint::silent(address, direction, ""),
    }
}

fn analog(address: String, direction: Direction, value: Option<f64>, unit: &str) -> IoPoint {
    let point = match value {
        Some(value) => IoPoint::analog(address, direction, value),
        None => IoPoint {
            analog: true,
            ..IoPoint::silent(address, direction, "")
        },
    };
    IoPoint {
        unit: unit.into(),
        ..point
    }
}

/// Points of the second generation and later.
pub fn points(status: &Value, config: &Value) -> Vec<IoPoint> {
    use Direction::{Input, Output};
    let mut points = Vec::new();
    for part in parts(status) {
        let key = part.key.to_owned();
        let flag = |field: &str| part.status.get(field).and_then(Value::as_bool);
        let value = |field: &str| number(part.status.get(field));
        let first = points.len();
        match part.kind {
            "switch" | "light" | "rgb" | "rgbw" | "cct" | "rgbcct" => {
                points.push(digital(key.clone(), Output, flag("output")));
            }
            "cover" => {
                points.push(analog(key.clone(), Output, value("current_pos"), "%"));
            }
            "input" if part.status.contains_key("percent") => {
                points.push(analog(key, Input, value("percent"), "%"));
            }
            "input" => points.push(digital(key, Input, flag("state"))),
            "temperature" => points.push(analog(key, Input, value("tC"), "°C")),
            "humidity" => points.push(analog(key, Input, value("rh"), "%")),
            "voltmeter" => points.push(analog(key, Input, value("voltage"), "V")),
            "smoke" | "flood" => points.push(digital(key, Input, flag("alarm"))),
            _ => {}
        }
        if let Some(watts) = value("apower") {
            let address = format!("{}.apower", part.key);
            points.push(analog(address, Input, Some(watts), "W"));
        }
        let name = name_of(config, part.key);
        for point in &mut points[first..] {
            point.label = name.clone();
        }
    }
    points.truncate(MAX_POINTS);
    points
}

/// Points of the first generation. Its power values are left out: some models show a
/// number there that somebody typed in, and they do not say so.
pub fn old_points(status: &Value, settings: &Value) -> Vec<IoPoint> {
    use Direction::{Input, Output};
    let list = |name: &str| status[name].as_array().into_iter().flatten().enumerate();
    let mut points = Vec::new();
    for (row, address) in [("relays", "relay"), ("lights", "light")] {
        for (i, one) in list(row) {
            let mut point = digital(format!("{address}:{i}"), Output, one["ison"].as_bool());
            point.label = clean(settings[row][i]["name"].as_str().unwrap_or_default(), 60);
            points.push(point);
        }
    }
    for (i, one) in list("rollers") {
        let knows = one["positioning"].as_bool() == Some(true);
        let position =
            number(one.get("current_pos")).filter(|p| knows && (0.0..=100.0).contains(p));
        points.push(analog(format!("roller:{i}"), Output, position, "%"));
    }
    for (i, one) in list("inputs") {
        let on = one["input"].as_u64().filter(|n| *n <= 1).map(|n| n == 1);
        points.push(digital(format!("input:{i}"), Input, on));
    }
    for (row, field, unit) in [
        ("ext_temperature", "tC", "°C"),
        ("ext_humidity", "hum", "%"),
    ] {
        for (i, one) in status[row].as_object().into_iter().flatten() {
            if i.len() <= 3 && i.bytes().all(|b| b.is_ascii_digit()) {
                let value = number(one.get(field)).filter(|v| *v != NO_VALUE);
                points.push(analog(format!("{row}:{i}"), Input, value, unit));
            }
        }
    }
    points.truncate(MAX_POINTS);
    points
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn short(points: Vec<IoPoint>) -> Vec<(String, Option<f64>, String)> {
        let short = |p: IoPoint| (p.address, p.value, p.unit);
        points.into_iter().map(short).collect()
    }

    #[test]
    fn a_missing_value_is_silent_and_never_zero() {
        let status = json!({
            "input:0": {"id": 0, "state": null},
            "input:1": {"id": 1, "percent": null},
            "input:2": {"id": 2, "state": false},
            "input:10": {"id": 10, "percent": 12.5},
            "temperature:100": {"id": 100, "tC": null},
            "switch:0": {"id": 0, "output": "yes"},
            "cover:0": {"id": 0, "state": "stopped"},
            "sys": {"uptime": 5}, "x:y": {}, "switch:1": 4,
        });
        let points = short(points(&status, &json!({})));
        assert_eq!(
            points,
            [
                ("cover:0".into(), None, "%".into()),
                ("input:0".into(), None, "".into()),
                ("input:1".into(), None, "%".into()),
                ("input:2".into(), Some(0.0), "".into()),
                ("input:10".into(), Some(12.5), "%".into()),
                ("switch:0".into(), None, "".into()),
                ("temperature:100".into(), None, "°C".into()),
            ]
        );
    }

    #[test]
    fn every_kind_of_light_is_an_output() {
        for kind in ["light", "rgb", "rgbw", "cct", "rgbcct"] {
            let status = json!({format!("{kind}:0"): {"id": 0, "output": true}});
            let points = points(&status, &json!({}));
            assert_eq!(points.len(), 1, "{kind}");
            assert_eq!(
                (points[0].direction, points[0].value),
                (Direction::Output, Some(1.0))
            );
        }
    }

    #[test]
    fn the_first_generation_has_its_own_way_to_say_nothing() {
        let status = json!({
            "relays": [{"ison": true}, {}],
            "rollers": [{"positioning": false, "current_pos": 0},
                        {"positioning": true, "current_pos": 101},
                        {"positioning": true, "current_pos": 90}],
            "inputs": [{"input": 1}, {"input": 7}],
            "ext_temperature": {"0": {"tC": 999.0}, "1": {"tC": -4.5}, "x": {"tC": 1}},
            "ext_humidity": {},
        });
        let points = short(old_points(&status, &json!({"relays": [{"name": "Pompa"}]})));
        let values: Vec<_> = points.iter().map(|(a, v, _)| (a.as_str(), *v)).collect();
        assert_eq!(
            values,
            [
                ("relay:0", Some(1.0)),
                ("relay:1", None),
                ("roller:0", None),
                ("roller:1", None),
                ("roller:2", Some(90.0)),
                ("input:0", Some(1.0)),
                ("input:1", None),
                ("ext_temperature:0", None),
                ("ext_temperature:1", Some(-4.5)),
            ]
        );
    }

    #[test]
    fn answers_of_the_wrong_shape_give_no_points() {
        for odd in [
            json!(null),
            json!([1]),
            json!({"relays": 5, "inputs": {"a": 1}}),
        ] {
            assert!(points(&odd, &odd).is_empty());
            assert!(old_points(&odd, &odd).is_empty());
        }
    }
}
