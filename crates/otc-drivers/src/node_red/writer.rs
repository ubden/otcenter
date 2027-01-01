//! Puts a saved program back into one runtime.
//!
//! Whoever may deploy a program can run any command on that computer. So this needs a
//! [`MaintenancePermit`], always names the revision it replaces, has no "force", and
//! believes the runtime only after reading everything back.

use std::{fmt::Display, sync::Mutex, time::Duration};

use async_trait::async_trait;
use otc_core::{
    Capture, DriverError, DriverResult, Endpoint, MaintenancePermit, Progress, Text, Writer,
};

use super::{
    DRIVER_ID,
    answer::{FlowState, Revision, Run},
    permit::{Body, Node, Request, Rights},
    program::{self, ModuleList, missing_types, remove_secrets},
    session::{Access, Link},
    text::some_of,
};

/// Time for the new program to start, before it is checked.
const SETTLE: Duration = Duration::from_secs(3);
const STEPS: u32 = 4;

pub struct NodeRedWriter {
    saved_rev: String,
    settle: Duration,
    /// What is left to a person after the program was written.
    left: Mutex<Option<Text>>,
}

impl NodeRedWriter {
    /// `saved_rev` is the fingerprint of the program that was backed up right before this
    /// restore. If another one runs by now, somebody would lose work, and nothing is
    /// written.
    pub fn new(saved_rev: impl Into<String>) -> Self {
        Self {
            saved_rev: saved_rev.into(),
            settle: SETTLE,
            left: Mutex::default(),
        }
    }

    pub fn with_settle_time(self, settle: Duration) -> Self {
        Self { settle, ..self }
    }

    async fn replace(
        &self,
        access: &Access<'_>,
        flows: Vec<Node>,
        capture: &Capture,
        rights: Rights<'_>,
        progress: &Progress,
    ) -> DriverResult<()> {
        if access.about.project.is_some() {
            return stop("a project of Node-RED is active; use its own history instead");
        }
        progress.step(1, STEPS, "/nodes");
        let nodes = access.node_sets().await;
        let missing = missing_types(&flows, &nodes.map_err(DriverError::untouched)?);
        if !missing.is_empty() {
            let modules = saved_modules(capture);
            let name = |kind| match &modules {
                Some(modules) => modules.name_source(kind),
                None => kind,
            };
            let missing: Vec<String> = missing.into_iter().map(name).collect();
            return stop(format!(
                "nothing was written, these node types are not installed: {}",
                some_of(&missing).en
            ));
        }
        let now = access.loaded_program().await;
        let now = now.map_err(DriverError::untouched)?;
        if self.saved_rev.is_empty() || now.rev != self.saved_rev {
            return stop(
                "nothing was written, the program on the runtime is not the one that was backed \
                 up; back it up again",
            );
        }

        progress.step(2, STEPS, "/flows");
        let body = Body::Flows {
            rev: self.saved_rev.clone(),
            flows,
        };
        let answer = access.send(rights, Request::post("/flows", body)).await;
        let answer = answer.map_err(|e| match e {
            DriverError::Blocked(_) => e,
            e => unclear(e),
        })?;
        let new: Revision = match answer.status {
            200 => answer.json().map_err(unclear)?,
            401 | 403 => {
                return Err(DriverError::Protected(
                    "nothing was written, the account may not change the program".into(),
                ));
            }
            409 => return stop("nothing was written, somebody else has deployed in the meantime"),
            413 => {
                return stop(
                    "nothing was written, the program is larger than the runtime accepts; raise \
                     apiMaxLength in settings.js",
                );
            }
            // Node-RED stores the passwords before the program, and either can fail.
            status => return Err(unclear(format!("status {status}"))),
        };

        progress.step(3, STEPS, "/flows/state");
        tokio::time::sleep(self.settle).await;
        let left = self.read_back(access, &new.rev).await.map_err(|e| {
            DriverError::Protocol(format!("the program was written, but {}", reason(e)))
        })?;
        *self.left.lock().unwrap() = left;
        Ok(())
    }

    /// Status 200 only means that the program was stored. An error says that another program is
    /// there or that nobody can tell; what keeps the right one from running is for a person.
    async fn read_back(&self, access: &Access<'_>, rev: &str) -> DriverResult<Option<Text>> {
        let now = access.loaded_program().await?;
        if now.rev != rev {
            return stop("another one is there now; somebody else has deployed as well");
        }
        // From here on the right program is known to be there.
        let left = self.what_keeps_it(access, &now.flows).await;
        Ok(left.unwrap_or_else(|_| {
            Some(Text::new(
                "Program cihazda. Çalışıp çalışmadığı sorulamadı, düzenleyicisinde bakın.",
                "The program is in the device. Whether it runs could not be asked; look at its editor.",
            ))
        }))
    }

    /// Why the program does not run although it is there.
    async fn what_keeps_it(
        &self,
        access: &Access<'_>,
        flows: &[Node],
    ) -> DriverResult<Option<Text>> {
        let missing = missing_types(flows, &access.node_sets().await?);
        if !missing.is_empty() {
            let names = some_of(&missing);
            return Ok(Some(Text::new(
                format!(
                    "Program cihazda ama çalışmıyor; şu düğüm türleri eksik: {}",
                    names.tr
                ),
                format!(
                    "The program is in the device but does not run; these node types are missing: {}",
                    names.en
                ),
            )));
        }
        let state = access.get("/flows/state").await?;
        if state.is_unknown() {
            return Ok(Some(Text::new(
                "Bu Node-RED 3'ten eski ve programın çalışıp çalışmadığını söylemiyor. Düzenleyicisinde bakın.",
                "This Node-RED is older than 3 and does not tell whether the program runs. Look at its editor.",
            )));
        }
        Ok(match state.expect::<FlowState>("/flows/state")?.state {
            Run::Start => None,
            Run::Stop => Some(Text::new(
                "Program cihazda ama çalışmıyor, akışlar durdurulmuş. Makine güvenliyken düzenleyiciden başlatın.",
                "The program is in the device but does not run, the flows are stopped. Start them in the editor while the machine is safe.",
            )),
            Run::Safe => Some(Text::new(
                "Program cihazda ama çalışmıyor, Node-RED güvenli kipte. Makine güvenliyken düzenleyiciden yeniden dağıtın.",
                "The program is in the device but does not run, Node-RED is in safe mode. Deploy it again in the editor while the machine is safe.",
            )),
        })
    }
}

#[async_trait]
impl Writer for NodeRedWriter {
    fn driver_id(&self) -> &'static str {
        DRIVER_ID
    }

    fn takes(&self) -> &'static str {
        program::FLOWS
    }

    fn warnings(&self) -> Vec<Text> {
        vec![
            Text::new(
                "Bütün akışlar değiştirilir ve yeniden başlar. Bağlı çıkışlar hemen değişebilir.",
                "All flows are replaced and start again. Connected outputs can switch at once.",
            ),
            Text::new(
                "Sayaçlar, zamanlayıcılar ve bellekte tutulan değerler sıfırlanır.",
                "Counters, timers and values kept in memory start from zero.",
            ),
            Text::new(
                "Yedekten sonra silinmiş düğümlerin parolaları geri gelmez, yeniden yazılmalıdır.",
                "Passwords of nodes that were deleted since the backup do not come back and have to be typed in again.",
            ),
            Text::new(
                "Akışlar bu bilgisayarda komut çalıştırabilir. Yalnızca kaynağını bildiğiniz bir yedeği yükleyin.",
                "Flows can run commands on this computer. Only load a backup whose origin you know.",
            ),
        ]
    }

    fn afterwards(&self) -> Option<Text> {
        self.left.lock().unwrap().clone()
    }

    async fn restore(
        &self,
        ep: &Endpoint,
        capture: &Capture,
        permit: &MaintenancePermit,
        progress: &Progress,
    ) -> DriverResult<()> {
        let flows = saved_flows(capture)?;
        let rights = Rights::Restore(permit);
        progress.step(0, STEPS, "Node-RED");
        let link = Link::open(ep).await.map_err(DriverError::untouched)?;
        let access = link.enter(ep, rights).await;
        let access = access.map_err(DriverError::untouched)?;
        let result = self.replace(&access, flows, capture, rights, progress);
        let result = result.await;
        // Nobody else knows this token, so a failure here changes nothing for the restore.
        let _ = access.leave().await;
        if result.is_ok() {
            progress.step(STEPS, STEPS, "Node-RED");
        }
        result
    }
}

fn stop<T>(reason: impl Into<String>) -> DriverResult<T> {
    Err(DriverError::Precondition(reason.into()))
}

fn unclear(why: impl Display) -> DriverError {
    DriverError::Protocol(format!(
        "it is not known whether the program was written ({why}); look at the runtime before \
         you do anything else"
    ))
}

fn reason(error: DriverError) -> String {
    match error {
        DriverError::Precondition(reason) => reason,
        other => format!("it could not be checked: {other}"),
    }
}

fn saved_flows(capture: &Capture) -> DriverResult<Vec<Node>> {
    let file = capture.artifacts.iter().find(|a| a.path == program::FLOWS);
    let flows = file.and_then(|f| serde_json::from_slice::<Vec<Node>>(&f.bytes).ok());
    match flows {
        Some(mut flows) if !flows.is_empty() => {
            remove_secrets(&mut flows);
            Ok(flows)
        }
        _ => stop("the backup contains no readable flows"),
    }
}

fn saved_modules(capture: &Capture) -> Option<ModuleList> {
    let file = capture
        .artifacts
        .iter()
        .find(|a| a.path == program::MODULES)?;
    serde_json::from_slice(&file.bytes).ok()
}
