//! What the methods answer. Parameters are checked as strictly as the manual writes them.

use serde_json::{Map, Value, json};

use super::{Session, State, Ticket, methods::offered};
use crate::http::Seen;

pub type Outcome = Result<Value, i64>;
pub type Params = Map<String, Value>;

const DENIED: i64 = 2;
pub const INVALID_PARAMS: i64 = -32602;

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
        5 => "System is read-only",
        1000 => "Backup creation in progress",
        1001 => "Backup restoration in progress",
        1004 => "PLC not in STOP",
        1005 => "Legitimation failed",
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
    let methods = match state.waits_for_project {
        true => super::restore::OFFERED.to_vec(),
        false => offered(state.family, state.version, state.safety.is_some()),
    };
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
        "Plc.RestoreBackup" => Some("restore_plc"),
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
        "Plc.RestoreBackup" => state.restore_backup(token, user.as_deref(), params),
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
            // The manual does not say that this also closes tickets, so nobody may count on it.
            state.sessions.retain(|s| s.token != *token);
            Ok(json!(true))
        }
        _ => state.look(method, params),
    }
}

/// No other parameters than these.
pub fn only(params: &Params, names: &[&str]) -> Result<(), i64> {
    match params.keys().all(|k| names.contains(&k.as_str())) {
        true => Ok(()),
        false => Err(INVALID_PARAMS),
    }
}

pub fn text<'p>(params: &'p Params, name: &str) -> Result<&'p str, i64> {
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
        if let Some(mode) = self.mode_before_backup.take() {
            self.mode = mode;
        }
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
            is_restore: false,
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
                    "provider": if t.is_restore { "Plc.RestoreBackup" } else { "Plc.CreateBackup" },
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
}
