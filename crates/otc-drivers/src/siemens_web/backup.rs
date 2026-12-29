//! The backup file of the whole CPU.
//!
//! It is made only in STOP, and nobody but a person puts the CPU there. While the ticket of
//! the backup is open, the CPU refuses to go back to RUN. So whatever happens, the ticket
//! is closed. That V4.2 also allows a backup in RUN is not used: nothing says what it does
//! to the cycle time.

use std::pin::pin;

use otc_core::{
    Artifact, ArtifactClass, Capture, DriverError, DriverResult, Progress, RunMode, Text,
};
use serde::de::DeserializeOwned;
use serde_json::json;
use tokio::{
    sync::oneshot::{Receiver, error::TryRecvError},
    time::{Instant, interval_at, sleep},
};

use super::{
    answer::{Answers, BACKUP, CardInfo, Named, TicketInfo, Tickets, refusal},
    client::{Client, DENIED},
    health::{CARD, MODE, RIGHTS, run_mode},
    identity,
    permit::{Call, Errand, is_ticket},
    session::Cpu,
};

const CREATE: &str = "Plc.CreateBackup";
const BROWSE: &str = "Api.BrowseTickets";
const CLOSE: &str = "Api.CloseTicket";
const FILE: &str = "cpu.s7pbkp";
/// It is held in memory. A card with more is one with recipes and logs.
const LARGEST: u64 = 512 << 20;

/// `caller` ends when nobody waits for the result any more.
pub async fn read(
    cpu: &mut Cpu,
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
    let expected = check(cpu).await?;
    if caller.try_recv() == Err(TryRecvError::Closed) {
        return Err(cancelled());
    }

    progress.step(0, 100, FILE);
    let ticket = create(cpu).await?;
    let image = fetch(cpu, &mut second, &ticket, expected, progress, caller).await;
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
        missing: missing(is_closed),
        restorable: true,
    })
}

/// Everything that has to be right before the CPU is asked for a backup. Returns the size
/// of what is on the card, if the CPU tells it.
async fn check(cpu: &mut Cpu) -> DriverResult<Option<u64>> {
    let calls = vec![Call::plain(RIGHTS), Call::plain(CARD), Call::plain(MODE)];
    let mut answers = cpu.ask(calls).await?;
    let rights: Vec<Named> = answers.need(RIGHTS)?;
    if !rights.iter().any(|r| r.name == BACKUP) {
        return Err(refusal(CREATE, DENIED));
    }
    let card: Option<CardInfo> = answers.spare(CARD)?;
    let used = card.and_then(|c| c.load_memory).and_then(|c| c.used());
    if used.is_some_and(|used| used > LARGEST) {
        return Err(DriverError::Precondition(format!(
            "more than {} MB are on the memory card; use the web page of the CPU",
            LARGEST >> 20
        )));
    }
    let mode: String = answers.need(MODE)?;
    match run_mode(&mode) {
        RunMode::Stop if mode == "stop" => Ok(used),
        _ => Err(DriverError::Precondition(
            "the CPU is not in STOP. Put it there only if the machine allows it, then start \
             the backup again; nothing was changed"
                .into(),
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
    let mut beat = interval_at(Instant::now() + patience, patience);
    loop {
        tokio::select! {
            image = &mut download => return image,
            _ = &mut *caller => {
                return Err(cancelled());
            }
            _ = beat.tick() => {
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
        let now = look(&mut cpu.client, ticket, &token).await?;
        match now.state.as_str() {
            "completed" => {
                let sent = now.data.and_then(|d| d.bytes_processed);
                let is_whole = sent.is_none_or(|n| n == image.len() as u64);
                return match is_whole && !image.is_empty() {
                    true => Ok(image),
                    false => Err(DriverError::protocol("the backup file is not complete")),
                };
            }
            "created" | "active" => sleep(cpu.pause()).await,
            _ => break,
        }
    }
    Err(DriverError::protocol(
        "the CPU does not confirm that the backup is complete",
    ))
}

async fn look(client: &mut Client, ticket: &str, token: &str) -> DriverResult<TicketInfo> {
    let tickets: Tickets = with_ticket(client, BROWSE, ticket, token).await?;
    let own = tickets.tickets.into_iter().find(|t| t.id == ticket);
    own.ok_or_else(|| DriverError::protocol("the CPU does not know the ticket of the backup"))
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
            Ok([Ok(_) | Err(400)]) => return true,
            // The session is gone, so there is no way to the ticket.
            Ok([Err(DENIED)]) => return false,
            _ => sleep(cpu.pause()).await,
        }
    }
    false
}

async fn with_ticket<T: DeserializeOwned>(
    client: &mut Client,
    method: &'static str,
    ticket: &str,
    token: &str,
) -> DriverResult<T> {
    let calls = vec![Call::with(method, vec![("id", json!(ticket))])];
    let outcomes = client.call(Errand::Ticket(ticket), calls, token).await?;
    Answers::new([method].into_iter().zip(outcomes)).need(method)
}

fn missing(is_closed: bool) -> Vec<Text> {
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
