//! Puts the stored application of a Modicon M241, M251 or M262 back. See section 5.3 of
//! `docs/protokol/dosya-aktarimi.md`.
//!
//! The controller looks at these files only when it starts, so a half-written application would
//! come to light weeks later. That is why a restore ends in one of two ways: every file was
//! read again and is the one of the version, or the files of before are back. The restart is
//! left to a person.

use async_trait::async_trait;
use otc_core::{
    Capture, DriverError, DriverResult, Endpoint, MaintenancePermit, Progress, Text, Writer,
};
use tokio::time::sleep;

use super::{
    SCHNEIDER_ID,
    backup::{Found, Gaps, fetch, stored, survey},
    client::FtpClient,
    look,
    permit::Goal,
    place::join,
    profile::{APPLICATION, BOOT, BOOT_CHECK, SCHNEIDER, SETTINGS, WRITABLE},
    reply::Reply,
};
use crate::net::to_the_end;

/// A mixture of two applications is worth several attempts to end it.
const ATTEMPTS: u32 = 3;

pub struct SchneiderWriter;

#[async_trait]
impl Writer for SchneiderWriter {
    fn driver_id(&self) -> &'static str {
        SCHNEIDER_ID
    }

    fn takes(&self) -> &'static str {
        "usr/App/Application.app"
    }

    fn proves(&self, path: &str) -> bool {
        path.starts_with("usr/App/")
    }

    fn warnings(&self) -> Vec<Text> {
        vec![
            Text::new(
                "Dosyalar kontrolcünün kalıcı belleğine yazılır, çalışan program değişmez. Geri yüklenen program ancak kontrolcü yeniden başlatılınca geçerli olur; bunu siz yaparsınız.",
                "The files go to the non-volatile memory of the controller; the running program stays as it is. The restored one takes effect when the controller is started again, which is up to you.",
            ),
            Text::new(
                "O açılışta kalıcı değişkenler soğuk başlatmadaki gibi silinir. Projedeki başlangıç kipine göre makine kendiliğinden çalışmaya başlayabilir.",
                "At that start, retained variables are lost as with a cold start. Depending on the starting mode in the project, the machine can begin to run by itself.",
            ),
            Text::new(
                "Yazma bitene kadar kontrolcünün beslemesini kesmeyin. Yazma yarıda kalırsa önceki dosyalar geri konur ve sonuç size bildirilir.",
                "Do not switch the controller off before the end. If writing breaks off, the files of before are put back, and you are told the outcome.",
            ),
            Text::new(
                "/usr/App içinde bu sürümde olmayan uygulama dosyaları silinir. Machine.cfg da yedekten gelir ve başka bir IP adresi taşıyabilir. Reçeteler, günlükler, güvenlik duvarı ve kullanıcılar değişmez.",
                "Files of the application in /usr/App that this version does not have are removed. Machine.cfg comes from the backup as well and may hold another IP address. Recipes, logs, firewall and users stay as they are.",
            ),
            Text::new(
                "Hesabın FTP için VIEW ve ADD_REMOVE hakları olmalıdır.",
                "The account needs the rights VIEW and ADD_REMOVE for FTP.",
            ),
        ]
    }

    fn afterwards(&self) -> Option<Text> {
        Some(Text::new(
            "Program cihazda duruyor ama henüz çalışmıyor. Makine güvenliyken kontrolcüyü kapatıp açın, sonra çalışma durumunu denetleyin.",
            "The program is in the device but does not run yet. Switch the controller off and on while the machine is safe, then check its operating state.",
        ))
    }

    async fn is_waiting(&self, ep: &Endpoint) -> DriverResult<bool> {
        let mut c = FtpClient::open(ep, &[SCHNEIDER]).await?;
        let mut gaps = Gaps::default();
        let found = survey(&mut c, true, &mut gaps).await;
        c.leave().await;
        // An application that this account cannot see is another matter.
        let is_open = !gaps.refused.contains_key(APPLICATION) && gaps.unread.is_empty();
        let found = found?;
        let boot = found
            .iter()
            .find(|f| f.folder == APPLICATION && f.entry.name.eq_ignore_ascii_case(BOOT));
        match boot {
            _ if !is_open => Ok(false),
            // An empty one is what a restore leaves that was cut off.
            Some(boot) => Ok(boot.entry.size == Some(0)),
            None => {
                let is_ours = |f: &&Found| {
                    let is_it = |(folder, name): &(&str, &str)| {
                        f.folder == *folder && f.entry.name.eq_ignore_ascii_case(name)
                    };
                    f.folder == APPLICATION && f.entry.size != Some(0) && WRITABLE.iter().any(is_it)
                };
                let others = found.iter().filter(is_ours);
                let others: Vec<_> = others.map(|f| f.entry.name.as_str()).collect();
                if others.is_empty() {
                    return Ok(true);
                }
                // Perhaps the only copy of the source project. A backup needs an application.
                stop(format!(
                    "the controller has no {BOOT}, but {APPLICATION} holds {}. A restore would \
                     replace or remove that, and nothing was saved before. Save or remove it with \
                     Machine Expert, then start the restore again; nothing was changed",
                    others.join(", ")
                ))
            }
        }
    }

    async fn restore(
        &self,
        ep: &Endpoint,
        capture: &Capture,
        permit: &MaintenancePermit,
        progress: &Progress,
    ) -> DriverResult<()> {
        let of_version = |folder: &str, name: &str| {
            let path = stored(&join(folder, name));
            let file = capture
                .artifacts
                .iter()
                .find(|a| a.path.eq_ignore_ascii_case(&path));
            file.map(|a| a.bytes.clone())
        };
        let mut items = Vec::new();
        for (folder, name) in WRITABLE {
            let goal = of_version(folder, name);
            // A file for later settings may be all that keeps the controller reachable.
            if goal.is_some() || folder == APPLICATION {
                items.push(Item { folder, name, goal });
            }
        }
        let has = |name: &str| {
            let item = items.iter().find(|i| i.name == name);
            item.is_some_and(|i| i.goal.as_ref().is_some_and(|b| !b.is_empty()))
        };
        if !has(BOOT) || !has(BOOT_CHECK) {
            return stop(format!(
                "this version does not hold both {BOOT} and {BOOT_CHECK}, which belong together"
            ));
        }
        let total: usize = items.iter().flat_map(|i| &i.goal).map(Vec::len).sum();
        if total as u64 > SCHNEIDER.most_bytes {
            return stop("this version is too large for a controller");
        }
        let job = Job {
            ep: ep.clone(),
            goal: Goal::of(permit, items.iter().map(Item::path)),
            items,
            progress: progress.clone(),
        };
        // A caller who goes away must not leave half an application behind.
        let done = to_the_end(async move { job.run().await }).await;
        look::forget(ep);
        done
    }
}

/// A file of the application, in the order in which it is written.
struct Item {
    folder: &'static str,
    name: &'static str,
    /// `None`: the version does not have it, so it goes.
    goal: Option<Vec<u8>>,
}

impl Item {
    fn path(&self) -> String {
        join(self.folder, self.name)
    }
}

/// What the files hold, in the order of the items. `None`: not there.
type Content = Vec<Option<Vec<u8>>>;

struct Job {
    ep: Endpoint,
    items: Vec<Item>,
    goal: Goal,
    progress: Progress,
}

impl Job {
    async fn run(self) -> DriverResult<()> {
        let mut c = self.open().await.map_err(DriverError::untouched)?;
        let before = match self.read(&mut c).await {
            Ok(before) => before,
            Err(e) => {
                c.leave().await;
                return Err(e.untouched());
            }
        };
        let wanted: Content = self.items.iter().map(|i| i.goal.clone()).collect();
        let mut is_touched = false;
        let why = match self
            .bring(Some((c, before.clone())), &wanted, &mut is_touched)
            .await
        {
            Ok(()) => return Ok(()),
            Err(e) if !is_touched => return Err(e.untouched()),
            Err(e) => e,
        };
        self.progress.step(0, 0, "");
        match self.bring(None, &before, &mut is_touched).await {
            Ok(()) => stop(format!(
                "the application was not taken as a whole ({why}). The files of before are back; \
                 each was read again and is the same, so nothing has changed"
            )),
            Err(e) => Err(DriverError::Protocol(format!(
                "{APPLICATION} now holds a mixture of two applications ({why}), and the files of \
                 before could not be put back ({e}). The program goes on running. Do not start the \
                 controller again before this restore has succeeded, or load the application with \
                 Machine Expert"
            ))),
        }
    }

    async fn open(&self) -> DriverResult<FtpClient> {
        let mut c = FtpClient::open(&self.ep, &[SCHNEIDER]).await?;
        c.may_write(self.goal.clone());
        Ok(c)
    }

    /// Writes until the device holds what is `wanted`, and proves it by reading. `now` is what a
    /// session has just read.
    async fn bring(
        &self,
        mut now: Option<(FtpClient, Content)>,
        wanted: &Content,
        is_touched: &mut bool,
    ) -> DriverResult<()> {
        let mut last = DriverError::Timeout;
        for attempt in 0..ATTEMPTS {
            let (mut c, content) = match now.take() {
                Some(now) => now,
                None => {
                    sleep(self.ep.timeout * attempt / 2).await;
                    let mut c = match self.open().await {
                        Ok(c) => c,
                        Err(e) if e.is_transient() => {
                            last = e;
                            continue;
                        }
                        // Another attempt with a wrong password could lock the account.
                        Err(e) => return Err(e),
                    };
                    match self.read(&mut c).await {
                        Ok(content) => (c, content),
                        Err(e) => {
                            c.leave().await;
                            last = e;
                            continue;
                        }
                    }
                }
            };
            let done = self.write(&mut c, &content, wanted, is_touched).await;
            c.leave().await;
            match done {
                Ok(()) => return Ok(()),
                Err(e) => last = e,
            }
            if !*is_touched {
                break;
            }
        }
        Err(last)
    }

    async fn write(
        &self,
        c: &mut FtpClient,
        content: &Content,
        wanted: &Content,
        is_touched: &mut bool,
    ) -> DriverResult<()> {
        let total = self.items.len() as u32;
        // An empty application marks a restore that was cut off: without it the next one would
        // take what this one leaves for files of somebody else.
        let boot = self.items.iter().position(|i| i.name == BOOT);
        if let Some(at) = boot
            && content[at].is_none()
            && wanted[at].is_some()
        {
            let item = &self.items[at];
            if let Err(reply) = c.enter(item.folder).await? {
                return Err(refused(item, &reply));
            }
            let answer = c.store(item.name, &[]).await;
            *is_touched |= !matches!(answer, Ok(Err(_)));
            if let Err(reply) = answer? {
                return Err(refused(item, &reply));
            }
        }
        for (at, item) in self.items.iter().enumerate() {
            if content[at] == wanted[at] {
                continue;
            }
            self.progress.step(at as u32, 2 * total, item.name);
            if let Err(reply) = c.enter(item.folder).await? {
                return Err(refused(item, &reply));
            }
            let answer = match &wanted[at] {
                Some(bytes) => c.store(item.name, bytes).await,
                None => c.remove(item.name).await,
            };
            // Only a plain refusal leaves the file as it was.
            *is_touched |= !matches!(answer, Ok(Err(_)));
            if let Err(reply) = answer? {
                return Err(refused(item, &reply));
            }
        }
        self.progress.step(total, 2 * total, "");
        let is_same = self.read(c).await? == *wanted;
        self.progress.step(2 * total, 2 * total, "");
        match is_same {
            true => Ok(()),
            false => Err(DriverError::protocol(
                "what the device holds is not what was sent",
            )),
        }
    }

    async fn read(&self, c: &mut FtpClient) -> DriverResult<Content> {
        let mut gaps = Gaps::default();
        let found = survey(c, true, &mut gaps).await?;
        for folder in [APPLICATION, SETTINGS] {
            if let Some(reply) = gaps.refused.get(folder)
                && self.items.iter().any(|i| i.folder == folder)
            {
                return Err(DriverError::Protected(format!(
                    "{folder} cannot be opened with this account ({})",
                    reply.shown()
                )));
            }
        }
        if let Some(line) = gaps.unread.first() {
            return Err(DriverError::protocol(format!(
                "the list of files cannot be read: {line}"
            )));
        }
        let mut content = Vec::new();
        for item in &self.items {
            let is_it = |name: &str| name.eq_ignore_ascii_case(item.name);
            let file = found
                .iter()
                .find(|f| f.folder == item.folder && is_it(&f.entry.name));
            content.push(match file {
                None => None,
                Some(f) => match fetch(c, f, SCHNEIDER.most_bytes, false, &mut gaps).await? {
                    Some(bytes) => Some(bytes),
                    None => {
                        return Err(DriverError::Protected(format!(
                            "{} cannot be read, so it could not be put back",
                            item.path()
                        )));
                    }
                },
            });
        }
        Ok(content)
    }
}

fn refused(item: &Item, reply: &Reply) -> DriverError {
    DriverError::Precondition(format!(
        "the device does not let this account change {} ({}); it needs the right ADD_REMOVE for FTP",
        item.path(),
        reply.shown()
    ))
}

fn stop<T>(why: impl Into<String>) -> DriverResult<T> {
    Err(DriverError::Precondition(why.into()))
}
