//! One board with its web server. [`Board::ask`] is the only way onto the wire.
//!
//! The password can be read by anybody on the way, so it goes only to a board that asks for
//! it. It travels in the header `Authorization`, which Tasmota takes since version 9.3; the
//! older way, as a part of the address, would also leave it in the logs of a proxy.

use std::collections::BTreeMap;

use otc_core::{Credentials, DriverError, DriverResult, Endpoint};

use super::permit::{Question, check};
use crate::boards::{
    http::{Answer, Failure, Http, basic},
    sign_in::Account,
};

pub const PORT: u16 = 80;
/// Tasmota knows only this name unless somebody changed it when building.
const USER: &str = "admin";
const REFUSED: u16 = 401;

pub struct Board<'e> {
    http: Http,
    credentials: Option<&'e Credentials>,
    /// Whether it has asked for the password.
    is_locked: bool,
}

/// Name and password, or `None` when no password was entered.
fn login(credentials: Option<&Credentials>) -> Option<(&str, &str)> {
    let c = credentials.filter(|c| !c.password.is_empty())?;
    let user = c.username.trim();
    Some((if user.is_empty() { USER } else { user }, &c.password))
}

fn account(http: &Http, (user, password): (&str, &str)) -> Account {
    Account::of(&format!("tasmota {}", http.base), user, password)
}

pub fn forget_refusal(ep: &Endpoint) {
    if let (Ok(http), Some(login)) = (Http::new(ep, PORT), login(ep.credentials.as_ref())) {
        account(&http, login).forget();
    }
}

impl<'e> Board<'e> {
    pub fn new(ep: &'e Endpoint) -> DriverResult<Self> {
        Ok(Self {
            http: Http::new(ep, PORT)?,
            credentials: ep.credentials.as_ref(),
            is_locked: false,
        })
    }

    /// It has answered, and that without a password.
    pub fn is_open(&self) -> bool {
        !self.is_locked
    }

    /// Everything that is not on the allow-list is `Blocked` before a byte leaves.
    pub async fn ask(&mut self, question: Question<'_>) -> DriverResult<Answer> {
        check(question)?;
        // Nothing but letters, digits and spaces is on the list.
        let path = format!("/cm?cmnd={question}").replace(' ', "%20");
        if !self.is_locked {
            let answer = self.fetch(&path, None).await?;
            if answer.status != REFUSED {
                return accepted(answer);
            }
            // Others ask for a password too, and must not get to see this one.
            if !wants_password(&answer) {
                return Err(foreign());
            }
            self.is_locked = true;
        }
        let (user, password) = login(self.credentials).ok_or(DriverError::Auth)?;
        let attempt = account(&self.http, (user, password)).attempt().await?;
        let answer = self.fetch(&path, Some(&basic(user, password))).await?;
        if answer.status == REFUSED {
            return Err(attempt.refused().await);
        }
        attempt.accepted().await;
        accepted(answer)
    }

    async fn fetch(&self, path: &str, authorization: Option<&str>) -> DriverResult<Answer> {
        let answer = self.http.send(path, authorization, None).await;
        answer.map_err(explained)
    }
}

/// `{"WARNING":"Need user=<username>&password=<password>"}`
fn wants_password(answer: &Answer) -> bool {
    let answer: Option<BTreeMap<String, String>> = answer.json();
    answer.is_some_and(|a| a.contains_key("WARNING"))
}

fn accepted(answer: Answer) -> DriverResult<Answer> {
    match answer.status {
        200 => Ok(answer),
        404 => Err(foreign()),
        status => Err(DriverError::protocol(format!("status {status}"))),
    }
}

/// Something answers at this address, and it is no Tasmota.
pub fn foreign() -> DriverError {
    DriverError::protocol(
        "this is not an answer of Tasmota; check the address, and that Webserver is set to 2",
    )
}

/// A board lets a visitor in and says nothing when commands over HTTP are not allowed. That
/// is how new boards start since version 15.5; an update keeps what was set before. We do
/// not pretend to be its own page.
fn explained(failure: Failure) -> DriverError {
    match failure.is_mute {
        true => DriverError::Precondition(
            "the board takes the connection but does not answer; boards set up with Tasmota \
             15.5 or newer answer only after the command SetOption128 1, for which a web \
             password should be set"
                .into(),
        ),
        false => failure.error,
    }
}
