//! One session with a file server. [`FtpClient::command`] is the only way onto the wire.

use std::{
    future::ready,
    mem,
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};

use otc_core::{DriverError, DriverResult, Endpoint};
use tokio::{
    io::AsyncWriteExt,
    task::yield_now,
    time::{Instant, sleep, timeout},
};

use super::{
    data::{Bounds, Data, Received},
    listing::{Entry, Listing},
    permit::{Goal, Login, Shield, Stage, check},
    profile::{Brand, Profile},
    reply::Reply,
    settings::{PORT, Settings, account},
    tls::{Tls, Wire, read},
};
use crate::net;

/// Some fifty thousand files, as on a full card of a panel.
const LARGEST_LIST: u64 = 4 << 20;
/// How long a device may take to notice that nobody listens to its transfer any more.
const NOTICE: Duration = Duration::from_secs(10);

/// When a file is given up although something still arrives.
#[derive(Clone, Copy)]
pub(super) struct Patience {
    pub until: Instant,
    /// How long it may come far too slowly.
    pub slow: Duration,
}

pub struct FtpClient {
    /// `None` after a failure: nobody knows what would still arrive on that connection.
    wire: Option<Wire>,
    received: Vec<u8>,
    device: IpAddr,
    own: Ipv4Addr,
    timeout: Duration,
    since: Instant,
    until: Instant,
    /// `None`: only the end of the session counts, and it is a failure.
    patience: Option<Patience>,
    pub settings: Settings,
    tls: Option<Tls>,
    stage: Stage,
    /// The device has turned passive mode down.
    is_active: bool,
    pub greeting: Reply,
}

/// What the device answered instead of a file or a list.
pub type Answer<T> = Result<T, Reply>;

impl FtpClient {
    /// Waits for the greeting and says nothing.
    pub async fn connect(ep: &Endpoint, profiles: &'static [Profile]) -> DriverResult<Self> {
        let settings = Settings::of(ep, profiles)?;
        let stream = net::connect(ep, PORT).await?;
        let IpAddr::V4(own) = stream.local_addr()?.ip() else {
            return Err(DriverError::Unsupported("files over IPv6".into()));
        };
        let mut client = Self {
            received: Vec::new(),
            device: stream.peer_addr()?.ip(),
            own,
            wire: Some(Box::new(stream)),
            timeout: ep.timeout,
            since: Instant::now(),
            until: Instant::now() + settings.profile.longest,
            patience: None,
            tls: settings.tls.clone().map(Tls::new).transpose()?,
            stage: Stage {
                shield: match settings.tls {
                    Some(_) => Shield::Wanted,
                    None => Shield::Settled,
                },
                login: Login::Nobody,
                reads_only: (settings.profile.brand == Brand::Got2000).then_some(false),
                binary: false,
                folder: None,
                own_port: None,
                goal: None,
            },
            settings,
            is_active: false,
            greeting: Reply {
                code: 0,
                text: String::new(),
            },
        };
        client.greeting = client.reply().await?;
        match client.greeting.code {
            220 => Ok(client),
            _ if client.greeting.is_full() => Err(full(&client.greeting)),
            _ => Err(client.greeting.unexpected()),
        }
    }

    /// Up to the point where files can be read. A password is tried once, and never again
    /// after the device has turned it down.
    pub async fn open(ep: &Endpoint, profiles: &'static [Profile]) -> DriverResult<Self> {
        let settings = Settings::of(ep, profiles)?;
        let account = account(ep).filter(|_| !settings.user.is_empty());
        let attempt = account.ok_or(DriverError::Auth)?.attempt().await?;
        let mut client = Self::connect(ep, profiles).await?;
        let entered = match client.protect().await {
            Ok(()) => client.sign_in().await,
            Err(e) => Err(e),
        };
        let prepared = match entered {
            Ok(true) => {
                attempt.accepted().await;
                client.prepare().await
            }
            Ok(false) => Err(attempt.refused().await),
            Err(e) => Err(e),
        };
        match prepared {
            Ok(()) => Ok(client),
            Err(e) => {
                client.leave().await;
                Err(e)
            }
        }
    }

    /// Ends the session and its files earlier than usual.
    pub(super) fn hurry(&mut self, until: Instant, patience: Patience) {
        (self.until, self.patience) = (until, Some(patience));
    }

    pub(super) fn is_open(&self) -> bool {
        self.wire.is_some()
    }

    async fn protect(&mut self) -> DriverResult<()> {
        let Some(tls) = self.tls.take() else {
            return Ok(());
        };
        let reply = self.command("AUTH TLS").await?;
        if reply.code != 234 {
            return Err(DriverError::Precondition(format!(
                "the device refuses encryption ({}), so neither name nor password was sent. If \
                 its manual knows only plain FTP, the option tls can be switched off",
                reply.shown()
            )));
        }
        let wire = self.wire.take().ok_or_else(closed)?;
        self.wire = Some(tls.wrap(wire, self.device, self.timeout).await?);
        self.tls = Some(tls);
        // Not before: the consent of the device alone encrypts nothing.
        self.stage.shield = Shield::Encrypted;
        for line in ["PBSZ 0", "PROT P"] {
            let reply = self.command(line).await?;
            if reply.code != 200 {
                return Err(reply.unexpected());
            }
        }
        Ok(())
    }

    /// `false` when the device turns the account down.
    async fn sign_in(&mut self) -> DriverResult<bool> {
        let line = format!("USER {}", self.settings.user);
        let mut reply = self.command(&line).await?;
        if reply.code == 331 {
            if self.settings.password.is_empty() {
                return Err(DriverError::Auth);
            }
            let line = format!("PASS {}", self.settings.password);
            reply = self.command(&line).await?;
        } else if !reply.is_done() && self.is_readable() {
            return Err(DriverError::Precondition(format!(
                "the device turned the name down before a password was sent ({}). It probably \
                 wants encryption: switch the option tls on",
                reply.shown()
            )));
        }
        match reply.code {
            200..300 => Ok(true),
            332 => Err(DriverError::Unsupported(
                "the file server asks for more than a name and a password".into(),
            )),
            _ if reply.is_full() => Err(full(&reply)),
            _ => Ok(false),
        }
    }

    /// The device can encrypt, but a person switched it off.
    fn is_readable(&self) -> bool {
        self.settings.profile.brand == Brand::Schneider && self.settings.tls.is_none()
    }

    async fn prepare(&mut self) -> DriverResult<()> {
        if self.stage.reads_only.is_some() {
            let reply = self.command("gtrd").await?;
            if reply.code != 200 {
                return Err(DriverError::Precondition(format!(
                    "the panel did not leave its writing mode ({}), so nothing was read",
                    reply.shown()
                )));
            }
        }
        // Without it, files arrive with changed line ends.
        let reply = self.command("TYPE I").await?;
        match reply.is_done() {
            true => Ok(()),
            false => Err(reply.unexpected()),
        }
    }

    /// Sends one line and returns the reply to it. Everything outside the allow-list is
    /// `Blocked` before a byte leaves.
    pub async fn command(&mut self, line: &str) -> DriverResult<Reply> {
        let frame = format!("{line}\r\n").into_bytes();
        check(&frame, &self.stage, &self.settings.places)?;
        if Instant::now() > self.until && line != "QUIT" {
            return Err(DriverError::Io(format!(
                "stopped after {} minutes",
                self.since.elapsed().as_secs().div_ceil(60)
            )));
        }
        self.nothing_waits().await?;
        // The device counts these as an attempt even if its answer gets lost.
        match line.split_once(' ') {
            Some(("USER", _)) => self.stage.login = Login::Named,
            Some(("PASS", _)) => self.stage.login = Login::Asked,
            _ => {}
        }
        let wire = self.wire.as_mut().ok_or_else(closed)?;
        let sent = timeout(self.timeout, async {
            wire.write_all(&frame).await?;
            wire.flush().await
        });
        if let Some(e) = trouble(sent.await) {
            self.wire = None;
            return Err(e);
        }
        let reply = self.reply().await?;
        // A GOT2000 that gives up on a session says goodbye with a code that looks like success.
        if reply.code == 221 && line != "QUIT" {
            self.wire = None;
            return Err(ended(&reply));
        }
        self.note(line, &reply);
        Ok(reply)
    }

    /// Keeps what the device agreed to.
    fn note(&mut self, line: &str, reply: &Reply) {
        let stage = &mut self.stage;
        match line.split_once(' ').unwrap_or((line, "")) {
            _ if !reply.is_done() => {}
            ("PBSZ", _) => stage.shield = Shield::Announced,
            ("PROT", _) => stage.shield = Shield::Settled,
            ("USER" | "PASS", _) => stage.login = Login::Done,
            ("gtrd", _) => stage.reads_only = Some(true),
            ("TYPE", _) => stage.binary = true,
            ("CWD", path) => stage.folder = Some(path.into()),
            _ => {}
        }
    }

    /// The next reply. On any failure the connection is closed.
    async fn reply(&mut self) -> DriverResult<Reply> {
        let reply = self.next_reply().await;
        let reply = match reply {
            Ok(reply) if reply.code == 421 => Err(match reply.is_full() {
                true if self.stage.login < Login::Done => full(&reply),
                _ => ended(&reply),
            }),
            other => other,
        };
        if reply.is_err() {
            self.wire = None;
        }
        reply
    }

    async fn next_reply(&mut self) -> DriverResult<Reply> {
        let wire = self.wire.as_mut().ok_or_else(closed)?;
        let read = async {
            loop {
                if let Some((reply, len)) = Reply::parse(&self.received)? {
                    self.received.drain(..len);
                    return Ok(reply);
                }
                if read(wire, &mut self.received).await? == 0 {
                    return Err(match self.received.is_empty() {
                        true => closed(),
                        false => DriverError::protocol("reply was cut short"),
                    });
                }
            }
        };
        let limit = timeout(self.timeout, read).await;
        limit.unwrap_or(Err(DriverError::Timeout))
    }

    /// A reply that arrives without a question would be taken for the answer to the next one.
    async fn nothing_waits(&mut self) -> DriverResult<()> {
        let wire = self.wire.as_mut().ok_or_else(closed)?;
        // Lets the runtime look at its sockets first.
        yield_now().await;
        let read = tokio::select! {
            biased;
            len = read(wire, &mut self.received) => Some(len),
            () = ready(()) => None,
        };
        let waiting = match read {
            Some(Ok(0)) => Some(closed()),
            Some(Err(e)) => Some(e.into()),
            _ if self.received.is_empty() => None,
            _ => Some(match Reply::parse(&self.received) {
                Ok(Some((reply, _))) if matches!(reply.code, 221 | 421) => ended(&reply),
                _ => DriverError::protocol("the file server spoke without being asked"),
            }),
        };
        match waiting {
            None => Ok(()),
            Some(e) => {
                self.wire = None;
                Err(e)
            }
        }
    }

    /// Goes to a folder of the table.
    pub async fn enter(&mut self, folder: &str) -> DriverResult<Answer<()>> {
        if self.stage.folder.as_deref() == Some(folder) {
            return Ok(Ok(()));
        }
        let reply = self.command(&format!("CWD {folder}")).await?;
        Ok(match reply.is_done() {
            true => Ok(()),
            false => Err(refusal(reply)?),
        })
    }

    /// The folder that was entered.
    pub async fn list(&mut self) -> DriverResult<Answer<Listing>> {
        let listing = match self.whole("LIST", LARGEST_LIST).await? {
            Ok(bytes) => Listing::parse(&bytes),
            Err(reply) => return Ok(Err(reply)),
        };
        if !listing.entries.is_empty() || listing.unread.is_empty() {
            return Ok(Ok(listing));
        }
        // A list in a form of its own; names alone are better than nothing.
        let folder = self.stage.folder.clone().unwrap_or_default();
        Ok(match self.whole("NLST", LARGEST_LIST).await? {
            Ok(bytes) => Ok(Listing::of_names(&bytes, &folder)),
            Err(_) => Ok(listing),
        })
    }

    /// Size of a file from the list or, if that has none, by `SIZE`. `None`: not known.
    pub async fn size_of(&mut self, entry: &Entry) -> DriverResult<Option<u64>> {
        if entry.size.is_some() {
            return Ok(entry.size);
        }
        let reply = self.command(&format!("SIZE {}", entry.name)).await?;
        match reply.code {
            213 => Ok(Some(reply.size()?)),
            _ => Ok(None),
        }
    }

    pub async fn fetch(&mut self, name: &str, most: u64) -> DriverResult<Answer<Vec<u8>>> {
        self.whole(&format!("RETR {name}"), most).await
    }

    /// The same, but a file that is given up is no failure. The session may be over after it:
    /// see [`FtpClient::is_open`].
    pub(super) async fn try_fetch(
        &mut self,
        name: &str,
        most: u64,
    ) -> DriverResult<Answer<Received>> {
        self.transfer(&format!("RETR {name}"), most).await
    }

    /// From now on the files of this restore can be replaced.
    pub(super) fn may_write(&mut self, goal: Goal) {
        self.stage.goal = Some(goal);
    }

    /// Replaces a file of the folder that was entered. A refusal leaves it as it was; after an
    /// error it may hold anything, and the session is over.
    pub(super) async fn store(&mut self, name: &str, bytes: &[u8]) -> DriverResult<Answer<()>> {
        let data = self.data().await?;
        let start = self.command(&format!("STOR {name}")).await?;
        if start.code / 100 != 1 {
            return Ok(Err(refusal(start)?));
        }
        let sending = data.send(self.device, self.tls.as_ref(), bytes, self.timeout);
        let sent = sending.await;
        // The device writes to its memory before it answers. If it broke off, it says why.
        let usual = self.timeout;
        self.timeout = usual * 4;
        let end = self.reply().await;
        self.timeout = usual;
        let failed = match (sent, end) {
            (Ok(()), Ok(end)) if matches!(end.code, 226 | 250) => return Ok(Ok(())),
            (_, Ok(end)) if !end.is_done() => {
                DriverError::Io(format!("the device broke off at {name} ({})", end.shown()))
            }
            (Err(e), _) | (_, Err(e)) => e,
            (_, Ok(end)) => end.unexpected(),
        };
        self.wire = None;
        Err(failed)
    }

    /// Removes a file of the folder that was entered.
    pub(super) async fn remove(&mut self, name: &str) -> DriverResult<Answer<()>> {
        let reply = self.command(&format!("DELE {name}")).await?;
        Ok(match reply.is_done() {
            true => Ok(()),
            false => Err(refusal(reply)?),
        })
    }

    async fn whole(&mut self, line: &str, most: u64) -> DriverResult<Answer<Vec<u8>>> {
        match self.transfer(line, most).await? {
            Ok(Received::Whole(bytes)) => Ok(Ok(bytes)),
            Ok(Received::Slow | Received::Late) => Err(DriverError::Timeout),
            Err(reply) => Ok(Err(reply)),
        }
    }

    async fn transfer(&mut self, line: &str, most: u64) -> DriverResult<Answer<Received>> {
        let data = self.data().await?;
        let start = self.command(line).await?;
        if start.code / 100 != 1 {
            return Ok(Err(refusal(start)?));
        }
        let is_list = !line.starts_with("RETR ");
        let bounds = Bounds {
            most,
            pause: self.timeout,
            until: match self.patience {
                Some(patience) if !is_list => patience.until.min(self.until),
                _ => self.until,
            },
            patience: self.patience.map(|p| p.slow),
        };
        let received = data.receive(self.device, self.tls.as_ref(), bounds);
        let received = match received.await {
            Ok(Received::Whole(bytes)) => bytes,
            Ok(given_up) if is_list || self.patience.is_none() => {
                self.wire = None;
                return Err(match given_up {
                    Received::Slow => DriverError::Io(format!(
                        "the list of {} comes far too slowly",
                        self.stage.folder.as_deref().unwrap_or_default()
                    )),
                    _ => DriverError::Timeout,
                });
            }
            Ok(given_up) => {
                self.settle().await;
                return Ok(Ok(given_up));
            }
            Err(e) => {
                self.wire = None;
                return Err(match (e, &self.stage.folder) {
                    (DriverError::Precondition(_), Some(folder)) if is_list => {
                        DriverError::Precondition(format!(
                            "the list of {folder} is longer than {} MB; there are too many files in it",
                            most >> 20
                        ))
                    }
                    (e, _) => e,
                });
            }
        };
        // Only this second reply says that nothing is missing.
        let end = self.reply().await?;
        match end.code {
            226 | 250 => Ok(Ok(Received::Whole(received))),
            _ => {
                self.wire = None;
                Err(DriverError::Io(format!(
                    "the file server broke the transfer off ({})",
                    end.shown()
                )))
            }
        }
    }

    /// After a transfer was given up. The connection for files is closed, which the device
    /// notices when it sends the next part, and it says so. `ABOR` would be one more command
    /// that every device has to understand. Without that answer the session is over.
    async fn settle(&mut self) {
        let usual = mem::replace(&mut self.timeout, NOTICE);
        let _ = self.reply().await;
        self.timeout = usual;
        if self.is_open() {
            // Two answers in a row would confuse everything that follows.
            sleep(Duration::from_millis(200)).await;
            let _ = self.nothing_waits().await;
        }
    }

    async fn data(&mut self) -> DriverResult<Data> {
        if !self.is_active {
            let reply = self.command("PASV").await?;
            if reply.code == 227 {
                return Data::call(self.device, reply.passive_port()?, self.timeout).await;
            }
            let reply = refusal(reply)?;
            if !self.settings.active {
                return Err(DriverError::Precondition(format!(
                    "the device refuses passive mode ({}); the option active lets it open the \
                     connection for files to this computer",
                    reply.shown()
                )));
            }
            self.is_active = true;
        }
        let (data, own) = Data::expect(self.own).await?;
        self.stage.own_port = Some(own.clone());
        let reply = self.command(&format!("PORT {own}")).await?;
        match reply.is_done() {
            true => Ok(data),
            false => Err(reply.unexpected()),
        }
    }

    /// Gives the connection back. Devices have room for one to six of them.
    pub async fn leave(mut self) {
        if self.wire.is_some() {
            let _ = self.command("QUIT").await;
        }
    }
}

fn trouble(sent: Result<std::io::Result<()>, tokio::time::error::Elapsed>) -> Option<DriverError> {
    match sent {
        Ok(Ok(())) => None,
        Ok(Err(e)) => Some(e.into()),
        Err(_) => Some(DriverError::Timeout),
    }
}

/// A command that the device answered with no. The connection for files is another matter.
fn refusal(reply: Reply) -> DriverResult<Reply> {
    match reply.code {
        425 | 426 => Err(DriverError::Io(format!(
            "no connection for files ({})",
            reply.shown()
        ))),
        400..600 => Ok(reply),
        _ => Err(reply.unexpected()),
    }
}

fn full(reply: &Reply) -> DriverError {
    DriverError::Precondition(format!(
        "all connections of the file server are in use ({}); close other FTP programs",
        reply.shown()
    ))
}

fn ended(reply: &Reply) -> DriverError {
    DriverError::Io(format!("the device ended the session ({})", reply.shown()))
}

fn closed() -> DriverError {
    DriverError::Io("the device closed the connection".into())
}
