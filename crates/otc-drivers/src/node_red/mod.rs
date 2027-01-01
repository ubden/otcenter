//! Node-RED runtimes over their admin API. Everything here only reads.
//!
//! What the API answers was read in the documentation and in the source of 5.0.12, 4.1.17
//! and 2.2.2; see `docs/arastirma/iot-node-red.md`. The live connection (`/comms`) is not
//! used: a wrong message there ends older runtimes together with their program.

mod answer;
mod client;
mod health;
mod permit;
mod program;
mod session;
mod settings;
mod suspect;
mod text;
pub mod writer;

use async_trait::async_trait;
use otc_core::{
    Access, Artifact, ArtifactClass, Capability, Capture, Confidence, Driver, DriverError,
    DriverInfo, DriverResult, Endpoint, Evidence, Fingerprint, Function, HealthReport, Identity,
    Progress, Text, Transport,
};
use serde::Serialize;

use self::{
    answer::{About, Diagnostics, NodeSet},
    client::Client,
    permit::Rights,
    program::{ModuleList, remove_secrets},
    session::Link,
    settings::Settings,
    text::{cleaned, some_of},
};

pub use permit::{Body, Node, QUESTIONS, Request};
pub use session::sign_out;

pub const DRIVER_ID: &str = "node-red";

/// Sends one request the way the driver does and returns the status. Everything outside
/// the allow-list is `Blocked` before a connection is made.
pub async fn send(ep: &Endpoint, request: Request) -> DriverResult<u16> {
    let client = Client::new(&Settings::of(ep)?, ep)?;
    let answer = client.exchange(Rights::Read, request, None).await?;
    Ok(answer.status)
}

pub struct NodeRedDriver;

fn capability(function: Function, tr: &str, en: &str) -> Capability {
    Capability {
        function,
        access: Access::Automatic,
        evidence: Evidence::Simulated,
        requires_stop: Some(false),
        note: Text::new(tr, en),
    }
}

#[async_trait]
impl Driver for NodeRedDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: DRIVER_ID.into(),
            name: "Node-RED".into(),
            transport: Transport::Tcp,
            default_port: settings::PORT,
            options: settings::option_specs(),
            needs_credentials: true,
            capabilities: vec![
                capability(
                    Function::Identify,
                    "Sürüm, etkin proje ve işletim sistemi. Seri numarası yoktur.",
                    "Version, active project and operating system. There is no serial number.",
                ),
                capability(
                    Function::Health,
                    "Herkese açık düzenleyici parola olmadan da bulunur. Diğer denetimler için yalnızca okuma izni olan ayrı bir hesap kullanın.",
                    "An editor that is open to everybody is found without a password. For the other checks use a separate account that may only read.",
                ),
                capability(
                    Function::Fingerprint,
                    "Akışların sürüm değeri. Değişen bir parola bunu değiştirmez.",
                    "Revision of the flows. A changed password does not change it.",
                ),
                capability(
                    Function::ProgramRead,
                    "Akışlar ve modül listesi. Parolalar, settings.js ve saklanan değerler yoktur.",
                    "Flows and list of modules. Without passwords, settings.js and saved values.",
                ),
                capability(
                    Function::Restore,
                    "Akışların tamamı değiştirilir ve yeniden başlar. Yazabilen bir hesap ister; yazdıktan sonra yeniden okunup karşılaştırılır.",
                    "All flows are replaced and start again. Needs an account that may write; they are read again afterwards and compared.",
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let link = Link::open(ep).await?;
        let access = link.enter(ep, Rights::Read).await?;
        let mut identity = identity_of(&access.about);
        let answer = access.get("/diagnostics").await?;
        // Can be switched off, and the rest is still worth showing.
        if !answer.is_refused() && !answer.is_unknown() {
            let d: Diagnostics = answer.expect("/diagnostics")?;
            let system = [&d.os.system, &d.os.release, &d.os.arch];
            let system: Vec<&str> = system.into_iter().flatten().map(String::as_str).collect();
            for (key, value) in [("nodejs", d.nodejs.version), ("os", system.join(" "))] {
                if let Some(value) = cleaned(Some(&value), 100) {
                    identity.extra.insert(key.into(), value);
                }
            }
        }
        Ok(identity)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        health::report(ep).await
    }

    async fn try_again(&self, ep: &Endpoint) {
        // Settings that cannot be read were never used to sign in.
        let _ = session::forget_refusal(ep).await;
    }

    async fn leave(&self, ep: &Endpoint) -> DriverResult<()> {
        session::sign_out(ep).await
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let link = Link::open(ep).await?;
        let access = link.enter(ep, Rights::Read).await?;
        let rev = access.loaded_program().await?.rev;
        if rev.is_empty() || rev.len() > 256 || !rev.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(DriverError::protocol("the flows have no usable revision"));
        }
        Ok(Fingerprint {
            method: "Node-RED rev of the flows; a changed password does not change it".into(),
            value: rev,
            confidence: Confidence::Hint,
            parts: Default::default(),
        })
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        const STEPS: u32 = 3;
        progress.step(0, STEPS, "Node-RED");
        let link = Link::open(ep).await?;
        let access = link.enter(ep, Rights::Read).await?;
        progress.step(1, STEPS, program::FLOWS);
        let mut flows = access.loaded_program().await?.flows;
        remove_secrets(&mut flows);
        progress.step(2, STEPS, program::MODULES);
        let mut sets = access.node_sets().await?;
        let plugins = access.get("/plugins").await?;
        // There are none before 1.3.
        if !plugins.is_unknown() {
            sets.extend(plugins.expect::<Vec<NodeSet>>("/plugins")?);
        }

        let mut missing = vec![
            Text::new(
                "Parolalar ve anahtarlar: Node-RED bunları dışarı vermez.",
                "Passwords and keys: Node-RED does not hand them out.",
            ),
            Text::new(
                "settings.js, saklanan değerler (context) ve modüllerin dosyaları.",
                "settings.js, saved values (context) and the files of the modules.",
            ),
            Text::new(
                "API ile okundu: içerik aynıdır, ama diskteki flows.json dosyasının birebir kopyası değildir.",
                "Read by API: the content is the same, but it is no exact copy of the file flows.json on the disk.",
            ),
        ];
        let suspects = suspect::suspects(&flows);
        if !suspects.is_empty() {
            let names = some_of(&suspects);
            missing.push(Text::new(
                format!(
                    "Dikkat: şu düğümlerde açık yazılmış parola olabilir ve yedekte görünür: {}. Parolayı düğümün kendi parola alanına ya da bir ortam değişkenine taşıyın.",
                    names.tr
                ),
                format!(
                    "Caution: these nodes may contain a password in plain text, which the backup shows: {}. Move it to the password field of the node or to an environment variable.",
                    names.en
                ),
            ));
        }
        let artifacts = vec![
            artifact(program::FLOWS, ArtifactClass::SourceExport, &flows)?,
            artifact(
                program::MODULES,
                ArtifactClass::Configuration,
                &ModuleList::of(sets),
            )?,
        ];
        progress.step(STEPS, STEPS, "Node-RED");
        Ok(Capture {
            identity: identity_of(&access.about),
            included: artifacts.iter().map(|a| a.class).collect(),
            artifacts,
            missing,
            restorable: false,
        })
    }
}

fn identity_of(about: &About) -> Identity {
    let project = about.project.as_ref().and_then(|p| p.name.as_deref());
    Identity {
        model: Some("Node-RED".into()),
        firmware: cleaned(Some(&about.version), 40),
        name: cleaned(project, 100),
        ..Identity::default()
    }
}

fn artifact(path: &str, class: ArtifactClass, content: &impl Serialize) -> DriverResult<Artifact> {
    let mut bytes =
        serde_json::to_vec_pretty(content).map_err(|e| DriverError::Io(e.to_string()))?;
    bytes.push(b'\n');
    Ok(Artifact::new(path, class, bytes))
}
