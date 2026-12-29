//! Who we are to the runtime: what strangers may do there, and the sign-in.
//!
//! Node-RED counts sign-ins for ten minutes. New versions allow 50 for each user name,
//! successful ones included; old ones lock the name for everybody after five wrong
//! passwords, the operator too. So the token is kept until it runs out, and a refused
//! password is never sent a second time.

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use otc_core::{Credentials, DriverError, DriverResult, Endpoint, sha256_hex};

use super::{
    answer::{About, Flows, Login, NodeSet, Token},
    client::{Answer, Client},
    permit::{READ_SCOPE, Request, Rights},
    settings::Settings,
};

/// The time over which Node-RED counts, and for which it locks.
const WINDOW: Duration = Duration::from_secs(600);
/// Our own limit within that time. A token that runs out earlier is not worth more.
const MOST_SIGN_INS: usize = 10;
/// The same for sign-ins that got no token. When no answer arrives, the password may have
/// been wrong, and the fifth wrong one locks the name.
const MOST_WITHOUT_TOKEN: usize = 4;
/// Node-RED's own default, used when it does not name a time.
const TOKEN_LIFE: u64 = 7 * 24 * 3600;

/// The runtime as somebody finds it who knows nothing but its address.
pub struct Link {
    pub client: Client,
    pub settings: Settings,
    login: Login,
    /// What it tells about itself without a sign-in.
    about: Option<About>,
}

/// A way in, with the rights that were asked for.
pub struct Access<'l> {
    link: &'l Link,
    token: Option<String>,
    pub about: About,
}

impl Link {
    pub async fn open(ep: &Endpoint) -> DriverResult<Self> {
        let settings = Settings::of(ep)?;
        let client = Client::new(&settings, ep)?;
        let login = client.get("/auth/login", None).await?;
        let login = login.expect("/auth/login")?;
        let about = about(&client, None).await?;
        Ok(Self {
            client,
            settings,
            login,
            about,
        })
    }

    /// No users are known, so everybody may do everything.
    pub fn is_open(&self) -> bool {
        self.login.kind.is_none() && self.about.as_ref().is_some_and(|a| a.user.is_none())
    }

    /// Strangers have more than the right to read.
    pub fn strangers_may_write(&self) -> bool {
        let user = self.about.as_ref().and_then(|a| a.user.as_ref());
        user.is_some_and(|u| u.permissions.allow_changes())
    }

    /// A name and a password will cross the network.
    pub fn wants_password(&self) -> bool {
        self.login.kind.as_deref() == Some("credentials")
    }

    /// Signs in only where it is needed. An open editor never gets to see a password.
    pub async fn enter(&self, ep: &Endpoint, rights: Rights<'_>) -> DriverResult<Access<'_>> {
        let given = ep.credentials.as_ref().filter(|c| !c.username.is_empty());
        if let (Some(account), true) = (given, self.wants_password()) {
            return self.sign_in(account, rights).await;
        }
        if let Some(about) = &self.about {
            return Ok(Access {
                link: self,
                token: None,
                about: about.clone(),
            });
        }
        Err(match self.login.kind.as_deref() {
            Some("credentials") => DriverError::Auth,
            Some(_) => DriverError::Protected(
                "the runtime signs people in over another service, which a program cannot use"
                    .into(),
            ),
            None => DriverError::Protected(
                "the runtime accepts only fixed tokens, which are not supported yet".into(),
            ),
        })
    }

    async fn sign_in(
        &self,
        credentials: &Credentials,
        rights: Rights<'_>,
    ) -> DriverResult<Access<'_>> {
        let account = account(&self.settings.base, credentials);
        // Held until the end, so that two jobs at the same time sign in once.
        let mut account = account.lock().await;
        // A token to write with is never kept.
        let may_keep = matches!(rights, Rights::Read);
        if let Some(token) = account.kept_token().filter(|_| may_keep) {
            if let Some(about) = self.known(&token).await? {
                return Ok(self.access(token, about));
            }
            account.token = None;
        }
        account.may_try(rights.scope())?;
        let request = Request::sign_in(rights, &credentials.username, &credentials.password);
        account.without_token.push(Instant::now());
        let answer = self.client.exchange(rights, request, None).await?;
        let token = account.judge(&answer, rights.scope())?;
        let at = account.without_token.pop();
        account.with_token.extend(at);
        let life = Duration::from_secs(token.expires_in.unwrap_or(TOKEN_LIFE).min(TOKEN_LIFE));
        let token = token.access_token;
        if may_keep {
            account.token = Some((token.clone(), Instant::now() + life.mul_f32(0.9)));
        }
        match self.known(&token).await? {
            Some(about) => Ok(self.access(token, about)),
            None => Err(DriverError::Protected(
                "the account may not read /settings".into(),
            )),
        }
    }

    /// `None` when the runtime does not accept the token.
    async fn known(&self, token: &str) -> DriverResult<Option<About>> {
        let about = about(&self.client, Some(token)).await?;
        Ok(about.filter(|a| !a.is_of_a_stranger()))
    }

    fn access(&self, token: String, about: About) -> Access<'_> {
        Access {
            link: self,
            token: Some(token),
            about,
        }
    }
}

impl Access<'_> {
    pub async fn get(&self, path: &'static str) -> DriverResult<Answer> {
        self.link.client.get(path, self.token.as_deref()).await
    }

    pub async fn send(&self, rights: Rights<'_>, request: Request) -> DriverResult<Answer> {
        let token = self.token.as_deref();
        self.link.client.exchange(rights, request, token).await
    }

    /// `None` when the runtime could not load its program, such as after a failed git
    /// operation. It then answers `null`.
    pub async fn program(&self) -> DriverResult<Option<Flows>> {
        self.get("/flows").await?.expect("/flows")
    }

    pub async fn loaded_program(&self) -> DriverResult<Flows> {
        self.program().await?.ok_or_else(|| {
            DriverError::Precondition(
                "Node-RED could not load its program; the editor shows the reason".into(),
            )
        })
    }

    pub async fn node_sets(&self) -> DriverResult<Vec<NodeSet>> {
        self.get("/nodes").await?.expect("/nodes")
    }

    /// Makes the token useless.
    pub async fn leave(self) -> DriverResult<()> {
        if let Some(token) = &self.token {
            let request = Request::sign_out(token);
            self.send(Rights::Read, request).await?.ends_token()?;
        }
        Ok(())
    }
}

/// `None` when this visitor may not see it.
async fn about(client: &Client, token: Option<&str>) -> DriverResult<Option<About>> {
    let answer = client.get("/settings", token).await?;
    if answer.is_refused() {
        return Ok(None);
    }
    answer.expect("/settings").map(Some)
}

#[derive(Default)]
struct Account {
    token: Option<(String, Instant)>,
    /// Scopes that were refused with exactly these credentials.
    refused: Vec<&'static str>,
    locked_until: Option<Instant>,
    /// Sign-ins of the last ten minutes. One that is under way counts as without.
    with_token: Vec<Instant>,
    without_token: Vec<Instant>,
}

impl Account {
    fn kept_token(&self) -> Option<String> {
        let (token, until) = self.token.as_ref()?;
        (Instant::now() < *until).then(|| token.clone())
    }

    fn may_try(&mut self, scope: &'static str) -> DriverResult<()> {
        // Whoever may not even read will not get more.
        if self.refused.iter().any(|r| [scope, READ_SCOPE].contains(r)) {
            return Err(DriverError::Auth);
        }
        let now = Instant::now();
        for sign_ins in [&mut self.with_token, &mut self.without_token] {
            sign_ins.retain(|at| now.duration_since(*at) < WINDOW);
        }
        if self.locked_until.is_some_and(|until| now < until) {
            return Err(locked());
        }
        let without = self.without_token.len();
        if without >= MOST_WITHOUT_TOKEN || without + self.with_token.len() >= MOST_SIGN_INS {
            return Err(DriverError::Protected(
                "signed in too often within ten minutes; waiting so that the runtime does not \
                 lock the account"
                    .into(),
            ));
        }
        Ok(())
    }

    fn judge(&mut self, answer: &Answer, scope: &'static str) -> DriverResult<Token> {
        // Older versions send the same words with status 500.
        if answer.status == 429 || answer.mentions("Too many login attempts") {
            self.locked_until = Some(Instant::now() + WINDOW);
            return Err(locked());
        }
        if matches!(answer.status, 400 | 401 | 403) {
            self.refused.push(scope);
            return Err(DriverError::Auth);
        }
        let token: Token = answer.expect("/auth/token")?;
        let fits =
            |t: &str| (1..=4096).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_graphic());
        match fits(&token.access_token) {
            true => Ok(token),
            false => Err(DriverError::protocol("the sign-in gave no usable token")),
        }
    }
}

fn locked() -> DriverError {
    DriverError::Protected(
        "too many sign-ins; the runtime has locked this account for ten minutes".into(),
    )
}

type Shared = Arc<tokio::sync::Mutex<Account>>;

/// Lives as long as the program, because a driver is made anew for every call.
static ACCOUNTS: LazyLock<Mutex<HashMap<String, Shared>>> = LazyLock::new(Mutex::default);

/// Other credentials are another account, so a corrected password is tried at once.
fn key(base: &str, credentials: &Credentials) -> String {
    let Credentials { username, password } = credentials;
    sha256_hex(format!("{base}\n{}\n{username}\n{password}", username.len()).as_bytes())
}

fn accounts() -> MutexGuard<'static, HashMap<String, Shared>> {
    ACCOUNTS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn account(base: &str, credentials: &Credentials) -> Shared {
    let key = key(base, credentials);
    accounts().entry(key).or_default().clone()
}

fn key_of(ep: &Endpoint) -> DriverResult<Option<String>> {
    let base = Settings::of(ep)?.base;
    Ok(ep.credentials.as_ref().map(|c| key(&base, c)))
}

/// A refused name or password is not tried again until a person asks for it. A token that
/// still works stays, and so does the count: asking often must not lock the account.
pub async fn forget_refusal(ep: &Endpoint) -> DriverResult<()> {
    let known = key_of(ep)?.and_then(|key| accounts().get(&key).cloned());
    if let Some(account) = known {
        let mut account = account.lock().await;
        account.refused.clear();
        account.locked_until = None;
    }
    Ok(())
}

/// Gives the kept token back. For a device that is removed or gets another account.
pub async fn sign_out(ep: &Endpoint) -> DriverResult<()> {
    let Some(account) = key_of(ep)?.and_then(|key| accounts().remove(&key)) else {
        return Ok(());
    };
    let Some((token, _)) = account.lock().await.token.take() else {
        return Ok(());
    };
    let client = Client::new(&Settings::of(ep)?, ep)?;
    let request = Request::sign_out(&token);
    let answer = client.exchange(Rights::Read, request, Some(&token)).await?;
    answer.ends_token()
}
