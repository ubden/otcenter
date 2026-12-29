//! What the methods answer. Parameters are checked as strictly as the manual writes them.

use serde_json::{Map, Value, json};

use super::{Family, Session, State, Ticket, checksum, methods::offered};
use crate::http::Seen;

type Outcome = Result<Value, i64>;
type Params = Map<String, Value>;

const DENIED: i64 = 2;
const INVALID_PARAMS: i64 = -32602;

/// Work without a session.
const FREE: [&str; 9] = [
    "Api.Browse",
    "Api.GetAuthenticationMode",
    "Api.GetPermissions",
    "Api.Login",
    "Api.Logout",
    "Api.Ping",
    "Plc.ReadCpuType",
    "Plc.ReadModuleName",
    "Plc.ReadStationName",
];

fn message(code: i64) -> &'static str {
    match code {
        1 => "Internal error",
        2 => "Permission denied",
        3 => "System is busy",
        4 => "No resources",
        100 => "Login Failed",
        101 => "Already authenticated",
        102 => "Password expired",
        400 => "Not found",
        1000 => "Backup creation in progress",
        1004 => "PLC not in STOP",
        1006 => "Wrong operating mode",
        1100 => "Invalid hardware identifier",
        -32600 => "Invalid Request",
        -32601 => "Method not found",
        -32602 => "Invalid params",
        -32700 => "Parse error",
        _ => "Error",
    }
}

fn failed(id: &Value, code: i64) -> String {
    let error = json!({ "code": code, "message": message(code) });
    json!({ "jsonrpc": "2.0", "id": id, "error": error }).to_string()
}

/// The body of the response: a list for a list, otherwise one object.
pub fn answer(state: &mut State, request: &Seen) -> String {
    // A sign-in in a bulk request counts for the calls behind it.
    let mut token = request.header("x-auth-token").to_owned();
    match serde_json::from_slice(&request.body) {
        Err(_) => failed(&Value::Null, -32700),
        Ok(Value::Array(calls)) if !calls.is_empty() => {
            let replies = calls.iter().filter_map(|c| reply(state, &mut token, c));
            format!("[{}]", replies.collect::<Vec<_>>().join(","))
        }
        Ok(Value::Object(call)) => {
            reply(state, &mut token, &Value::Object(call)).unwrap_or_default()
        }
        Ok(_) => failed(&Value::Null, -32600),
    }
}

/// `None` for a call without an `id`: nobody wants to know.
fn reply(state: &mut State, token: &mut String, call: &Value) -> Option<String> {
    let id = call.get("id")?;
    let known = ["jsonrpc", "method", "params", "id"];
    let is_plain = |c: &Map<String, Value>| c.keys().all(|k| known.contains(&k.as_str()));
    let is_object = call.get("params").is_none_or(Value::is_object);
    let method = call["method"].as_str().unwrap_or_default();
    if call["jsonrpc"] != "2.0" || !call.as_object().is_some_and(is_plain) || !is_object {
        return Some(failed(id, -32600));
    }
    let none = Params::new();
    let params = call["params"].as_object().unwrap_or(&none);
    if let Some(raw) = state.raw.get(method) {
        return Some(format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{raw}}}"#));
    }
    Some(match run(state, token, method, params) {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string(),
        Err(code) => failed(id, code),
    })
}

fn run(state: &mut State, token: &mut String, method: &str, params: &Params) -> Outcome {
    let methods = offered(state.family, state.version, state.safety.is_some());
    if !methods.contains(&method) {
        return Err(-32601);
    }
    if let Some(codes) = state.failing.get_mut(method).filter(|c| !c.is_empty()) {
        return Err(codes.remove(0));
    }
    let now = state.now();
    state.sessions.retain(|s| now - s.used < super::SILENCE);
    // Any call that carries the token keeps the session alive.
    let session = state.sessions.iter_mut().find(|s| s.token == *token);
    let user = session.map(|s| {
        s.used = now;
        s.user.clone()
    });
    let users = state.users.iter();
    let rights = match &user {
        Some(name) if name == "Anonymous" => vec!["read_diagnostics".into(), "backup_plc".into()],
        Some(name) => users
            .filter(|u| u.name == *name)
            .flat_map(|u| u.rights.clone())
            .collect(),
        None => vec![],
    };
    let needed = match method {
        "Plc.CreateBackup" => Some("backup_plc"),
        // A valid token is enough.
        "Api.BrowseTickets" | "Api.CloseTicket" => None,
        _ => Some("read_diagnostics"),
    };
    let is_allowed = needed.is_none_or(|n| rights.iter().any(|r| r == n));
    if !FREE.contains(&method) && (user.is_none() || !is_allowed) {
        return Err(DENIED);
    }
    match method {
        "Api.Login" => state.login(token, user.is_some(), params),
        "Api.BrowseTickets" => state.browse_tickets(token, params),
        "Api.CloseTicket" => state.close_ticket(token, params),
        "Plc.CreateBackup" => state.create_backup(token, params),
        "Api.Browse" => {
            only(params, &[])?;
            Ok(methods.iter().map(|m| json!({ "name": m })).collect())
        }
        "Api.GetPermissions" => {
            only(params, &[])?;
            Ok(rights.iter().map(|r| json!({ "name": r })).collect())
        }
        "Api.Logout" => {
            only(params, &[])?;
            state.sessions.retain(|s| s.token != *token);
            state.tickets.retain(|t| t.token != *token);
            Ok(json!(true))
        }
        _ => state.look(method, params),
    }
}

/// No other parameters than these.
fn only(params: &Params, names: &[&str]) -> Result<(), i64> {
    match params.keys().all(|k| names.contains(&k.as_str())) {
        true => Ok(()),
        false => Err(INVALID_PARAMS),
    }
}

fn text<'p>(params: &'p Params, name: &str) -> Result<&'p str, i64> {
    params
        .get(name)
        .and_then(Value::as_str)
        .ok_or(INVALID_PARAMS)
}

impl State {
    fn login(&mut self, token: &mut String, is_signed_in: bool, params: &Params) -> Outcome {
        only(params, &["mode", "user", "password"])?;
        let (name, password) = (text(params, "user")?, text(params, "password")?);
        if is_signed_in {
            return Err(101);
        }
        let known = self.users.iter().find(|u| u.name == name);
        let known = known.filter(|u| u.password == password);
        let is_anonymous = self.is_open && name == "Anonymous" && password.is_empty();
        let (has_expired, has_rights) = match known {
            Some(user) => (user.has_expired, !user.rights.is_empty()),
            None if is_anonymous => (false, true),
            None => {
                self.failed_sign_ins += 1;
                self.log("Security event: failed web login");
                return Err(100);
            }
        };
        if has_expired {
            self.failed_sign_ins += 1;
            return Err(102);
        }
        self.sign_ins += 1;
        self.log("Security event: web login");
        *token = self.secret();
        self.sessions.push(Session {
            token: token.clone(),
            user: name.into(),
            used: self.now(),
        });
        let mut result = json!({ "token": token });
        if !has_rights {
            result["has_no_permissions"] = json!(true);
        }
        if self.password_warning {
            let until = "2026-11-05T18:25:43Z";
            result["password_expiration"] = json!({ "timestamp": until, "warning": true });
        }
        Ok(result)
    }

    fn create_backup(&mut self, token: &str, params: &Params) -> Outcome {
        only(params, &[])?;
        if !self.tickets.is_empty() {
            return Err(1000);
        }
        match (self.mode.as_str(), self.version) {
            ("stop", _) | ("run", 42..) => {}
            (_, 42..) => return Err(1006),
            _ => return Err(1004),
        }
        let id = self.secret();
        self.tickets.push(Ticket {
            id: id.clone(),
            token: token.into(),
            state: "created",
            bytes: 0,
            made_in_stop: self.mode == "stop",
        });
        Ok(json!(id))
    }

    fn browse_tickets(&self, token: &str, params: &Params) -> Outcome {
        only(params, &["id"])?;
        let wanted = params.get("id").and_then(Value::as_str);
        let own = self.tickets.iter().filter(|t| t.token == token);
        let tickets: Vec<_> = own
            .filter(|t| wanted.is_none_or(|id| t.id == id))
            .map(|t| {
                json!({
                    "id": t.id,
                    "date_created": "2026-01-15T08:00:00Z",
                    "provider": "Plc.CreateBackup",
                    "state": t.state,
                    "data": { "bytes_processed": t.bytes },
                })
            })
            .collect();
        match wanted.is_some() && tickets.is_empty() {
            true => Err(400),
            false => Ok(json!({ "max_tickets": 4, "tickets": tickets })),
        }
    }

    fn close_ticket(&mut self, token: &str, params: &Params) -> Outcome {
        only(params, &["id"])?;
        let id = text(params, "id")?;
        let before = self.tickets.len();
        self.tickets.retain(|t| t.id != id || t.token != token);
        match self.tickets.len() < before {
            true => Ok(json!(true)),
            false => Err(400),
        }
    }

    /// Methods that only tell something.
    fn look(&mut self, method: &str, params: &Params) -> Outcome {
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
        let order_number = "6ES7 516-3AP03-0AB0";
        Ok(match method {
            "Api.GetAuthenticationMode" => {
                let mode = if self.is_open { "disabled" } else { "local" };
                json!({ "authentication_modes": [mode] })
            }
            "Plc.ReadOperatingMode" => json!(self.mode),
            "Plc.ReadModeSelectorState" => json!({ "mode_selector": self.selector }),
            "Plc.ReadCpuType" => {
                json!({ "product_name": "CPU 1516-3 PN/DP", "order_number": order_number })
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
        let versions = [json!({ "source": "tia_portal", "version": "V18 SP1" })];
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
