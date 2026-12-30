//! Loads a program into a board: chapter 3 of `docs/protokol/otc-dugumu.md`.
//!
//! The steps follow from each other by their types: [`Loader::offer`] gives a [`Ready`],
//! its [`restart`](Ready::restart) a [`Restarted`], and only [`finish`](Restarted::finish)
//! can say that the load is done. Until the restart nothing changes in the board, and
//! whoever wants to stop simply lets go of what the last step returned.
//!
//! The loader is no [`Driver`](otc_core::Driver): it has its own connection and its own
//! allow-list, and every function that sends asks for the [`MaintenancePermit`].

mod board;
mod job;
mod link;
mod outcome;
mod permit;
#[cfg(test)]
mod tests;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use otc_core::{DriverResult, Endpoint, MaintenancePermit, Progress};
use tokio::time::{Instant, sleep};

use super::{
    super::{
        settings::{Settings, random},
        trouble::{Fault, Trouble, Why},
    },
    device,
    wire::Status,
};
use link::{Link, News};
use permit::{Command, Rights};

pub use board::{Running, can_return, running};
pub use job::{Job, Order, is_mac};
pub use outcome::{Failed, Refusal, Stopped};

/// Longer than any download; an `until` further away changes nothing.
const DAY: u64 = 24 * 3600;
/// Pause before the broker is tried again while a restarted board may be waiting.
const PAUSE: Duration = Duration::from_secs(1);

/// How long the loader waits. The defaults are those of the contract.
#[derive(Debug, Clone, Copy)]
pub struct Patience {
    /// For the broker and for the answer to a command.
    pub answer: Duration,
    /// For the download to go on.
    pub progress: Duration,
    /// From the restart to the end. Longer than the three minutes after which a board gives
    /// up a new program, so that its return is seen.
    pub restart: Duration,
    /// Before a confirmation that shows no effect is sent again.
    pub repeat: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            answer: Duration::from_secs(15),
            progress: Duration::from_secs(60),
            restart: Duration::from_secs(360),
            repeat: Duration::from_secs(10),
        }
    }
}

/// What is to be loaded, and on which conditions.
pub struct Offer<'a> {
    pub order: &'a Order,
    /// The board as the gates of the permit saw it.
    pub board: &'a Running,
    /// The person has agreed that this board cannot return to its old program. Only asked
    /// when [`can_return`] says so.
    pub no_return_accepted: bool,
    /// Whether the server has handed out the whole file.
    pub fetched: &'a (dyn Fn() -> bool + Send + Sync),
}

/// Loads into one board with one permit.
#[derive(Clone)]
pub struct Loader {
    settings: Settings,
    rights: Rights,
    patience: Patience,
}

/// The board holds the new program and still runs the old one.
#[must_use = "the board goes on with its old program until the restart"]
pub struct Ready {
    loader: Loader,
    /// Id of the load, for the restart.
    load: String,
    old: Running,
    order: Order,
}

/// The board was told to restart.
#[must_use = "a new program that nobody confirms is given up by the board"]
pub struct Restarted {
    loader: Loader,
    old: Running,
    order: Order,
    since: Instant,
    link: Option<Link>,
    /// The last status since the restart was ordered.
    last: Option<Status>,
    /// The board has said goodbye since then.
    gone: bool,
    /// Id of the order, for its answer.
    id: String,
    /// The board has accepted the order, so nobody can use it a second time.
    accepted: bool,
    /// The board had no time for the order until the end of our patience.
    ignored: bool,
    trouble: Option<Trouble>,
}

fn now() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(u64::MAX, |d| d.as_secs())
}

fn new_id() -> String {
    format!("{:016x}", random())
}

impl Loader {
    /// `ep` is that of the monitoring driver, with the account that may write commands.
    pub fn new(ep: &Endpoint, permit: &MaintenancePermit) -> DriverResult<Self> {
        Ok(Self {
            settings: Settings::of(ep)?,
            rights: Rights::new(device(ep)?, permit),
            patience: Patience::default(),
        })
    }

    pub fn with_patience(self, patience: Patience) -> Self {
        Self { patience, ..self }
    }

    /// Name of the board, for the job.
    pub fn board(&self) -> &str {
        &self.rights.board
    }

    async fn connect(&self) -> Result<Link, Fault> {
        Link::open(&self.settings, &self.rights.board, self.patience.answer).await
    }

    /// The present state of the board, as the broker has stored it.
    async fn look(&self, link: &mut Link) -> Result<Running, Stopped> {
        let until = Instant::now() + self.patience.answer;
        loop {
            return match link.next(until).await? {
                None => Err(Stopped::Offline),
                Some(News::Reply(_)) => continue,
                Some(News::Status(Some(s))) if !s.online => Err(Stopped::Offline),
                Some(News::Status(s)) => s.and_then(Running::of).ok_or(Stopped::Unreadable),
            };
        }
    }

    /// Hands the job to the board and waits until it has fetched and checked the file.
    /// Progress is in bytes. Dropping the future stops the load.
    pub async fn offer(
        &self,
        permit: &MaintenancePermit,
        offer: Offer<'_>,
        progress: &Progress,
    ) -> Result<Ready, Stopped> {
        let job = offer.order.job();
        let load = new_id();
        let command = Command::Load(offer.order).packet(&self.rights.board, &load);
        let command = self.rights.allow(permit, command)?;
        if job.mac != offer.board.mac {
            return Err(Stopped::OtherBoard);
        }
        if job.chip != offer.board.chip {
            return Err(Stopped::OtherChip);
        }
        if job.elf == offer.board.elf {
            return Err(Stopped::SameProgram);
        }
        if !can_return(&job.chip) && !offer.no_return_accepted {
            return Err(Stopped::NoReturn);
        }
        let left = job.until.checked_sub(now()).filter(|s| *s > 0);
        let left = left.ok_or(Stopped::TooLate)?.min(DAY);
        let end = Instant::now() + Duration::from_secs(left);

        let mut link = self.connect().await?;
        self.look(&mut link).await?.check(offer.board)?;
        link.send(command).await?;
        self.follow(&mut link, &load, job.size, end, progress)
            .await?;
        if !(offer.fetched)() {
            return Err(Stopped::NotFetched);
        }
        Ok(Ready {
            loader: self.clone(),
            load,
            old: offer.board.clone(),
            order: offer.order.clone(),
        })
    }

    /// Follows the replies until the board says `ready`.
    async fn follow(
        &self,
        link: &mut Link,
        load: &str,
        size: u64,
        end: Instant,
        progress: &Progress,
    ) -> Result<(), Stopped> {
        let show = |done: u64| {
            let bytes = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
            progress.step(bytes(done), bytes(size), "fetching");
        };
        let mut due = Instant::now() + self.patience.answer;
        let mut answered = false;
        let mut got = 0;
        loop {
            let reply = match link.next(due.min(end)).await? {
                Some(News::Reply(r)) if r.id == load => r,
                Some(_) => continue,
                None if due > end => return Err(Stopped::TooLate),
                None if answered => return Err(Stopped::Stalled),
                None => return Err(Stopped::NoAnswer),
            };
            if let Some(why) = Refusal::in_reply(&reply) {
                return Err(Stopped::Refused(why));
            }
            let done = reply.done.unwrap_or(0).min(size);
            match reply.state.as_str() {
                "ready" => {
                    show(size);
                    return Ok(());
                }
                // A board that repeats itself does not get more time.
                "accepted" | "fetching" if !answered || done > got => {
                    (answered, got) = (true, done);
                    due = Instant::now() + self.patience.progress;
                    show(done);
                }
                _ => {}
            }
        }
    }
}

impl Ready {
    /// Orders the restart into the new program. After an error nothing has changed; in every
    /// doubtful case the board counts as restarted, and [`Restarted::finish`] finds out.
    ///
    /// Once the order is on its way, others in the network may know it as well. A board that is
    /// busy could still follow it later, so it is asked again. And a refusal is only believed
    /// when the board does not leave after it: anybody may have written it.
    pub async fn restart(self, permit: &MaintenancePermit) -> Result<Restarted, Stopped> {
        let Loader {
            rights, patience, ..
        } = &self.loader;
        let id = new_id();
        let order = || {
            let command = Command::Restart(&self.order, &self.load).packet(&rights.board, &id);
            rights.allow(permit, command)
        };
        let command = order()?;
        let mut link = self.loader.connect().await?;
        self.loader.look(&mut link).await?.check(&self.old)?;
        if now() >= self.order.job().until {
            return Err(Stopped::TooLate);
        }
        link.send(command).await?;
        let since = Instant::now();
        let mut restarted = Restarted {
            old: self.old.clone(),
            order: self.order.clone(),
            since,
            link: Some(link),
            last: None,
            gone: false,
            id: id.clone(),
            accepted: false,
            ignored: false,
            trouble: None,
            loader: self.loader.clone(),
        };
        let end = since + patience.answer;
        let mut due = end;
        let mut refused: Option<Refusal> = None;
        while !restarted.gone && !restarted.accepted {
            match restarted.next(due).await {
                Some(News::Reply(r)) if r.id == id => {
                    let Some(why) = Refusal::in_reply(&r) else {
                        continue;
                    };
                    if refused.is_none() {
                        due = end.min(Instant::now() + patience.answer / 5);
                    }
                    // Whatever else is said: a busy board still has the program.
                    refused = refused.filter(|r| !r.is_final()).or(Some(why));
                }
                Some(_) => {}
                None if restarted.link.is_none() => break,
                None => match refused {
                    Some(why) if why.is_final() => return Err(Stopped::Refused(why)),
                    Some(_) if Instant::now() < end && now() < self.order.job().until => {
                        (refused, due) = (None, end);
                        restarted.send(order()?).await;
                    }
                    _ => {
                        restarted.ignored = refused.is_some();
                        break;
                    }
                },
            }
        }
        Ok(restarted)
    }
}

impl Restarted {
    /// The next message; `None` when time is over or the connection is lost.
    async fn next(&mut self, until: Instant) -> Option<News> {
        match self.link.as_mut()?.next(until).await {
            Ok(news) => {
                match &news {
                    Some(News::Status(Some(s))) => {
                        self.gone |= !s.online;
                        self.last = Some(s.clone());
                    }
                    Some(News::Reply(r)) if r.id == self.id => {
                        self.accepted |= r.state == "accepted";
                    }
                    _ => {}
                }
                news
            }
            Err(trouble) => {
                (self.link, self.trouble) = (None, Some(trouble));
                None
            }
        }
    }

    /// Waits for the new program and confirms it. Only `Ok` means that the board runs it and
    /// has confirmed it. Should run to its end: without a confirmation the board returns to
    /// its old program.
    pub async fn finish(
        mut self,
        permit: &MaintenancePermit,
        progress: &Progress,
    ) -> Result<(), Failed> {
        let Loader {
            rights, patience, ..
        } = self.loader.clone();
        let end = self.since + patience.restart;
        let id = new_id();
        let mut sent: Option<Instant> = None;
        progress.step(0, 2, "restarting");
        loop {
            if let Some(verdict) = self.verdict() {
                return verdict;
            }
            if Instant::now() >= end || self.ignored {
                return Err(self.last_word());
            }
            if self.link.is_none() {
                self.reconnect(end).await?;
                continue;
            }
            let mut due = end;
            if self.wants_confirmation() {
                let again = sent.map(|at| at + patience.repeat);
                if again.is_none_or(|at| Instant::now() >= at) {
                    let command = Command::Confirm(&self.order).packet(&rights.board, &id);
                    let command = rights.allow(permit, command).map_err(Failed::Driver)?;
                    progress.step(1, 2, "confirming");
                    self.send(command).await;
                    sent = Some(Instant::now());
                }
                due = end.min(sent.unwrap_or(end) + patience.repeat);
            }
            if let Some(News::Reply(r)) = self.next(due).await
                && r.id == id
                && let Some(why) = Refusal::in_reply(&r)
                // Too many wrong words from somebody else: this one gets its turn later.
                && why != Refusal::Busy
            {
                return Err(Failed::NotConfirmed(why));
            }
        }
    }

    async fn send(&mut self, command: permit::Allowed) {
        if let Some(link) = &self.link
            && let Err(trouble) = link.send(command).await
        {
            (self.link, self.trouble) = (None, Some(trouble));
        }
    }

    /// One more attempt to reach the broker; only a refused account ends it for good.
    async fn reconnect(&mut self, end: Instant) -> Result<(), Failed> {
        sleep(PAUSE.min(end - Instant::now())).await;
        match self.loader.connect().await {
            Ok(link) => (self.link, self.trouble) = (Some(link), None),
            Err(Fault::Broker(t)) if t.why == Why::Refused => return Err(Failed::Broker(t)),
            Err(Fault::Broker(t)) => self.trouble = Some(t),
            Err(Fault::Device(e)) => return Err(Failed::Driver(e)),
        }
        Ok(())
    }

    /// What the last status says, if the board was there and could be understood.
    fn present(&self) -> Option<Running> {
        let status = self.last.clone().filter(|s| s.online)?;
        Running::of(status)
    }

    fn wants_confirmation(&self) -> bool {
        self.present().is_some_and(|now| {
            now.elf == self.order.job().elf && !now.confirmed && can_return(&now.chip)
        })
    }

    /// What can be said for sure already now.
    fn verdict(&self) -> Option<Result<(), Failed>> {
        let now = self.present()?;
        if !now.is_same_board(&self.old) {
            Some(Err(Failed::OtherBoard))
        } else if now.elf == self.order.job().elf {
            now.confirmed.then_some(Ok(()))
        } else if now.elf != self.old.elf {
            Some(Err(Failed::OtherProgram))
        } else {
            // Before its goodbye this is still the time before the restart.
            self.gone.then(|| Err(self.old_program()))
        }
    }

    /// A board that never took the order still has the new program, also when it has lost its
    /// connection meanwhile. The order is good until the time of the job is over.
    fn can_still_start(&self) -> bool {
        !self.accepted && now() < self.order.job().until
    }

    fn old_program(&self) -> Failed {
        match self.can_still_start() {
            false => Failed::OldProgram,
            true => Failed::NotTaken {
                minutes: self.order.job().until.saturating_sub(now()).div_ceil(60),
            },
        }
    }

    /// What remains to be said when time is over.
    fn last_word(&self) -> Failed {
        match (&self.trouble, self.present()) {
            (Some(trouble), _) => Failed::Broker(trouble.clone()),
            (None, Some(now)) if now.elf == self.order.job().elf => Failed::Unconfirmed,
            // It still answers or answers again, and what it runs is the old program.
            (None, Some(_)) => self.old_program(),
            // Not a word since the order: the board has neither taken it nor said goodbye.
            (None, None) if self.last.is_none() && self.can_still_start() => self.old_program(),
            (None, None) => Failed::Silent,
        }
    }
}
