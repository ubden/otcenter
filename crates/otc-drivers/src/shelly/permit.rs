//! The allow-list. Shelly devices take orders the same way they answer questions: the
//! first generation switches with a `GET` and a parameter behind the address, the later
//! ones with another method name. So address, method and parameters are checked together.
//!
//! Each entry was read in the vendor's documentation, shelly-api-docs.shelly.cloud, as
//! something that only returns values.

use otc_core::{DriverError, DriverResult};
use serde_json::Value;

/// `/shelly`: gen1/#shelly and gen2/General/Authentication; `/settings` and `/status`:
/// gen1/#settings and gen1/#status. Never with a parameter.
pub const PAGES: [&str; 3] = ["/shelly", "/settings", "/status"];

pub const STATUS: &str = "Shelly.GetStatus";
pub const CONFIG: &str = "Shelly.GetConfig";
pub const SCRIPTS: &str = "Script.List";
pub const CODE: &str = "Script.GetCode";
pub const SCHEDULES: &str = "Schedule.List";

/// Of the pages gen2/ComponentsAndServices/Shelly, /Script and /Schedule.
pub const METHODS: [&str; 5] = [STATUS, CONFIG, SCRIPTS, CODE, SCHEDULES];

/// What the driver may want to ask.
#[derive(Debug, Clone)]
pub enum Request<'r> {
    /// A page of the first generation, and the greeting of all of them.
    Page(&'r str),
    /// A method of the later generations; without parameters `Value::Null`.
    Call(&'r str, Value),
}

pub fn check(request: &Request) -> DriverResult<()> {
    let (allowed, name) = match request {
        Request::Page(path) => (PAGES.contains(path), path),
        Request::Call(method, params) => {
            let fits = match *method {
                CODE => is_piece(params),
                _ => params.is_null(),
            };
            (METHODS.contains(method) && fits, method)
        }
    };
    if allowed {
        return Ok(());
    }
    let shown: String = name.chars().take(60).collect();
    Err(DriverError::Blocked(format!("Shelly {shown:?}")))
}

/// Number of a script, where to begin and how much.
fn is_piece(params: &Value) -> bool {
    params.as_object().is_some_and(|p| {
        p.len() == 3
            && ["id", "offset", "len"]
                .iter()
                .all(|key| p.get(*key).is_some_and(Value::is_u64))
    })
}
