//! One CPU with its session: what it offers, the sign-in, and always a sign-out.
//!
//! A CPU has room for 30 to 200 sessions and drops one that is silent for 120 seconds.
//! Somebody who forgets to sign out can lock the engineers out.

use std::{
    collections::{BTreeSet, HashMap},
    future::Future,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use otc_core::{Credentials, DriverError, DriverResult, Endpoint, sha256_hex};
use serde_json::json;
use tokio::time::sleep;

use super::{
    answer::{Answers, Expiration, Login, Modes, Named, Pair},
    client::{Client, DENIED},
    permit::{CPU, Call, Errand, REDUNDANT},
    settings::Settings,
};
use crate::boards::sign_in::Account;

const LOGIN: &str = "Api.Login";
const LOGOUT: &str = "Api.Logout";
const MODES: &str = "Api.GetAuthenticationMode";
const PAIR: &str = "Redundancy.ReadSystemInformation";
/// How long a session may rest between two looks. The CPU drops it after 120 seconds.
const REST: Duration = Duration::from_secs(90);

pub struct Cpu {
    pub client: Client,
    ep: Endpoint,
    settings: Settings,
    methods: BTreeSet<String>,
    token: Option<String>,
    /// The session is older than this job, so the CPU may have forgotten it.
    has_rested: bool,
    /// On an R/H system the number of the CPU that was called, 1 or 2.
    pub side: Option<u8>,
    /// Access control is switched off: everybody may do everything.
    pub is_open: bool,
    /// The CPU offers to tell about its access control but did not.
    pub access_unread: bool,
    pub password_expires: bool,
}

/// Runs the job in a task of its own. A caller who goes away must not leave a session or
/// an open ticket behind in the CPU.
pub async fn to_the_end<T: Send + 'static>(
    job: impl Future<Output = DriverResult<T>> + Send + 'static,
) -> DriverResult<T> {
    let done = tokio::spawn(job).await;
    done.unwrap_or_else(|e| Err(DriverError::Io(e.to_string())))
}

impl Cpu {
    /// Asks what the CPU offers, which needs no account.
    pub async fn reach(ep: &Endpoint) -> DriverResult<Self> {
        let settings = Settings::of(ep)?;
        let mut cpu = Self {
            client: Client::new(&settings, ep)?,
            ep: ep.clone(),
            settings,
            methods: ["Api.Browse".to_owned()].into(),
            token: None,
            has_rested: false,
            side: None,
            is_open: false,
            access_unread: false,
            password_expires: false,
        };
        let mut answers = cpu.exchange(vec![Call::plain("Api.Browse")]).await?;
        let offered: Vec<Named> = answers.need("Api.Browse")?;
        cpu.methods = offered.into_iter().map(|m| m.name).collect();
        Ok(cpu)
    }

    pub fn has(&self, method: &str) -> bool {
        self.methods.contains(method)
    }

    pub fn has_account(&self) -> bool {
        self.credentials().is_some()
    }

    pub fn is_signed_in(&self) -> bool {
        self.token.is_some()
    }

    /// The hardware identifier of the CPU that was called.
    pub fn hwid(&self) -> u16 {
        match self.side {
            Some(2) => REDUNDANT[1],
            Some(_) => REDUNDANT[0],
            None => CPU,
        }
    }

    /// Between two attempts. Half a second with the usual time limit.
    pub fn pause(&self) -> Duration {
        self.ep.timeout / 6
    }

    /// A second connection for the time of a download.
    pub fn second_client(&self) -> DriverResult<Client> {
        Client::new(&self.settings, &self.ep)
    }

    pub fn token(&self) -> &str {
        self.token.as_deref().unwrap_or_default()
    }

    pub async fn enter(&mut self) -> DriverResult<()> {
        match self.token {
            Some(_) => Ok(()),
            None => self.sign_in().await,
        }
    }

    /// Calls what the CPU offers of these methods, all in one request.
    pub async fn ask(&mut self, calls: Vec<Call>) -> DriverResult<Answers> {
        let answers = self.exchange(calls.clone()).await?;
        if !(self.has_rested && answers.are_denied()) {
            return Ok(answers);
        }
        // Perhaps the CPU has started again since. In a new session a denial is final. The
        // old one may still be there, and with one more it would be two.
        let _ = self.call(vec![Call::plain(LOGOUT)]).await;
        self.token = None;
        self.sign_in().await?;
        self.exchange(calls).await
    }

    async fn exchange(&mut self, mut calls: Vec<Call>) -> DriverResult<Answers> {
        calls.retain(|call| self.has(call.method));
        let answers = self.call(calls.clone()).await?;
        // An internal error or a busy CPU is worth one more attempt.
        calls.retain(|call| matches!(answers.code(call.method), Some(1 | 3)));
        if calls.is_empty() {
            return Ok(answers);
        }
        sleep(self.pause()).await;
        let mut answers = answers;
        answers.extend(self.call(calls).await?);
        Ok(answers)
    }

    async fn call(&mut self, calls: Vec<Call>) -> DriverResult<Answers> {
        if calls.is_empty() {
            return Ok(Answers::new([]));
        }
        let names: Vec<_> = calls.iter().map(|c| c.method).collect();
        let token = self.token.clone().unwrap_or_default();
        let outcomes = self.client.call(Errand::Watch, calls, &token).await?;
        Ok(Answers::new(names.into_iter().zip(outcomes)))
    }

    fn credentials(&self) -> Option<Credentials> {
        let given = self.ep.credentials.clone();
        given.filter(|c| !c.username.is_empty())
    }

    async fn sign_in(&mut self) -> DriverResult<()> {
        let account = self.credentials().ok_or(DriverError::Auth)?;
        let attempt = remembered(&self.settings, &account).attempt().await;
        let attempt = attempt.map_err(|_| refused())?;
        let mut calls = vec![Call::with(
            LOGIN,
            vec![
                ("user", json!(account.username)),
                ("password", json!(account.password)),
            ],
        )];
        if self.has(MODES) {
            calls.push(Call::plain(MODES));
        }
        // Not repeated, whatever the CPU says.
        let mut answers = self.call(calls).await?;
        // A plain denial is not described for the sign-in, but it can be about nothing else.
        if let Some(code @ (DENIED | 100 | 102)) = answers.code(LOGIN) {
            attempt.refused().await;
            return Err(match code {
                102 => DriverError::Protected(
                    "the password of this account has expired; set a new one on the CPU".into(),
                ),
                _ => refused(),
            });
        }
        let login: Login = answers.need(LOGIN)?;
        let is_token = |b: u8| b.is_ascii_graphic();
        if !(1..=256).contains(&login.token.len()) || !login.token.bytes().all(is_token) {
            return Err(DriverError::protocol("the sign-in gave no usable token"));
        }
        self.token = Some(login.token);
        self.has_rested = false;
        attempt.accepted().await;
        self.password_expires = login
            .password_expiration
            .is_some_and(|Expiration { warning }| warning);
        if login.has_no_permissions {
            return Err(DriverError::Protected(
                "this account has no rights for the web server of the CPU".into(),
            ));
        }
        let modes: DriverResult<Option<Modes>> = answers.take(MODES);
        self.access_unread = modes.is_err();
        let is_off = |m: Modes| m.authentication_modes.iter().any(|m| m == "disabled");
        self.is_open = modes.ok().flatten().is_some_and(is_off);
        if self.has(PAIR) {
            let pair: Pair = self.exchange(vec![Call::plain(PAIR)]).await?.need(PAIR)?;
            self.side = match pair.connected_redundancy_id {
                id @ (1 | 2) => Some(id),
                _ => return Err(DriverError::protocol("unknown number of an R/H CPU")),
            };
        }
        Ok(())
    }

    /// Ends the session. The CPU says yes in any case, and after a failure it drops the
    /// session by itself.
    pub async fn leave(mut self) {
        if self.token.is_some() {
            let _ = self.call(vec![Call::plain(LOGOUT)]).await;
        }
    }

    /// Up to V3.0 a CPU writes every sign-in into its diagnostic buffer. Signing in for each
    /// look would push the real faults out within hours, so there the session waits for the
    /// next look, but not longer than the CPU keeps it.
    pub async fn rest(mut self) {
        if self.token.is_none() || self.has(MODES) {
            return self.leave().await;
        }
        self.has_rested = true;
        let place = place(&self.ep);
        let turn = self.turn();
        let other = resting().insert(place.clone(), self);
        if let Some(other) = other {
            other.leave().await;
        }
        tokio::spawn(async move {
            sleep(REST).await;
            let unused = {
                let mut resting = resting();
                let is_unused = resting.get(&place).is_some_and(|cpu| cpu.turn() == turn);
                match is_unused {
                    true => resting.remove(&place),
                    false => None,
                }
            };
            if let Some(cpu) = unused {
                cpu.leave().await;
            }
        });
    }

    /// Tells this rest from an earlier one of the same session.
    fn turn(&self) -> (String, u32) {
        (self.token().to_owned(), self.client.next_id())
    }
}

/// The CPU with the session that waits for the next look.
pub fn rested(ep: &Endpoint) -> Option<Cpu> {
    resting().remove(&place(ep))
}

static RESTING: LazyLock<Mutex<HashMap<String, Cpu>>> = LazyLock::new(Mutex::default);

fn resting() -> MutexGuard<'static, HashMap<String, Cpu>> {
    RESTING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Everything that makes two connections the same, as a hash because of the password.
fn place(ep: &Endpoint) -> String {
    let account = ep.credentials.as_ref();
    let account = account.map(|c| (&c.username, &c.password));
    let all = format!(
        "{:?}",
        (&ep.host, ep.port, ep.timeout, &ep.options, account)
    );
    sha256_hex(all.as_bytes())
}

fn remembered(settings: &Settings, account: &Credentials) -> Account {
    let place = format!("siemens-web {}", settings.base);
    Account::of(&place, &account.username, &account.password)
}

pub fn forget_refusal(ep: &Endpoint) {
    // Settings that cannot be read were never used to sign in.
    if let (Ok(settings), Some(account)) = (Settings::of(ep), &ep.credentials) {
        remembered(&settings, account).forget();
    }
}

/// The CPU gives one code for all of these.
fn refused() -> DriverError {
    DriverError::Protected(
        "the CPU turned the sign-in down: wrong name or password, an inactive user, or too \
         many attempts. It is not repeated until the account is corrected"
            .into(),
    )
}
