//! Schneider Modicon M340 and M580 over UMAS, which travels inside Modbus TCP.
//!
//! The manufacturer does not publish UMAS. Four requests are used, all of them seen in a
//! recording of a real M340; everything else stays away from the wire because it writes,
//! reserves the PLC or can stop an M580. Sources: `docs/protokol/umas.md`.

mod cpu;
mod permit;
mod wire;

use std::collections::BTreeMap;

use async_trait::async_trait;
use otc_core::*;

pub use wire::UmasClient;

use cpu::{Cpu, Project, Status, memory_card};
use permit::{CARD_INFO, PLC_IDENT, PLC_STATUS, PROJECT_INFO};

pub struct UmasDriver;

#[async_trait]
impl Driver for UmasDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, evidence, tr: &str, en: &str| Capability {
            function,
            access: Access::Automatic,
            evidence,
            requires_stop: Some(false),
            note: Text::new(tr, en),
        };
        DriverInfo {
            id: "umas".into(),
            name: "Schneider Modicon (UMAS)".into(),
            transport: Transport::Tcp,
            default_port: wire::PORT,
            options: vec![],
            needs_credentials: false,
            // Inputs and outputs and the program are left out: a function that is listed
            // counts as available. The first two also serve the M580, for which there is
            // no recording that a simulator could be held against.
            capabilities: vec![
                cap(
                    Function::Identify,
                    Evidence::Documented,
                    "M340'ta model, sürüm, proje adı ve hafıza kartı okunur. M580 ve Premium'un yanıtı doğrulanmadığı için çözülmez, olduğu gibi saklanır. Seri numarası okunamaz.",
                    "Reads model, version, project name and memory card of an M340. The answer of an M580 or Premium is kept as it is and not interpreted, because its layout is not confirmed. The serial number cannot be read.",
                ),
                cap(
                    Function::Health,
                    Evidence::Documented,
                    "Yalnızca PLC'nin yanıt verip vermediği görülür. RUN/STOP bilgisinin yeri doğrulanmadı; hata listesi ve pil durumu okunamaz.",
                    "Only shows whether the PLC answers. The place of RUN/STOP is not confirmed; errors and battery cannot be read.",
                ),
                cap(
                    Function::Fingerprint,
                    Evidence::Simulated,
                    "Yalnızca M340. Durum blokları ile projenin adı, sürümü ve tarihi karşılaştırılır. Değişmemeleri programın aynı kaldığını kanıtlamaz.",
                    "M340 only. Compares status blocks and the name, version and date of the project. If they stay the same, that does not prove that the program did.",
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let mut c = UmasClient::connect(ep).await?;
        let mut id = match Cpu::parse(c.request(PLC_IDENT).await??)? {
            Cpu::M340(ident) => ident.identity(),
            Cpu::Other(raw) => {
                return Ok(Identity {
                    vendor: Some("Schneider Electric".into()),
                    extra: [("umas_02".into(), wire::hex(&raw))].into(),
                    ..Identity::default()
                });
            }
        };
        // The identity stands without the rest; a refusal is noted and not worked around.
        let project = c.request(PROJECT_INFO).await?;
        let status = c.request(PLC_STATUS).await?;
        let card = c.request(CARD_INFO).await?;
        let mut extra = |key: &str, value: String| id.extra.insert(key.into(), value);
        match project.and_then(|body| Project::parse(&body)) {
            Ok(p) => {
                id.name = Some(p.name).filter(|n| !n.is_empty());
                extra("project_version", p.version);
            }
            Err(e) => {
                extra("umas_03", e.to_string());
            }
        }
        match status.and_then(|body| Status::parse(&body)) {
            Ok(s) => {
                if let Some(running) = s.unverified_running {
                    let state = if running { "running" } else { "stopped" };
                    extra("unverified_state", state.into());
                }
            }
            Err(e) => {
                extra("umas_04", e.to_string());
            }
        }
        if let Some(card) = card.ok().and_then(|body| memory_card(&body)) {
            extra("memory_card", card);
        }
        Ok(id)
    }

    /// Any answer with data proves that the PLC is there. More is not known for certain.
    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        UmasClient::connect(ep).await?.request(PLC_STATUS).await??;
        Ok(HealthReport {
            condition: Condition::Reachable,
            ..HealthReport::default()
        })
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let mut c = UmasClient::connect(ep).await?;
        let Cpu::M340(_) = Cpu::parse(c.request(PLC_IDENT).await??)? else {
            return Err(DriverError::Unsupported(
                "online change detection: the layout of these answers is only known for the M340"
                    .into(),
            ));
        };
        let blocks = Status::parse(&c.request(PLC_STATUS).await??)?.blocks;
        let project = Project::parse(&c.request(PROJECT_INFO).await??)?;
        let [_, _, _, third, fourth, ..] = &blocks[..] else {
            return Err(DriverError::Unsupported(format!(
                "online change detection: the PLC gives only {} status blocks",
                blocks.len()
            )));
        };
        let [first_stamp, stamp] = project.stamps;
        // Nobody knows whether the other blocks keep still while the program runs, so
        // they are shown but do not count.
        let joined = [third, fourth, &stamp, &project.version, &project.name].map(String::as_str);
        let value = sha256_hex(joined.join("\n").as_bytes());
        let mut parts: BTreeMap<_, _> = (0..)
            .zip(blocks)
            .map(|(i, block)| (format!("block{i}"), block))
            .collect();
        parts.extend([
            ("project_name".into(), project.name),
            ("project_version".into(), project.version),
            ("project_stamp1".into(), first_stamp),
            ("project_stamp2".into(), stamp),
        ]);
        Ok(Fingerprint {
            method: "umas-status-blocks+project-info".into(),
            value,
            confidence: Confidence::Hint,
            parts,
        })
    }

    /// Answered without asking the PLC, because it is the same for every model.
    async fn read_io(&self, _: &Endpoint, _: &[IoRange]) -> DriverResult<IoReport> {
        Err(DriverError::Unsupported(
            "live inputs and outputs: the UMAS functions that read memory can stop an M580, so they are never sent"
                .into(),
        ))
    }

    async fn capture(&self, _: &Endpoint, _: &Progress) -> DriverResult<Capture> {
        Err(DriverError::Unsupported(
            "reading the program would reserve the PLC and shut the engineer out; save the project with Control Expert instead"
                .into(),
        ))
    }
}
