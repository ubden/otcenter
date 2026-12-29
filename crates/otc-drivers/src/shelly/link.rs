//! One device. [`Link::exchange`] is the only way onto the wire.

use otc_core::{Credentials, DriverError, DriverResult, Endpoint};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    digest::{self, Challenge},
    permit::{Request, check},
};
use crate::boards::{
    http::{Answer, Http, basic},
    sign_in::Account,
    text::clean,
};

pub const PORT: u16 = 80;
const GREETING: &str = "/shelly";
const RPC: &str = "/rpc";
const REFUSED: u16 = 401;

pub struct Link<'e> {
    http: Http,
    credentials: Option<&'e Credentials>,
}

/// What every device tells without a sign-in.
pub struct About {
    /// 1 for the first generation, which does not say so itself.
    pub generation: u8,
    pub model: String,
    pub application: String,
    pub mac: String,
    pub firmware: String,
    pub name: String,
    pub has_password: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Greeting {
    // First generation.
    r#type: Option<String>,
    fw: Option<String>,
    auth: Option<bool>,
    // Later ones.
    r#gen: Option<u8>,
    model: Option<String>,
    app: Option<String>,
    ver: Option<String>,
    name: Option<String>,
    auth_en: Option<bool>,
    // Both.
    mac: Option<String>,
}

#[derive(Deserialize)]
struct Reply {
    id: Option<u64>,
    result: Option<Value>,
    error: Option<Trouble>,
}

#[derive(Deserialize)]
struct Trouble {
    code: i64,
}

/// Something answers at this address, and it is no Shelly.
pub fn foreign() -> DriverError {
    DriverError::protocol("this is not an answer of a Shelly device; check the address")
}

fn password(credentials: Option<&Credentials>) -> Option<&Credentials> {
    credentials.filter(|c| !c.password.is_empty())
}

/// The first generation lets people choose the name, the later ones do not look at it.
fn user(credentials: &Credentials) -> &str {
    match credentials.username.trim() {
        "" => digest::USER,
        name => name,
    }
}

fn account(http: &Http, c: &Credentials) -> Account {
    Account::of(&format!("shelly {}", http.base), user(c), &c.password)
}

pub fn forget_refusal(ep: &Endpoint) {
    if let (Ok(http), Some(c)) = (Http::new(ep, PORT), password(ep.credentials.as_ref())) {
        account(&http, c).forget();
    }
}

impl<'e> Link<'e> {
    pub fn new(ep: &'e Endpoint) -> DriverResult<Self> {
        Ok(Self {
            http: Http::new(ep, PORT)?,
            credentials: password(ep.credentials.as_ref()),
        })
    }

    /// Everything that is not on the allow-list is `Blocked` before a byte leaves. The
    /// password is only used where the device asks for it, and only once when it is wrong.
    pub async fn exchange(&self, request: &Request<'_>) -> DriverResult<Answer> {
        check(request)?;
        let (path, content) = match request {
            Request::Page(path) => (*path, None),
            Request::Call(method, params) => {
                let mut frame = json!({"id": 1, "method": method});
                if !params.is_null() {
                    frame["params"] = params.clone();
                }
                (RPC, Some(frame.to_string().into_bytes()))
            }
        };
        let answer = self.http.send(path, None, content.clone()).await?;
        if answer.status != REFUSED {
            return usable(request, answer);
        }
        if matches!(request, Request::Page(GREETING)) {
            // A Shelly tells this to everybody. Others do not get to see a password.
            return Err(foreign());
        }
        let c = self.credentials.ok_or(DriverError::Auth)?;
        let proof = match request {
            Request::Page(_) => {
                // The readable password goes only to somebody who asks in just this way.
                let kind = answer.challenge.as_deref().and_then(|c| c.get(..5));
                if !kind.is_some_and(|kind| kind.eq_ignore_ascii_case("basic")) {
                    return Err(foreign());
                }
                basic(user(c), &c.password)
            }
            Request::Call(..) => {
                let challenge = answer.challenge.as_deref().ok_or_else(foreign)?;
                Challenge::parse(challenge)?.answer(&c.password, "POST", RPC)
            }
        };
        let attempt = account(&self.http, c).attempt().await?;
        let answer = self.http.send(path, Some(&proof), content).await?;
        if answer.status == REFUSED {
            // The device has forgotten its own challenge; that says nothing about ours.
            let is_stale = answer.challenge.as_deref().is_some_and(digest::is_stale);
            return Err(match is_stale {
                true => DriverError::Precondition(
                    "the device did not accept its own sign-in question; try again in a moment"
                        .into(),
                ),
                false => attempt.refused().await,
            });
        }
        let answer = usable(request, answer)?;
        attempt.accepted().await;
        Ok(answer)
    }

    pub async fn greet(&self) -> DriverResult<About> {
        let answer = self.exchange(&Request::Page(GREETING)).await?;
        let g: Greeting = answer.json().ok_or_else(foreign)?;
        let text = |t: &Option<String>| t.as_deref().map(|t| clean(t, 80)).unwrap_or_default();
        let is_old = g.r#gen.is_none_or(|g| g < 2);
        let (model, firmware, has_password) = match is_old {
            true => (&g.r#type, &g.fw, g.auth),
            false => (&g.model, &g.ver, g.auth_en),
        };
        let (model, mac) = (text(model), text(&g.mac));
        let Some(has_password) = has_password.filter(|_| !model.is_empty() && !mac.is_empty())
        else {
            return Err(foreign());
        };
        Ok(About {
            generation: g.r#gen.unwrap_or(1),
            model,
            application: text(&g.app),
            mac,
            firmware: text(firmware),
            name: text(&g.name),
            has_password,
        })
    }

    pub async fn page(&self, path: &str) -> DriverResult<Value> {
        let answer = self.exchange(&Request::Page(path)).await?;
        let page: Option<Value> = answer.json();
        page.filter(Value::is_object).ok_or_else(foreign)
    }

    /// Result of a method. `None` when this device does not have it.
    pub async fn call(&self, method: &str, params: Value) -> DriverResult<Option<Value>> {
        let answer = self.exchange(&Request::Call(method, params)).await?;
        let reply: Reply = answer.json().ok_or_else(foreign)?;
        match (reply.id, reply.result, reply.error) {
            (Some(1), Some(result), None) => Ok(Some(result)),
            // No handler. "Unavailable" (-114) is an error: there may be something.
            (_, _, Some(e)) if e.code == 404 => Ok(None),
            (_, _, Some(e)) => Err(DriverError::protocol(format!(
                "{method} failed with code {}",
                e.code
            ))),
            _ => Err(foreign()),
        }
    }
}

fn busy() -> DriverError {
    DriverError::Precondition(
        "the device takes no more sign-ins for now; somebody has tried too often, wait a few \
         minutes"
            .into(),
    )
}

fn usable(request: &Request<'_>, answer: Answer) -> DriverResult<Answer> {
    match answer.status {
        200 => Ok(answer),
        // Later generations also send their reasons with 4xx and 5xx.
        404 | 500 if matches!(request, Request::Call(..)) => Ok(answer),
        404 => Err(foreign()),
        429 => Err(busy()),
        403 => Err(DriverError::Protected(
            "the device refuses this visitor".into(),
        )),
        status => Err(DriverError::protocol(format!("status {status}"))),
    }
}
