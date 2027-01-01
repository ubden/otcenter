//! Methods that only tell something about the CPU, its hardware and its program.

use serde_json::{Value, json};

use super::{
    Family, State, checksum,
    rpc::{INVALID_PARAMS, Outcome, Params, only, text},
};

impl State {
    /// Methods that only tell something.
    pub fn look(&mut self, method: &str, params: &Params) -> Outcome {
        match method {
            "Plc.ReadOperatingMode"
            | "Plc.ReadModeSelectorState"
            | "Plc.ReadModuleName"
            | "Plc.ReadLoadMemoryInformation" => self.check_side(params)?,
            "Modules.Browse" => only(params, &["hwid", "mode"])?,
            "Modules.ReadIdentificationMaintenance" => {
                only(params, &["hwid", "number", "type"])?;
                self.check_hwid(params)?;
            }
            "Modules.ReadStatus" => {
                only(params, &["hwid", "language"])?;
                self.check_hwid(params)?;
            }
            "Failsafe.ReadParameters" => {
                only(params, &["hwid"])?;
                self.check_hwid(params)?;
            }
            "Alarms.Browse" | "DiagnosticBuffer.Browse" => {
                only(params, &["language", "count", "filters"])?;
                text(params, "language")?;
            }
            _ => only(params, &[])?,
        }
        let count = params.get("count").and_then(Value::as_u64).unwrap_or(50) as usize;
        let (product_name, order_number) = match self.family {
            Family::G2 => ("CPU 1212C DC/DC/DC", "6ES7 212-1AG50-0XB0"),
            _ => ("CPU 1516-3 PN/DP", "6ES7 516-3AP03-0AB0"),
        };
        Ok(match method {
            "Api.GetAuthenticationMode" => {
                let mode = if self.is_open { "disabled" } else { "local" };
                json!({ "authentication_modes": [mode] })
            }
            "Plc.ReadOperatingMode" => json!(self.mode),
            "Plc.ReadModeSelectorState" => json!({ "mode_selector": self.selector }),
            "Plc.ReadCpuType" => {
                json!({ "product_name": product_name, "order_number": order_number })
            }
            "Plc.ReadStationName" => json!({ "station_name": "S71500/ET200MP station_1" }),
            "Plc.ReadModuleName" => json!({ "module_name": "PLC_1" }),
            "Plc.ReadLoadMemoryInformation" => json!({ "load_memory": {
                "free_bytes": 18_874_368, "total_bytes": 25_165_824,
                "aging": { "service_life_used_percentage": 2, "threshold_configured_percentage": 80 },
            }}),
            "Plc.ReadRuntimeInformation" => json!({ "cycle_time": {
                "actual": { "shortest": "PT0.001S", "current": "PT0.004S", "longest": "PT0.0125S" },
                "configured": { "min": "PT0.001S", "max": "PT0.150S" },
            }}),
            "Project.ReadLanguages" => self.read_languages(),
            "Project.ReadInformation" => self.read_project(),
            "Failsafe.ReadParameters" => self.read_safety(),
            "Modules.Browse" => browse_modules(params)?,
            "Modules.ReadIdentificationMaintenance" => {
                let (major, minor) = (self.version / 10, self.version % 10);
                json!({ "data": {
                    "manufacturer_id": 42, "order_number": format!("{order_number} "),
                    "serial_number": "S C-X4U123456789", "hardware_revision": 3,
                    "software_revision": { "type": "V", "major": major, "minor": minor, "patch": 0 },
                    "revision_counter": 0, "profile_id": 0, "profile_specific_type": 0,
                    "im_version": { "major": 1, "minor": 1 }, "im_supported": 14,
                }})
            }
            "Modules.ReadStatus" => {
                let messages = self.messages.iter().map(|m| json!({ "text": m }));
                json!({
                    "status": { "own": self.hardware.0, "subordinate": self.hardware.1 },
                    "messages": messages.collect::<Value>(),
                    "language": params.get("language"),
                })
            }
            "Alarms.Browse" => self.browse_alarms(count),
            "DiagnosticBuffer.Browse" => self.browse_buffer(count),
            "Redundancy.ReadSystemInformation" => json!({
                "pairing_state": "paired_single", "syncup_lock": false,
                "connected_redundancy_id": self.side, "standalone_operation": false,
                "plcs": {
                    "plc_1": { "redundancy_id": 1, "role": "primary", "hwid": 65149 },
                    "plc_2": { "redundancy_id": 2, "role": "backup", "hwid": 65349 },
                },
            }),
            "Redundancy.ReadSystemState" => json!({ "state": self.system_state }),
            other => {
                self.strange.push(other.into());
                json!(true)
            }
        })
    }

    /// R/H systems want to know which CPU is meant, all others refuse the parameter.
    fn check_side(&self, params: &Params) -> Result<(), i64> {
        only(params, &["redundancy_id"])?;
        let side = params.get("redundancy_id").map(Value::as_u64);
        let is_right = match self.family {
            Family::Redundant => matches!(side, Some(Some(1 | 2))),
            _ => side.is_none(),
        };
        is_right.then_some(()).ok_or(INVALID_PARAMS)
    }

    fn check_hwid(&self, params: &Params) -> Result<(), i64> {
        let hwid = params.get("hwid").ok_or(INVALID_PARAMS)?.as_u64();
        let known: &[u64] = match self.family {
            Family::Redundant => &[65149, 65349],
            _ => &[49, 50],
        };
        let is_known = hwid.is_some_and(|id| known.contains(&id));
        is_known.then_some(()).ok_or(1100)
    }

    fn read_languages(&self) -> Value {
        let languages = self.languages.iter().map(|(name, is_active)| {
            match self.family == Family::S71500 && self.version < 40 {
                true => json!({ "language": name }),
                false => {
                    json!({ "language": name, "active": is_active, "user_interface_languages": [] })
                }
            }
        });
        json!({ "languages": languages.collect::<Value>() })
    }

    fn read_project(&self) -> Value {
        let mut versions = vec![json!({ "source": "tia_portal", "version": "V18 SP1" })];
        if self.safety.is_some() {
            versions.push(json!({ "source": "step_7_safety", "version": "V18" }));
        }
        let mut project = json!({ "project_name": "Project1_V18", "versions": versions });
        if self.version >= 42 {
            let texts = [("texts".to_owned(), self.text_lists.clone())];
            project["checksums"] = json!({
                "plc_program_standard_blocks": checksum(self.blocks.clone(), 16),
                "text_lists": checksum(texts, 16),
            });
        }
        project
    }

    fn read_safety(&self) -> Value {
        if !self.safety_mode {
            return json!({ "type": "f_cpu" });
        }
        let blocks = self.safety.clone().unwrap_or_default();
        json!({ "type": "f_cpu", "safety_mode": "enabled", "parameters": {
            "last_f_program_modification": format!("2026-04-23T18:25:{:02}.510Z", self.safety_changes),
            "collective_signature": checksum(blocks, 8),
            "remaining_time": "PT5D2H33M5.123S",
        }})
    }

    fn browse_alarms(&self, count: usize) -> Value {
        let entries = self.alarms.iter().take(count).map(|a| {
            json!({
                "id": "121651651651", "timestamp": "2026-04-23T18:25:43.511987654Z",
                "status": if a.is_active { "incoming" } else { "outgoing" },
                "alarm_number": a.number, "producer": "program_alarm",
                "alarm_text": a.text, "info_text": "", "text_inconsistent": false,
            })
        });
        listing(entries.collect(), count, self.alarms.len(), 5000)
    }

    fn browse_buffer(&self, count: usize) -> Value {
        let entries = self.buffer.iter().take(count).map(|text| {
            json!({
                "timestamp": "2026-04-23T18:25:43.511854547Z", "status": "incoming",
                "long_text": text, "short_text": text, "help_text": "",
                "event": { "textlist_id": 2, "text_id": 16385 },
            })
        });
        listing(entries.collect(), count, self.buffer.len(), 3200)
    }
}

/// With `count` 0 there is only the state of the list.
fn listing(entries: Value, count: usize, current: usize, max: usize) -> Value {
    let mut list = json!({
        "last_modified": "2026-04-23T18:25:43.514678521Z",
        "count_current": current, "count_max": max,
    });
    if count > 0 {
        list["entries"] = entries;
        list["language"] = json!("en-US");
    }
    list
}

/// The rack, the CPU in it and one more module.
fn browse_modules(params: &Params) -> Outcome {
    let rack = json!({
        "hwid": 32, "name": "S7-1500/ET200MP-station_1", "type": "device",
        "subtype": "central_device", "has_children": true,
    });
    let far = json!({ "hwid": 260, "name": "ET 200SP", "type": "device", "has_children": true });
    let module = |hwid: u32, name: &str, subtype: &str| {
        json!({
            "hwid": hwid, "name": name, "type": "module", "subtype": subtype,
            "attributes": ["firmware_update"], "has_children": false,
        })
    };
    match params.get("hwid").map(Value::as_u64) {
        None => Ok(json!({ "nodes": [far, rack] })),
        Some(Some(32)) => {
            let mut rack = rack;
            rack["children"] = json!([module(50, "DI 32", "none"), module(49, "PLC_1", "cpu")]);
            Ok(json!({ "nodes": [rack] }))
        }
        _ => Err(1100),
    }
}
