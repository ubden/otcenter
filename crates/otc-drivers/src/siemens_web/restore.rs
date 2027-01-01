//! Puts the backup file of a whole CPU back. See annex A of `docs/protokol/siemens-webapi.md`.
//!
//! The CPU takes the file twice. After the first time it erases its memory card and starts
//! again with an empty web server; after the second time it starts with the restored project.
//! In between it has no program, so nothing there gives up early, and a restore that was cut
//! off goes on from there. Nobody but a person puts the CPU into STOP or RUN.

use std::{net::Ipv6Addr, pin::pin};

use async_trait::async_trait;
use bytes::Bytes;
use otc_core::{
    Capture, DriverError, DriverResult, Endpoint, MaintenancePermit, Progress, Proof, Text, Writer,
};
use serde_json::json;
use tokio::time::{Duration, Instant, sleep};

use super::{
    DRIVER_ID,
    answer::{Answers, Named, RESTORE as RIGHT, refusal},
    backup::{self, CREATE, FILE, LONGEST},
    client::{DENIED, presented},
    health::{MODE, RIGHTS},
    permit::{Call, Errand, LARGEST, Right, is_ticket},
    session::{self, Cpu},
};
use crate::{boards::text::clean, net::to_the_end};

const RESTORE: &str = "Plc.RestoreBackup";
const SAFETY: &str = "Failsafe.ReadParameters";
/// The machine has no program at this point, so the second half is worth several attempts.
const ATTEMPTS: u32 = 3;
/// After so many questions without an answer the CPU counts as gone.
const SILENT: u32 = 3;
/// In units of the patience of the connection, which is a minute as a rule.
const RESTART: u32 = 5;

pub struct SiemensWebWriter;

#[async_trait]
impl Writer for SiemensWebWriter {
    fn driver_id(&self) -> &'static str {
        DRIVER_ID
    }

    fn takes(&self) -> &'static str {
        FILE
    }

    fn warnings(&self) -> Vec<Text> {
        vec![
            Text::new(
                "CPU'yu STOP'a siz almalısınız. OTCenter makineyi ne durdurur ne çalıştırır.",
                "You have to put the CPU into STOP yourself. OTCenter neither stops nor starts the machine.",
            ),
            Text::new(
                "Hafıza kartı silinir: program, yapılandırma, reçeteler, veri günlükleri ve kalıcı değerler yedekteki hâline döner.",
                "The memory card is erased: program, configuration, recipes, data logs and retentive values go back to what the backup holds.",
            ),
            Text::new(
                "CPU iki kez yeniden başlar. Arada programı yoktur; bağlantı o sırada kesilirse geri yüklemeyi yeniden başlatın, kaldığı yerden sürer.",
                "The CPU starts again twice. In between it has no program; if the connection breaks then, start the restore again and it goes on from there.",
            ),
            Text::new(
                "Kullanıcılar, parolalar, sertifika ve IP ayarı yedekten gelir. Yedekten sonra değiştilerse CPU'ya bu bağlantıyla ulaşılamayabilir.",
                "Users, passwords, certificate and IP settings come from the backup. If they were changed since, the CPU may not be reachable over this connection.",
            ),
            Text::new(
                "Yeniden başladıktan sonra hangi kipte kalacağı belgede yazmaz. Makinenin çalışmaya başlayabileceğini varsayın; mutlak kodlayıcılı eksenleri yeniden referanslayın.",
                "The manual does not say in which mode it stays afterwards. Expect that the machine can start to run; home the axes with absolute encoders again.",
            ),
        ]
    }

    fn afterwards(&self) -> Option<Text> {
        Some(Text::new(
            "CPU'nun hangi kipte kaldığına cihazda bakın. STOP'taysa makine güvenliyken RUN'a siz alın. Kullanıcılar ve parolalar artık yedektekilerdir.",
            "Look at the CPU to see in which mode it has stayed. If it is in STOP, put it into RUN yourself while the machine is safe. Users and passwords are now those of the backup.",
        ))
    }

    /// A new backup is never the same file, and it would keep the CPU out of RUN once more.
    fn proof(&self) -> Proof {
        Proof::Checksum
    }

    async fn is_waiting(&self, ep: &Endpoint) -> DriverResult<bool> {
        Ok(is_open(&Cpu::reach(ep).await?))
    }

    async fn restore(
        &self,
        ep: &Endpoint,
        capture: &Capture,
        permit: &MaintenancePermit,
        progress: &Progress,
    ) -> DriverResult<()> {
        let file = capture.artifacts.iter().find(|a| a.path == FILE);
        let image = match file {
            Some(f) if (1..=LARGEST).contains(&(f.bytes.len() as u64)) => {
                Bytes::from(f.bytes.clone())
            }
            _ => return stop("this version holds no backup of a CPU that can be sent"),
        };
        // An address in brackets is one of these as well.
        let host = ep.host.trim().trim_matches(['[', ']']);
        if host.parse::<Ipv6Addr>().is_ok() {
            return Err(refusal(RESTORE, 1003));
        }
        let job = Job {
            ep: ep.clone(),
            image,
            right: Right::of(permit),
            progress: progress.clone(),
        };
        // A caller who goes away must not leave a CPU without a program behind.
        to_the_end(async move { job.run().await }).await
    }
}

/// An earlier restore has erased the CPU, and it waits for the rest. It offers the few methods
/// for that and no longer the one for a backup.
pub fn is_open(cpu: &Cpu) -> bool {
    cpu.has(RESTORE) && !cpu.has(CREATE)
}

/// How sending the file once has ended.
enum Sent {
    /// The CPU says that it starts again now.
    Taken,
    /// It does not answer any more. Perhaps it starts again.
    Silent,
    /// The CPU does not take the file, and says this about it.
    Refused(String),
}

/// What answers after a restart.
enum Found {
    /// The CPU is empty and waits for the file.
    Open(Box<Cpu>),
    /// It has all its methods, so it has a project.
    Whole,
    /// Something at this address shows another certificate, whose SHA-256 this is.
    Stranger(String),
    Nobody,
}

struct Job {
    ep: Endpoint,
    image: Bytes,
    right: Right,
    progress: Progress,
}

impl Job {
    async fn run(self) -> DriverResult<()> {
        // Afterwards the CPU knows no session of before.
        if let Some(cpu) = session::rested(&self.ep) {
            cpu.leave().await;
        }
        let cpu = Cpu::reach(&self.ep).await;
        let cpu = cpu.map_err(DriverError::untouched)?;
        let cpu = match is_open(&cpu) {
            true => cpu,
            false => self.erase(cpu).await?,
        };
        self.fill(cpu).await?;
        self.progress.step(100, 100, FILE);
        Ok(())
    }

    /// The first half: the CPU checks the file, erases its card and starts again.
    async fn erase(&self, mut cpu: Cpu) -> DriverResult<Cpu> {
        let sent = match self.check(&mut cpu).await {
            Ok(()) => self.send(&mut cpu, 0).await,
            Err(e) => Err(e),
        };
        let (longest, is_taken) = match sent {
            Ok(Sent::Taken) => (RESTART, true),
            Ok(Sent::Silent) => (2, false),
            Ok(Sent::Refused(why)) => {
                cpu.leave().await;
                return stop(format!(
                    "nothing was written: the CPU does not take this file ({why})"
                ));
            }
            // It gave no ticket, so it has not seen the file.
            Err(e) => {
                cpu.leave().await;
                return Err(e.untouched());
            }
        };
        self.progress.step(45, 100, "1/2");
        let session = cpu;
        match self.wait(longest, true).await {
            Found::Open(cpu) => Ok(*cpu),
            // It has never spoken of a restart, and its program is still there.
            Found::Whole if !is_taken => {
                session.leave().await;
                stop("nothing was written: the CPU did not begin with the restore. Try again")
            }
            Found::Whole => Err(DriverError::protocol(
                "the CPU wanted to erase its memory card but still has a project. Look at it before \
                 you do anything else",
            )),
            Found::Stranger(sha256) if !is_taken => Err(unsure(format!(
                "what answers at its address now shows another certificate, whose SHA-256 is {sha256}"
            ))),
            Found::Nobody if !is_taken => Err(unsure("it does not answer any more")),
            Found::Stranger(sha256) => Err(DriverError::Protocol(format!(
                "the CPU was erased and now shows another certificate. Its SHA-256 is {sha256}. \
                 Enter it in the connection if it is really this CPU, then start the restore \
                 again: it goes on from here. Until then the CPU has no program"
            ))),
            Found::Nobody => Err(unfinished("it does not answer after its restart")),
        }
    }

    /// Everything that has to be right before the CPU is asked.
    async fn check(&self, cpu: &mut Cpu) -> DriverResult<()> {
        if !cpu.has(RESTORE) {
            return Err(DriverError::Unsupported(
                "this CPU takes no backup back over the Web API; S7-1500 can from V3.0 on, \
                 S7-1200 G2 from V4.1 on"
                    .into(),
            ));
        }
        if cpu.has(SAFETY) {
            return Err(DriverError::Unsupported("restoring a fail-safe CPU".into()));
        }
        cpu.enter().await?;
        if cpu.side.is_some() {
            return Err(DriverError::Unsupported(
                "restoring redundant R/H systems".into(),
            ));
        }
        let calls = vec![Call::plain(RIGHTS), Call::plain(MODE)];
        let mut answers = cpu.ask(calls).await?;
        let rights: Vec<Named> = answers.need(RIGHTS)?;
        if !rights.iter().any(|r| r.name == RIGHT) {
            return Err(refusal(RESTORE, DENIED));
        }
        match answers.need::<String>(MODE)?.as_str() {
            "stop" => Ok(()),
            _ => stop(
                "the CPU is not in STOP. Put it there only if the machine allows it, then start \
                 the restore again; nothing was changed",
            ),
        }
    }

    /// The second half: the CPU takes the whole file and starts with it.
    async fn fill(&self, cpu: Cpu) -> DriverResult<()> {
        let mut cpu = Some(cpu);
        let mut why = String::new();
        // Whether the last thing heard was silence in the middle of the file.
        let mut is_lost = false;
        for _ in 0..ATTEMPTS {
            let mut now = match cpu.take() {
                Some(cpu) => cpu,
                None => match self.wait(RESTART, true).await {
                    Found::Open(cpu) => *cpu,
                    Found::Whole => return Ok(()),
                    // It had the whole file after all, and with the project came its certificate.
                    Found::Stranger(_) if is_lost => return Ok(()),
                    Found::Stranger(sha256) => {
                        why = format!("its certificate is another one now, SHA-256 {sha256}");
                        break;
                    }
                    Found::Nobody if is_lost => return Err(lost()),
                    Found::Nobody => {
                        why = "it does not answer".into();
                        break;
                    }
                },
            };
            is_lost = false;
            // Not repeated: another attempt with a wrong password could lock the account.
            now.enter().await.map_err(unfinished)?;
            let (longest, is_taken) = match self.send(&mut now, 50).await {
                Ok(Sent::Taken) => (RESTART, true),
                Ok(Sent::Silent) => (2, false),
                Ok(Sent::Refused(state)) => {
                    why = format!("it does not take the file: {state}");
                    now.leave().await;
                    continue;
                }
                Err(e) => {
                    why = e.to_string();
                    now.leave().await;
                    sleep(self.pause()).await;
                    continue;
                }
            };
            self.progress.step(95, 100, "2/2");
            match self.wait(longest, false).await {
                // With the project came its certificate, which can be an older one.
                Found::Whole | Found::Stranger(_) => return Ok(()),
                Found::Open(cpu) => {
                    why = "the file did not arrive whole".into();
                    // Its session is another one than that of the attempt before.
                    now.leave().await;
                    drop(cpu);
                }
                Found::Nobody if !is_taken => is_lost = true,
                Found::Nobody => {
                    return Err(DriverError::protocol(
                        "the CPU has taken the whole backup but does not answer after its \
                         restart. Perhaps the backup holds another IP address or no web server; \
                         look at the CPU",
                    ));
                }
            }
        }
        Err(if is_lost { lost() } else { unfinished(why) })
    }

    /// Sends the file and follows its ticket. An error says that the CPU gave no ticket.
    async fn send(&self, cpu: &mut Cpu, base: u32) -> DriverResult<Sent> {
        let mut second = cpu.second_client()?;
        let token = cpu.token().to_owned();
        let ticket = self.ticket(cpu, &token, base > 0).await?;
        let step = if base > 0 { "2/2" } else { "1/2" };
        self.progress.step(base, 100, step);
        let whole = self.image.len() as u64;
        let mut sending = pin!(second.upload(&self.right, &ticket, self.image.clone(), LONGEST));
        let mut is_sent = false;
        let (mut unanswered, mut has_begun) = (0, false);
        let mut last = (0, Instant::now());
        let sent = loop {
            tokio::select! {
                status = &mut sending, if !is_sent => {
                    is_sent = true;
                    // Whatever broke off here, the ticket knows more about it.
                    if let Ok(status @ 400..) = status && !has_begun {
                        break Sent::Refused(format!("status {status}"));
                    }
                    last.1 = Instant::now();
                }
                _ = sleep(cpu.pause()) => {
                    let now = match backup::look(&mut cpu.client, &ticket, &token).await {
                        Ok(now) => now,
                        Err(_) => {
                            unanswered += 1;
                            if unanswered >= SILENT {
                                break Sent::Silent;
                            }
                            continue;
                        }
                    };
                    unanswered = 0;
                    let Some(now) = now else { continue };
                    match now.state.as_str() {
                        "rebooting_format" | "rebooting" => break Sent::Taken,
                        state if state.starts_with("failed") => {
                            // The plain word can also mean that it broke off later on.
                            break match state == "failed" && base == 0 {
                                true => Sent::Silent,
                                false => Sent::Refused(clean(state, 40)),
                            };
                        }
                        state => has_begun |= state != "waiting",
                    }
                    let bytes = now.data.and_then(|d| d.bytes_processed).unwrap_or(0);
                    if bytes != last.0 {
                        last = (bytes, Instant::now());
                        let share = (bytes.min(whole) * 40 / whole) as u32;
                        self.progress.step(base + share, 100, step);
                    }
                    if last.1.elapsed() > cpu.client.patience() {
                        break match has_begun {
                            true => Sent::Silent,
                            false => Sent::Refused("it did not begin".into()),
                        };
                    }
                }
            }
        };
        if !matches!(sent, Sent::Taken) {
            // One that is still open would keep the next restore out.
            let close = Call::with(backup::CLOSE, vec![("id", json!(ticket))]);
            let errand = Errand::Ticket(&ticket);
            let _ = cpu.client.call(errand, vec![close], &token).await;
        }
        Ok(sent)
    }

    /// While the CPU has no program, an earlier ticket may have to end first.
    async fn ticket(&self, cpu: &mut Cpu, token: &str, is_patient: bool) -> DriverResult<String> {
        let until = Instant::now() + 2 * cpu.client.patience();
        loop {
            let password = vec![("password", json!(cpu.password()))];
            let calls = vec![Call::with(RESTORE, password)];
            let errand = Errand::Restore(&self.right);
            let outcomes = cpu.client.call(errand, calls, token).await?;
            let mut answers = Answers::new([RESTORE].into_iter().zip(outcomes));
            let may_pass = matches!(answers.code(RESTORE), Some(1 | 3 | 4 | 1001));
            if may_pass && is_patient && Instant::now() < until {
                sleep(cpu.pause()).await;
                continue;
            }
            let ticket: String = answers.need(RESTORE)?;
            return match is_ticket(&ticket) {
                true => Ok(ticket),
                false => Err(DriverError::protocol("the CPU gave no usable ticket")),
            };
        }
    }

    /// Waits until the CPU is what a restart makes of it. Shortly before the restart it still
    /// is what it was.
    async fn wait(&self, longest: u32, for_open: bool) -> Found {
        let until = Instant::now() + longest * self.patience();
        let mut found = Found::Nobody;
        while Instant::now() < until {
            found = match Cpu::reach(&self.ep).await {
                Ok(cpu) if is_open(&cpu) => Found::Open(cpu.into()),
                Ok(_) => Found::Whole,
                Err(e) => match presented(&e) {
                    Some(sha256) => return Found::Stranger(sha256),
                    None => Found::Nobody,
                },
            };
            match &found {
                Found::Open(_) if for_open => break,
                Found::Whole if !for_open => break,
                _ => sleep(self.pause()).await,
            }
        }
        found
    }

    /// The same as of its connections.
    fn patience(&self) -> Duration {
        (self.ep.timeout * 20).min(Duration::from_secs(60))
    }

    fn pause(&self) -> Duration {
        self.ep.timeout / 6
    }
}

fn stop<T>(why: impl Into<String>) -> DriverResult<T> {
    Err(DriverError::Precondition(why.into()))
}

/// The first file broke off, and the CPU has not said that it begins with it.
fn unsure(why: impl std::fmt::Display) -> DriverError {
    DriverError::Protocol(format!(
        "the connection broke off while the file was sent, and {why}. It is not known whether the \
         CPU was erased. Look at it; when it answers again, start the restore again"
    ))
}

/// The second file broke off, and nobody has answered since.
fn lost() -> DriverError {
    DriverError::protocol(
        "the CPU was erased, the connection broke off while the backup was sent, and it does not \
         answer any more. It is not known whether it has the program. When it answers again, start \
         the restore again: it goes on where it stopped",
    )
}

fn unfinished(why: impl std::fmt::Display) -> DriverError {
    DriverError::Protocol(format!(
        "the CPU has no program now: it was erased, and the backup is not in it yet ({why}). \
         Start the restore again, it goes on from here, or load the program with TIA Portal"
    ))
}
