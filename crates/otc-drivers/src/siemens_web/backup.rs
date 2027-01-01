//! The backup file of the whole CPU.
//!
//! It is made in STOP, and nobody but a person puts the CPU there. While the ticket of the
//! backup is open, the CPU refuses to go back to RUN. So whatever happens, the ticket is
//! closed. From V4.2 on an S7-1500 also makes it in RUN. Nothing says what that does to the
//! cycle time, so a person has to allow it first. The schedule makes a backup only in RUN:
//! in STOP it would keep the CPU there, and nobody would know why.

use std::pin::pin;

use otc_core::{
    Artifact, ArtifactClass, Capture, DriverError, DriverResult, Identity, Progress, Text,
};
use serde_json::{Value, json};
use tokio::{
    sync::oneshot::{Receiver, error::TryRecvError},
    time::{Duration, Instant, interval_at, sleep},
};

use super::{
    answer::{Answers, BACKUP, CardInfo, Named, TicketInfo, Tickets, refusal},
    client::{Client, DENIED},
    health::{CARD, MODE, RIGHTS},
    identity,
    permit::{Call, Errand, LARGEST, is_ticket},
    session::Cpu,
    settings::Terms,
};

pub const CREATE: &str = "Plc.CreateBackup";
const BROWSE: &str = "Api.BrowseTickets";
pub const CLOSE: &str = "Api.CloseTicket";
pub const FILE: &str = "cpu.s7pbkp";
/// The machine stands still all the time, so a file that only trickles is given up.
pub const LONGEST: Duration = Duration::from_secs(3600);

/// `caller` ends when nobody waits for the result any more.
pub async fn read(
    cpu: &mut Cpu,
    terms: Terms,
    progress: &Progress,
    caller: &mut Receiver<()>,
) -> DriverResult<Capture> {
    if !cpu.has(CREATE) {
        return Err(DriverError::Unsupported(
            "this CPU makes no backup over the Web API; S7-1500 can from V3.0 on, S7-1200 G2 \
             from V4.1 on"
                .into(),
        ));
    }
    cpu.enter().await?;
    if cpu.side.is_some() {
        return Err(DriverError::Unsupported(
            "backups of redundant R/H systems".into(),
        ));
    }
    let identity = identity::read(cpu).await?;
    // Before there is a ticket, because nothing may fail between it and its closing.
    let mut second = cpu.second_client()?;
    let terms = Terms {
        in_run: terms.in_run && makes_it_in_run(cpu, &identity),
        ..terms
    };
    let (expected, standing) = check(cpu, terms).await?;
    if caller.try_recv() == Err(TryRecvError::Closed) {
        return Err(cancelled());
    }

    progress.step(0, 100, FILE);
    let ticket = create(cpu).await?;
    let image = match still(cpu, terms, standing).await {
        Ok(()) => fetch(cpu, &mut second, &ticket, expected, progress, caller).await,
        Err(error) => Err(error),
    };
    let image = match image {
        Ok(image) => confirm(cpu, &ticket, image).await,
        Err(error) => Err(error),
    };
    let is_closed = close(cpu, &ticket).await;
    let image = match image {
        Err(error) if !is_closed => return Err(may_be_locked(&error)),
        image => image?,
    };
    progress.step(100, 100, FILE);
    Ok(Capture {
        identity,
        artifacts: vec![Artifact::new(FILE, ArtifactClass::DeviceImage, image)],
        included: vec![ArtifactClass::DeviceImage],
        missing: missing(is_closed, standing),
        restorable: true,
    })
}

/// What the CPU does while its backup is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    Stop,
    Run,
}

/// The manual names S7-1500 from V4.2 on. For the second generation of S7-1200 it is not
/// clear, so that one stays with STOP.
fn makes_it_in_run(cpu: &Cpu, identity: &Identity) -> bool {
    let order = identity.order_code.as_deref().unwrap_or_default();
    let order: String = order.chars().filter(|c| !c.is_whitespace()).collect();
    cpu.has("Modules.UpdateFirmware") && order.starts_with("6ES75")
}

/// Everything that has to be right before the CPU is asked for a backup. Returns the size
/// of what is on the card, if the CPU tells it, and the mode it is in.
async fn check(cpu: &mut Cpu, terms: Terms) -> DriverResult<(Option<u64>, Standing)> {
    let calls = vec![Call::plain(RIGHTS), Call::plain(CARD), Call::plain(MODE)];
    let mut answers = cpu.ask(calls).await?;
    let rights: Vec<Named> = answers.need(RIGHTS)?;
    if !rights.iter().any(|r| r.name == BACKUP) {
        return Err(refusal(CREATE, DENIED));
    }
    let card: Option<CardInfo> = answers.spare(CARD);
    let used = card.and_then(|c| c.load_memory).and_then(|c| c.used());
    if used.is_some_and(|used| used > LARGEST) {
        return Err(DriverError::Precondition(format!(
            "more than {} MB are on the memory card; use the web page of the CPU",
            LARGEST >> 20
        )));
    }
    let standing = standing(&mut answers, terms)?;
    Ok((used, standing))
}

/// The other kinds of STOP are states in which the CPU is busy with itself.
fn standing(answers: &mut Answers, terms: Terms) -> DriverResult<Standing> {
    let not = |why: &str| Err(DriverError::Precondition(why.into()));
    match answers.need::<String>(MODE)?.as_str() {
        "stop" if terms.unattended => not(
            "the CPU is in STOP, and a backup would keep it there. The schedule makes one when \
             the CPU is in RUN again",
        ),
        "stop" => Ok(Standing::Stop),
        "run" if terms.in_run => Ok(Standing::Run),
        _ => not(
            "the CPU is not in STOP. Put it there only if the machine allows it, then start \
             the backup again; nothing was changed. An S7-1500 makes a backup in RUN from \
             V4.2 on, if the settings of the connection allow it",
        ),
    }
}

/// Somebody may have turned the switch just before the ticket was made. A ticket that was
/// made in STOP keeps the CPU there.
async fn still(cpu: &mut Cpu, terms: Terms, before: Standing) -> DriverResult<()> {
    let mut answers = cpu.ask(vec![Call::plain(MODE)]).await?;
    match standing(&mut answers, terms)? == before {
        true => Ok(()),
        false => Err(DriverError::Precondition(
            "the mode of the CPU changed when the backup began; nothing was read".into(),
        )),
    }
}

async fn create(cpu: &mut Cpu) -> DriverResult<String> {
    let token = cpu.token().to_owned();
    let calls = vec![Call::plain(CREATE)];
    let outcomes = cpu.client.call(Errand::Backup, calls, &token).await;
    let outcomes = outcomes.map_err(|e| may_be_locked(&e))?;
    let ticket: String = Answers::new([CREATE].into_iter().zip(outcomes)).need(CREATE)?;
    match is_ticket(&ticket) {
        true => Ok(ticket),
        false => {
            let error = DriverError::protocol("the CPU gave no usable ticket");
            Err(may_be_locked(&error))
        }
    }
}

/// There may be a ticket that nobody can close.
fn may_be_locked(error: &DriverError) -> DriverError {
    DriverError::Precondition(format!(
        "{error}. The backup is not closed properly: the CPU may refuse to go to RUN for some \
         minutes"
    ))
}

/// Downloads over one connection and looks at the ticket over the other: without a call
/// that carries the token, the session ends in the middle of a long download.
async fn fetch(
    cpu: &mut Cpu,
    second: &mut Client,
    ticket: &str,
    expected: Option<u64>,
    progress: &Progress,
    caller: &mut Receiver<()>,
) -> DriverResult<Vec<u8>> {
    let (patience, token) = (cpu.client.patience(), cpu.token().to_owned());
    let progress = progress.clone();
    let received = move |bytes: u64| {
        // The size of the file is not known, only that of the card's content.
        let share = expected.filter(|e| *e > 0).map_or(1, |e| bytes * 100 / e);
        progress.step(share.clamp(1, 98) as u32, 100, FILE);
    };
    let download = cpu.client.download(ticket, LARGEST, patience, received);
    let mut download = pin!(download);
    let started = Instant::now();
    let mut beat = interval_at(started + patience, patience);
    loop {
        tokio::select! {
            image = &mut download => return image,
            _ = &mut *caller => {
                return Err(cancelled());
            }
            _ = beat.tick() => {
                if started.elapsed() > LONGEST {
                    return Err(DriverError::Precondition(
                        "the backup took more than an hour and was given up".into(),
                    ));
                }
                // Whether this works does not matter: the download shows how it goes.
                let _ = look(second, ticket, &token).await;
            }
        }
    }
}

fn cancelled() -> DriverError {
    DriverError::Precondition("the backup was cancelled".into())
}

/// A connection that breaks looks like the end of a file, so the CPU has to confirm it.
async fn confirm(cpu: &mut Cpu, ticket: &str, image: Vec<u8>) -> DriverResult<Vec<u8>> {
    let token = cpu.token().to_owned();
    let until = Instant::now() + cpu.client.patience();
    while Instant::now() < until {
        let now = match look(&mut cpu.client, ticket, &token).await {
            // The file is here already, so this is worth asking again.
            Err(error) if error.is_transient() => None,
            now => now?,
        };
        match now.as_ref().map(|t| t.state.as_str()) {
            Some("completed") => {
                let sent = now.and_then(|t| t.data?.bytes_processed);
                let is_whole = sent.is_none_or(|n| n == image.len() as u64);
                return match is_whole && !image.is_empty() {
                    true => Ok(image),
                    false => Err(DriverError::protocol("the backup file is not complete")),
                };
            }
            None | Some("created" | "active") => sleep(cpu.pause()).await,
            Some(_) => break,
        }
    }
    Err(DriverError::protocol(
        "the CPU does not confirm that the backup is complete",
    ))
}

/// `None` while the CPU is too busy to say.
pub async fn look(
    client: &mut Client,
    ticket: &str,
    token: &str,
) -> DriverResult<Option<TicketInfo>> {
    let calls = vec![Call::with(BROWSE, vec![("id", json!(ticket))])];
    let outcomes = client.call(Errand::Ticket(ticket), calls, token).await?;
    let mut answers = Answers::new([BROWSE].into_iter().zip(outcomes));
    if matches!(answers.code(BROWSE), Some(1 | 3)) {
        return Ok(None);
    }
    let tickets: Tickets = answers.need(BROWSE)?;
    match tickets.tickets.into_iter().find(|t| t.id == ticket) {
        None => Err(DriverError::protocol(
            "the CPU does not know the ticket of the backup",
        )),
        own => Ok(own),
    }
}

/// Tries for a minute, because an open ticket keeps the CPU out of RUN.
async fn close(cpu: &mut Cpu, ticket: &str) -> bool {
    let token = cpu.token().to_owned();
    let until = Instant::now() + cpu.client.patience();
    while Instant::now() < until {
        let calls = vec![Call::with(CLOSE, vec![("id", json!(ticket))])];
        let errand = Errand::Ticket(ticket);
        match cpu.client.call(errand, calls, &token).await.as_deref() {
            // 400: there is no such ticket any more.
            Ok([Ok(Value::Bool(true)) | Err(400)]) => return true,
            // The session is gone, so there is no way to the ticket.
            Ok([Err(DENIED)]) => return false,
            _ => sleep(cpu.pause()).await,
        }
    }
    false
}

fn missing(is_closed: bool, standing: Standing) -> Vec<Text> {
    let mut missing = vec![
        Text::new(
            "TIA Portal projesi. Bu dosya düzenlenemez ve STEP 7 ile değil, yalnızca CPU'nun web sunucusuyla geri yüklenir.",
            "The TIA Portal project. This file cannot be edited, and only the web server of the CPU puts it back, not STEP 7.",
        ),
        Text::new(
            "Gizli PLC yapılandırma verilerini koruyan parola. Ayrıca saklayın.",
            "The password for confidential PLC configuration data. Keep it separately.",
        ),
        Text::new(
            "Tanı arabelleği ve saat.",
            "The diagnostic buffer and the clock.",
        ),
    ];
    if standing == Standing::Run {
        missing.push(Text::new(
            "Yedek CPU çalışırken alındı. O sırada değişen kalıcı değerler birbirini tutmayabilir.",
            "Made while the CPU was running. Retentive values that changed meanwhile may not fit together.",
        ));
    }
    if !is_closed {
        missing.insert(
            0,
            Text::new(
                "Dikkat: yedek bileti kapatılamadı. CPU birkaç dakika RUN'a geçmeyebilir.",
                "Caution: the ticket of the backup could not be closed. The CPU may refuse to go to RUN for some minutes.",
            ),
        );
    }
    missing
}
