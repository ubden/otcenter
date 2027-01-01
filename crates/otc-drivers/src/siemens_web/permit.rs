//! The allow-list, applied to the finished request just before it leaves.
//!
//! Names are compared whole and for every call of a bulk request: `Plc.ReadOperatingMode`
//! only looks, `Plc.RequestChangeOperatingMode` stops the machine. The parameters have to
//! match as well. What the driver has no use for stays blocked, even if it would only read.
//! See section 5 of `docs/protokol/siemens-webapi.md`.

use std::fmt;

use bytes::Bytes;
use otc_core::{DriverError, DriverResult, MaintenancePermit};
use serde::{Serialize, Serializer};
use serde_json::{Value, json};

pub const RPC: &str = "/api/jsonrpc";
/// `GET` hands out the file of a ticket. `POST` is the way into the CPU.
pub const TICKET: &str = "/api/ticket";

/// The hardware identifier of the CPU, on R/H systems one for each of the two.
pub const CPU: u16 = 49;
pub const REDUNDANT: [u16; 2] = [65149, 65349];

pub const MOST_ENTRIES: u64 = 50;
/// The file of a backup is held in memory. A card with more is one with recipes and logs.
pub const LARGEST: u64 = 512 << 20;
const MOST_CALLS: usize = 10;
/// What a CPU up to V3.0 takes.
const MOST_BYTES: usize = 64 * 1024;

/// One method call. The parameters keep their order.
#[derive(Clone)]
pub struct Call {
    pub method: &'static str,
    pub params: Vec<(&'static str, Value)>,
}

/// What the driver may want to put on the wire.
pub struct Request {
    pub verb: &'static str,
    pub path: &'static str,
    pub content: Content,
}

pub enum Content {
    Calls(Vec<Call>),
    Ticket(String),
    /// The file of a backup on its way back, and its ticket.
    File(String, Bytes),
}

/// Lets a restore begin, and exists only where its workflow has given the permit.
#[derive(PartialEq, Eq)]
pub struct Right(());

impl Right {
    pub fn of(_: &MaintenancePermit) -> Self {
        Self(())
    }
}

/// What the driver is doing. Only a backup or a restore may do more than look.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Errand<'t> {
    Watch,
    /// Asks for the ticket of a backup, after the CPU was seen in STOP.
    Backup,
    /// Follows, fetches and closes the ticket that this job got, and no other one.
    Ticket(&'t str),
    /// Asks for the ticket of a restore.
    Restore(&'t Right),
    /// Sends the file of a restore to the ticket that this job got.
    Upload(&'t Right, &'t str),
}

impl Call {
    pub fn plain(method: &'static str) -> Self {
        Self {
            method,
            params: vec![],
        }
    }

    /// For methods that must be told which CPU of an R/H system is meant, and that refuse
    /// the same parameter on any other CPU.
    pub fn sided(method: &'static str, side: Option<u8>) -> Self {
        let params = side.map(|id| ("redundancy_id", json!(id)));
        Self {
            method,
            params: params.into_iter().collect(),
        }
    }

    pub fn with(method: &'static str, params: Vec<(&'static str, Value)>) -> Self {
        Self { method, params }
    }
}

impl Request {
    pub fn calls(calls: Vec<Call>) -> Self {
        Self {
            verb: "POST",
            path: RPC,
            content: Content::Calls(calls),
        }
    }

    pub fn download(ticket: &str) -> Self {
        Self {
            verb: "GET",
            path: TICKET,
            content: Content::Ticket(ticket.into()),
        }
    }

    pub fn upload(ticket: &str, file: Bytes) -> Self {
        Self {
            verb: "POST",
            path: TICKET,
            content: Content::File(ticket.into(), file),
        }
    }
}

/// Leaves out the parameters, which can hold a password.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.verb, self.path)?;
        if let Content::Calls(calls) = &self.content {
            let names: Vec<_> = calls.iter().map(|c| c.method).collect();
            write!(f, " {}", names.join(", "))?;
        }
        Ok(())
    }
}

/// The body of a permitted request, whose calls are numbered from `first` on. There is no
/// other way to get one. It is empty for a download.
pub fn permitted(request: &Request, errand: Errand, first: u32) -> DriverResult<Bytes> {
    let blocked = || DriverError::Blocked(format!("{request:?}"));
    let body = match (request.verb, request.path, &request.content) {
        ("POST", RPC, Content::Calls(calls)) if are_permitted(calls, errand) => {
            body_of(calls, first).ok_or_else(blocked)?
        }
        ("GET", TICKET, Content::Ticket(id)) if errand == Errand::Ticket(id) && is_ticket(id) => {
            vec![]
        }
        ("POST", TICKET, Content::File(id, file)) => {
            let is_own = matches!(errand, Errand::Upload(_, own) if own == id);
            let fits = (1..=LARGEST).contains(&(file.len() as u64));
            return (is_own && is_ticket(id) && fits)
                .then(|| file.clone())
                .ok_or_else(blocked);
        }
        _ => return Err(blocked()),
    };
    match body.len() <= MOST_BYTES {
        true => Ok(body.into()),
        false => Err(blocked()),
    }
}

fn are_permitted(calls: &[Call], errand: Errand) -> bool {
    let most = match errand {
        Errand::Watch => MOST_CALLS,
        Errand::Backup | Errand::Ticket(_) | Errand::Restore(_) => 1,
        Errand::Upload(..) => 0,
    };
    // Several sign-ins in one request would be a way to guess passwords.
    let sign_ins = calls.iter().filter(|c| c.method == "Api.Login").count();
    (1..=most).contains(&calls.len()) && sign_ins <= 1 && calls.iter().all(|c| fits(c, errand))
}

fn fits(call: &Call, errand: Errand) -> bool {
    let params = call.params.as_slice();
    match call.method {
        "Api.Browse"
        | "Api.GetAuthenticationMode"
        | "Api.GetPermissions"
        | "Api.Logout"
        | "Plc.ReadCpuType"
        | "Plc.ReadStationName"
        | "Plc.ReadRuntimeInformation"
        | "Project.ReadInformation"
        | "Project.ReadLanguages"
        | "Redundancy.ReadSystemInformation"
        | "Redundancy.ReadSystemState" => params.is_empty(),
        "Api.Login" => matches!(
            params,
            [("user", Value::String(user)), ("password", Value::String(_))] if !user.is_empty()
        ),
        "Plc.ReadOperatingMode"
        | "Plc.ReadModeSelectorState"
        | "Plc.ReadModuleName"
        | "Plc.ReadLoadMemoryInformation" => match params {
            [] => true,
            [("redundancy_id", id)] => *id == 1 || *id == 2,
            _ => false,
        },
        "Modules.Browse" => match params {
            [] => true,
            [("hwid", id), ("mode", mode)] => {
                id.as_u64().is_some_and(|id| id <= u16::MAX.into()) && mode == "children"
            }
            _ => false,
        },
        "Modules.ReadIdentificationMaintenance" => matches!(
            params,
            [("hwid", id), ("number", number), ("type", kind)]
                if is_cpu(id) && *number == 0 && kind == "actual"
        ),
        "Modules.ReadStatus" => matches!(
            params,
            [("hwid", id), ("language", language)] if is_cpu(id) && is_language(language)
        ),
        "Failsafe.ReadParameters" => matches!(params, [("hwid", id)] if is_cpu(id)),
        "Alarms.Browse" | "DiagnosticBuffer.Browse" => matches!(
            params,
            [("language", language), ("count", count)]
                if is_language(language) && count.as_u64().is_some_and(|n| n <= MOST_ENTRIES)
        ),
        "Plc.CreateBackup" => params.is_empty() && errand == Errand::Backup,
        "Plc.RestoreBackup" => {
            matches!(params, [("password", Value::String(_))])
                && matches!(errand, Errand::Restore(_))
        }
        "Api.BrowseTickets" | "Api.CloseTicket" => match (params, errand) {
            ([("id", Value::String(id))], Errand::Ticket(own)) => id == own,
            _ => false,
        },
        _ => false,
    }
}

/// Goes into an address as it is, like in the examples of the manual and in the clients of
/// the vendor.
pub fn is_ticket(id: &str) -> bool {
    let fits = |b: u8| b.is_ascii_alphanumeric() || b"+/=-_".contains(&b);
    (1..=128).contains(&id.len()) && id.bytes().all(fits)
}

fn is_cpu(id: &Value) -> bool {
    let known = [CPU, REDUNDANT[0], REDUNDANT[1]];
    known.iter().any(|cpu| id.as_u64() == Some((*cpu).into()))
}

/// Such as `de-DE`. The CPU names its languages itself, so this is a stranger's text.
fn is_language(text: &Value) -> bool {
    let is_part =
        |p: &str| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric());
    text.as_str()
        .is_some_and(|t| t.len() <= 35 && t.split('-').all(is_part))
}

#[derive(Serialize)]
struct Envelope<'c> {
    jsonrpc: &'static str,
    method: &'static str,
    #[serde(skip_serializing_if = "<[_]>::is_empty", serialize_with = "as_object")]
    params: &'c [(&'static str, Value)],
    id: u32,
}

fn as_object<S: Serializer>(params: &[(&str, Value)], to: S) -> Result<S::Ok, S::Error> {
    to.collect_map(params.iter().map(|(name, value)| (name, value)))
}

/// Always a list, also for one call: then the answer is a list too.
fn body_of(calls: &[Call], first: u32) -> Option<Vec<u8>> {
    let numbered: Vec<_> = calls
        .iter()
        .zip(first..)
        .map(|(call, id)| Envelope {
            jsonrpc: "2.0",
            method: call.method,
            params: &call.params,
            id,
        })
        .collect();
    serde_json::to_vec(&numbered).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0";

    fn ticket(method: &'static str, id: &str) -> Request {
        Request::calls(vec![Call::with(method, vec![("id", json!(id))])])
    }

    fn goes(request: &Request, errand: Errand) -> bool {
        permitted(request, errand, 1).is_ok()
    }

    #[test]
    fn a_ticket_is_touched_only_by_the_job_that_owns_it() {
        for request in [
            ticket("Api.BrowseTickets", OWN),
            ticket("Api.CloseTicket", OWN),
            Request::download(OWN),
        ] {
            assert!(goes(&request, Errand::Ticket(OWN)));
            for errand in [Errand::Watch, Errand::Backup, Errand::Ticket("another")] {
                assert!(!goes(&request, errand), "{request:?}");
            }
        }
        for bad in ["", "a b", "a&id=b", "a#", "../x", &"a".repeat(129)] {
            let request = Request::download(bad);
            assert!(!goes(&request, Errand::Ticket(bad)), "{bad}");
        }
        let upload = Request {
            verb: "POST",
            ..Request::download(OWN)
        };
        assert!(!goes(&upload, Errand::Ticket(OWN)));
    }

    #[test]
    fn a_restore_needs_its_right_for_every_step() {
        let right = Right(());
        let password = || vec![("password", json!("p"))];
        let ask = |params| Request::calls(vec![Call::with("Plc.RestoreBackup", params)]);
        assert!(goes(&ask(password()), Errand::Restore(&right)));
        for params in [
            vec![],
            vec![("password", json!(1))],
            [password(), password()].concat(),
        ] {
            assert!(!goes(&ask(params), Errand::Restore(&right)));
        }
        let twice = Call::with("Plc.RestoreBackup", password());
        let twice = Request::calls(vec![twice.clone(), twice]);
        assert!(!goes(&twice, Errand::Restore(&right)));

        let file = |id: &str, bytes: &'static [u8]| Request::upload(id, Bytes::from_static(bytes));
        assert!(goes(&file(OWN, b"x"), Errand::Upload(&right, OWN)));
        assert!(!goes(&file(OWN, b""), Errand::Upload(&right, OWN)));
        assert!(!goes(&file(OWN, b"x"), Errand::Upload(&right, "another")));
        assert!(!goes(
            &file("a&id=b", b"x"),
            Errand::Upload(&right, "a&id=b")
        ));
        for errand in [
            Errand::Watch,
            Errand::Backup,
            Errand::Ticket(OWN),
            Errand::Restore(&right),
        ] {
            assert!(!goes(&file(OWN, b"x"), errand));
        }
        for errand in [
            Errand::Watch,
            Errand::Backup,
            Errand::Ticket(OWN),
            Errand::Upload(&right, OWN),
        ] {
            assert!(!goes(&ask(password()), errand));
        }
        // Not even with the right is there a way to start or stop the machine.
        let mode = vec![("mode", json!("run"))];
        let run = Request::calls(vec![Call::with("Plc.RequestChangeOperatingMode", mode)]);
        assert!(!goes(&run, Errand::Restore(&right)));
    }

    #[test]
    fn a_backup_is_asked_for_alone_and_only_by_its_job() {
        let one = || Call::plain("Plc.CreateBackup");
        assert!(goes(&Request::calls(vec![one()]), Errand::Backup));
        assert!(!goes(&Request::calls(vec![one()]), Errand::Watch));
        assert!(!goes(&Request::calls(vec![one()]), Errand::Ticket(OWN)));
        assert!(!goes(&Request::calls(vec![one(), one()]), Errand::Backup));
    }

    #[test]
    fn a_language_cannot_carry_anything_else() {
        for good in ["en-US", "tr", "zh-Hans-CN"] {
            assert!(is_language(&json!(good)), "{good}");
        }
        for bad in [
            json!(""),
            json!("en_US"),
            json!("en-"),
            json!("\"x"),
            json!(7),
        ] {
            assert!(!is_language(&bad), "{bad}");
        }
    }

    #[test]
    fn a_password_does_not_show_up_in_messages() {
        let params = vec![("user", json!("u")), ("password", json!("secret"))];
        let request = Request::calls(vec![Call::with("Api.Login", params)]);
        assert_eq!(format!("{request:?}"), "POST /api/jsonrpc Api.Login");
    }
}
