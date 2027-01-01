//! S7-1500 and S7-1200 G2 over the Web API of their web server. Everything here only looks,
//! except for the [`SiemensWebWriter`] that puts a backup back;
//! see `docs/protokol/siemens-webapi.md`. The first S7-1200 (from V4.5) and an S7-1500 V2.8
//! only show that they are there: their Web API tells neither type nor state.

mod answer;
mod backup;
mod client;
mod health;
mod identity;
mod permit;
mod restore;
mod session;
mod settings;

use async_trait::async_trait;
use otc_core::{
    Access, Capability, Capture, Driver, DriverError, DriverInfo, DriverResult, Endpoint, Evidence,
    Fingerprint, Function, Greeting, HealthReport, Identity, IoRange, IoReport, Progress, Text,
    Transport,
};
use tokio::sync::oneshot;

pub use permit::{Call, Content, Request};
pub use restore::SiemensWebWriter;

pub const DRIVER_ID: &str = "siemens-web";

use self::{
    client::{Client, presented},
    permit::Errand,
    session::Cpu,
    settings::{Settings, Terms},
};
use crate::net::to_the_end;

pub struct SiemensWebDriver;

/// Sends one request the way the driver does while it watches, and returns the status.
/// Everything outside the allow-list is `Blocked` before a connection is made.
pub async fn send(ep: &Endpoint, request: Request) -> DriverResult<u16> {
    let mut client = Client::new(&Settings::of(ep)?, ep)?;
    let answer = client.send(Errand::Watch, &request, "", ep.timeout).await?;
    Ok(answer.status().as_u16())
}

#[async_trait]
impl Driver for SiemensWebDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, access, requires_stop, tr: &str, en: &str| Capability {
            function,
            access,
            evidence: Evidence::Simulated,
            requires_stop: Some(requires_stop),
            note: Text::new(tr, en),
        };
        DriverInfo {
            id: DRIVER_ID.into(),
            name: "Siemens Web API".into(),
            transport: Transport::Tcp,
            default_port: settings::PORT,
            options: settings::option_specs(),
            needs_credentials: true,
            capabilities: vec![
                cap(
                    Function::Identify,
                    Access::Automatic,
                    false,
                    "Tip V4.0'dan, seri numarası ve yazılım sürümü V4.1'den itibaren okunur. Eski sürümler ve ilk nesil S7-1200 kimlik bilgisi vermez.",
                    "Type from V4.0 on, serial number and firmware from V4.1 on. Older versions and the first S7-1200 generation give no identification.",
                ),
                cap(
                    Function::Health,
                    Access::Automatic,
                    false,
                    "CPU'da web sunucusu açık olmalı ve hesabın read_diagnostics yetkisi bulunmalı. S7-1500'de V2.9'dan itibaren; alarmlar V3.1'den itibaren. S7-1200'ün ilk neslinde yalnızca erişilebilirlik görülür.",
                    "Needs the web server switched on in the CPU and an account with the right read_diagnostics. S7-1500 from V2.9 on, alarms from V3.1 on. The first S7-1200 generation only shows that it is reachable.",
                ),
                cap(
                    Function::Fingerprint,
                    Access::Automatic,
                    false,
                    "Program bloklarının ve metin listelerinin TIA Portal'daki sağlaması, V4.2'den itibaren. F-CPU'da güvenlik programının imzası da okunur. Donanım yapılandırmasındaki değişiklik görünmez.",
                    "Checksums of blocks and text lists as in TIA Portal, from V4.2 on, and on F-CPUs the signature of the safety program. Changes of the hardware configuration are not seen.",
                ),
                // By a schedule only once a person has allowed it in RUN, because a CPU in STOP
                // cannot go to RUN while the backup is being made.
                cap(
                    Function::Image,
                    Access::Automatic,
                    true,
                    "CPU'nun tam yedeği; düzenlenebilir proje değildir. backup_plc yetkisi ister. CPU'yu STOP'a siz alırsınız; yedek sürerken RUN'a geçemez. S7-1500 V4.2'den itibaren, bağlantı ayarlarında izin verirseniz çalışırken ve takvimle de alınır. S7-1500 V3.0, S7-1200 G2 V4.1 ve sonrası; R/H sistemleri desteklenmez.",
                    "Complete backup of the CPU, not an editable project. Needs the right backup_plc. You put the CPU into STOP yourself; it cannot go to RUN during the backup. An S7-1500 from V4.2 on is also backed up while it runs, by the schedule too, if you allow it in the connection settings. S7-1500 from V3.0, S7-1200 G2 from V4.1; no R/H systems.",
                ),
                cap(
                    Function::Restore,
                    Access::Automatic,
                    true,
                    "Tam yedek CPU'ya geri yazılır. restore_plc yetkisi ister ve CPU'yu STOP'a siz alırsınız. Hafıza kartı silinir, CPU iki kez yeniden başlar. V4.2'den itibaren sonuç program sağlamalarıyla doğrulanır. F-CPU ve R/H sistemlerine yazılmaz.",
                    "Writes the complete backup back into the CPU. Needs the right restore_plc, and you put the CPU into STOP yourself. The memory card is erased and the CPU starts again twice. From V4.2 on, the checksums of the program prove the result. Never on F-CPUs and R/H systems.",
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let ep = ep.clone();
        to_the_end(async move {
            let mut cpu = Cpu::reach(&ep).await?;
            let identity = identity::read(&mut cpu).await;
            cpu.leave().await;
            identity
        })
        .await
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let ep = ep.clone();
        to_the_end(async move {
            let mut cpu = match session::rested(&ep) {
                Some(cpu) => cpu,
                None => Cpu::reach(&ep).await?,
            };
            let mut report = health::read(&mut cpu).await;
            // Since the last look it may have become another CPU, one without a program for
            // example, that offers other methods.
            if cpu.is_from_before() && report.as_ref().is_err_and(|e| !e.is_transient()) {
                cpu.leave().await;
                cpu = Cpu::reach(&ep).await?;
                report = health::read(&mut cpu).await;
            }
            match report {
                Ok(_) => cpu.rest().await,
                Err(_) => cpu.leave().await,
            }
            report
        })
        .await
    }

    /// What the Web API offers needs no account, and only a CPU of Siemens offers it. Its
    /// certificate is not known at this point. That is no risk, because nothing secret is sent,
    /// and before the first sign-in a person still has to confirm it.
    async fn greet(&self, ep: &Endpoint) -> DriverResult<Greeting> {
        let mut ep = Endpoint {
            credentials: None,
            ..ep.clone()
        };
        let cpu = match Cpu::reach(&ep).await {
            Err(e) => {
                let seen = presented(&e).ok_or(e)?;
                ep.options.insert("tls_sha256".into(), seen);
                Cpu::reach(&ep).await?
            }
            known => known?,
        };
        cpu.leave().await;
        Ok(Greeting {
            identity: Identity {
                vendor: Some("Siemens".into()),
                ..Identity::default()
            },
            ..Greeting::locked()
        })
    }

    async fn try_again(&self, ep: &Endpoint) {
        session::forget_refusal(ep);
    }

    /// Only up to V3.0 a session waits for the next look.
    async fn leave(&self, ep: &Endpoint) -> DriverResult<()> {
        let Some(cpu) = session::rested(ep) else {
            return Ok(());
        };
        to_the_end(async move {
            cpu.leave().await;
            Ok(())
        })
        .await
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let ep = ep.clone();
        to_the_end(async move {
            let mut cpu = Cpu::reach(&ep).await?;
            let fingerprint = identity::fingerprint(&mut cpu).await;
            cpu.leave().await;
            fingerprint
        })
        .await
    }

    async fn read_io(&self, _: &Endpoint, _: &[IoRange]) -> DriverResult<IoReport> {
        Err(DriverError::Unsupported(
            "the Web API reads tags by their names in the project and not by addresses such as \
             I0.0. The driver s7 reads inputs and outputs if the CPU permits PUT/GET"
                .into(),
        ))
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        let (ep, progress) = (ep.clone(), progress.clone());
        // Dropped together with this call.
        let (_caller, mut waits) = oneshot::channel::<()>();
        to_the_end(async move {
            let mut cpu = Cpu::reach(&ep).await?;
            let terms = Terms::of(&ep);
            let capture = backup::read(&mut cpu, terms, &progress, &mut waits).await;
            cpu.leave().await;
            capture
        })
        .await
    }
}
