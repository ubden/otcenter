//! Rockwell controllers over EtherNet/IP: Logix, Micro800, SLC 500, MicroLogix, PLC-5.
//! Devices of other makers are only identified.
//!
//! Reads identification, operating state and a value that moves with the program. No
//! connection is opened in the controller, and no part of a program is read, because
//! none of these families offers that openly. Sources: `docs/protokol/ethernet-ip.md`.

mod change;
mod device;
mod health;
mod permit;
mod plc5;
mod refusal;
mod slc;
mod wire;

use std::collections::BTreeMap;

use async_trait::async_trait;
use otc_core::*;

pub use change::Change;
pub use device::{CipIdentity, Family};
pub use wire::{CipReply, EnipClient, PORT, introduced, who_is_there};

pub struct EnipDriver;

/// The plant copies the value into a tag or word of its own; 0 means that it does not
/// do so yet.
fn filled(value: String, is_zero: bool) -> DriverResult<String> {
    if is_zero {
        return Err(DriverError::Precondition(
            "the change value is still 0: the program does not fill it".into(),
        ));
    }
    Ok(value)
}

fn hint(method: &str, value: String) -> Fingerprint {
    Fingerprint {
        method: method.into(),
        value,
        confidence: Confidence::Hint,
        parts: BTreeMap::new(),
    }
}

/// Makes sure that the slot holds a controller before anything but its identity is read.
async fn logix_controller(c: &mut EnipClient) -> DriverResult<CipIdentity> {
    let module = c.identity().await?;
    if module.is_logix_controller() {
        return Ok(module);
    }
    Err(DriverError::Precondition(format!(
        "slot {} holds {}, which is not a Logix controller",
        c.slot(),
        module.name.as_deref().unwrap_or("a module without a name")
    )))
}

async fn identify(c: &mut EnipClient, port: &CipIdentity) -> DriverResult<Identity> {
    match port.family() {
        Family::Logix => {
            c.register().await?;
            let mut id = c.identity().await?.identity();
            id.extra.insert("slot".into(), c.slot().to_string());
            if let Some(name) = port.name.clone().filter(|n| Some(n) != id.model.as_ref()) {
                id.extra.insert("network_module".into(), name);
            }
            Ok(id)
        }
        Family::Slc => {
            c.register().await?;
            let mut id = port.identity();
            // Behind a 1761-NET-ENI the processor is not the one that ListIdentity names.
            let answer = c.diagnosis().await;
            match answer.and_then(|d| slc::Diagnosis::parse(&d)) {
                Ok(diagnosis) => id
                    .extra
                    .extend(diagnosis.processor.map(|name| ("processor".into(), name))),
                // The device itself is known all the same.
                Err(DriverError::Unsupported(_)) => {}
                Err(e) => return Err(e),
            }
            Ok(id)
        }
        Family::Micro800 | Family::Plc5 | Family::Other => Ok(port.identity()),
    }
}

async fn health(c: &mut EnipClient, port: &CipIdentity) -> DriverResult<HealthReport> {
    let family = port.family();
    if family != Family::Other {
        c.register().await?;
    }
    let mut metrics = Vec::new();
    let (mode, findings, open) = match family {
        // The answer to ListIdentity already holds the status word.
        Family::Other => (RunMode::Unknown, health::faults(port.status), vec![]),
        Family::Logix => health::logix(logix_controller(c).await?.status),
        Family::Micro800 => {
            let status = c.identity().await?.status;
            let state = match c.state().await {
                Ok(state) => Some(state),
                Err(DriverError::Unsupported(_)) => None,
                Err(e) => return Err(e),
            };
            health::micro800(state, status)
        }
        Family::Slc => {
            let diagnosis = slc::Diagnosis::parse(&c.diagnosis().await?)?;
            let (mode, mut found) = slc::status(&c.slc_status().await?);
            found.extend(diagnosis.findings);
            let open = (!diagnosis.tells_directory).then(|| slc::BAD_DIRECTORY.into());
            (mode, found, open.into_iter().collect())
        }
        Family::Plc5 => {
            let diagnosis = plc5::Diagnosis::parse(&c.diagnosis().await?)?;
            let (mut found, mut open) = (Vec::new(), Vec::new());
            match diagnosis.edited {
                Some(_) => (found, metrics) = plc5::status(&c.plc5_status(0, 15).await?),
                None => open.extend(plc5::unread()),
            }
            if diagnosis.major_fault {
                // S:11 names the fault better, but it is the same one.
                match found.iter().any(|d| d.severity == Severity::Fault) {
                    true => open.push(plc5::UNNAMED_FAULT.into()),
                    false => found.push(plc5::unnamed_fault()),
                }
            }
            found.extend(diagnosis.findings);
            (diagnosis.mode, found, open)
        }
    };
    let mut report = HealthReport::assess(mode, findings, metrics).unjudged(open);
    if family == Family::Other && report.diagnostics.is_empty() {
        report.condition = Condition::Reachable;
    }
    Ok(report)
}

async fn fingerprint(c: &mut EnipClient, port: &CipIdentity) -> DriverResult<Fingerprint> {
    let family = port.family();
    let fits = match c.change() {
        None => true,
        Some(Change::Tag(_)) => family == Family::Logix,
        Some(Change::Word { .. }) => family == Family::Slc,
    };
    if !fits && matches!(family, Family::Logix | Family::Slc | Family::Plc5) {
        return Err(DriverError::Precondition(
            "option change_value does not fit this controller".into(),
        ));
    }
    match family {
        Family::Logix => {
            c.register().await?;
            logix_controller(c).await?;
            let tags = c.tag_changes().await?;
            let mut print = hint("logix-tag-changes", tags.clone());
            // The tag list misses changes of the logic alone. The AuditValue of the
            // controller sees them, but also counts mode changes and faults.
            if let Some(Change::Tag(name)) = c.change() {
                let [low, high] = c.tag(&name).await?;
                let audit = filled(format!("{high:08X}{low:08X}"), (low, high) == (0, 0))?;
                print = hint("logix-audit-value", format!("{tags}|{audit}"));
                print.parts = [("audit".into(), audit), ("tags".into(), tags)].into();
            }
            Ok(print)
        }
        Family::Slc => {
            c.register().await?;
            let diagnosis = slc::Diagnosis::parse(&c.diagnosis().await?)?;
            if let Some(Change::Word { file, element }) = c.change() {
                let sum = c.integer(file, element).await?;
                return Ok(Fingerprint {
                    confidence: Confidence::Exact,
                    ..hint("slc-rpc", filled(format!("{sum:04X}"), sum == 0)?)
                });
            }
            let id = diagnosis.program_id.ok_or_else(|| {
                DriverError::Unsupported("the processor gives no program ID".into())
            })?;
            Ok(hint("slc-program-id", format!("{id:04X}")))
        }
        Family::Plc5 => {
            c.register().await?;
            let Some(edited) = plc5::Diagnosis::parse(&c.diagnosis().await?)?.edited else {
                return Err(DriverError::Unsupported(
                    "only Enhanced and Ethernet PLC-5 processors keep a program checksum".into(),
                ));
            };
            if !plc5::has_checksum(&c.plc5_status(0, 15).await?) {
                return Err(DriverError::Precondition(
                    "the processor has not worked out its program checksum yet".into(),
                ));
            }
            let sum = c.plc5_status(57, 1).await?;
            let sum: String = sum.iter().map(|w| format!("{w:04X}")).collect();
            let mut print = hint("plc5-checksum", format!("{sum}|{edited}"));
            print.parts = [("edited".into(), edited), ("program".into(), sum)].into();
            Ok(print)
        }
        Family::Micro800 => Err(DriverError::Unsupported(
            "a Micro800 gives no value that shows a changed program".into(),
        )),
        Family::Other => Err(DriverError::Unsupported(
            "devices that are not recognised are only identified".into(),
        )),
    }
}

#[async_trait]
impl Driver for EnipDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, tr: &str, en: &str| Capability {
            function,
            access: Access::Automatic,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note: Text::new(tr, en),
        };
        DriverInfo {
            id: "cip".into(),
            name: "Rockwell EtherNet/IP (CIP, PCCC)".into(),
            transport: Transport::Tcp,
            default_port: wire::PORT,
            options: vec![
                OptionSpec {
                    key: "slot".into(),
                    label: Text::new("Yuva", "Slot"),
                    default: "0".into(),
                    help: Text::new(
                        "CompactLogix'te 0. ControlLogix'te denetleyicinin takılı olduğu yuva. Diğer ailelerde kullanılmaz.",
                        "0 on CompactLogix. On ControlLogix, the slot that holds the controller. Not used by the other families.",
                    ),
                    ..Default::default()
                },
                OptionSpec {
                    key: "change_value".into(),
                    label: Text::new("Değişiklik izi adresi", "Address of the change value"),
                    help: Text::new(
                        "İsteğe bağlı. Logix: AuditValue'nun kopyalandığı DINT[2] etiketi, örneğin OTC_Audit. SLC 500 ve MicroLogix: RPC komutunun (PROC-MEM) sonucu yazdığı adres, örneğin N7:0.",
                        "Optional. Logix: the DINT[2] tag that receives a copy of AuditValue, such as OTC_Audit. SLC 500 and MicroLogix: the address where the instruction RPC (PROC-MEM) puts its result, such as N7:0.",
                    ),
                    ..Default::default()
                },
            ],
            needs_credentials: false,
            // Inputs and outputs and the program are left out: a function that is listed
            // counts as available.
            capabilities: vec![
                cap(
                    Function::Identify,
                    "Başka markaların EtherNet/IP cihazları da tanınır.",
                    "EtherNet/IP devices of other makers are recognised as well.",
                ),
                cap(
                    Function::Health,
                    "Logix ana hatanın kodunu vermez. Micro800'de RUN/PROGRAM bilgisi yalnızca bir Micro850'de görülmüştür. SLC 5/05 ve MicroLogix'in bağlantısız sorulara yanıt verdiği henüz gerçek cihazda görülmedi; 1400 dışındaki MicroLogix'lerin durum bitleri de üretici belgesinden doğrulanmadı. Panellerde ve başka cihazlarda yalnızca hata bildirilir.",
                    "Logix does not give the code of a major fault. On Micro800, RUN/PROGRAM has only been seen on one Micro850. That SLC 5/05 and MicroLogix answer questions without a connection has not been seen on a real device yet; for MicroLogix other than the 1400 the status bits are not confirmed by a manufacturer document either. For panels and other devices only faults are reported.",
                ),
                cap(
                    Function::Fingerprint,
                    "Logix'te etiket ve veri tipi değişiklikleri görülür; yalnızca mantıktaki değişiklik için AuditValue etiketi gerekir. SLC 500 ve MicroLogix'te kesin sonuç için programda RPC komutu gerekir, yoksa program kimliği izlenir. PLC-5'te program sağlama toplamı okunur; gerçek cihazda doğrulanana dek ipucu sayılır. Micro800'de ve panellerde yoktur.",
                    "On Logix, changes of tags and data types are seen; a change of the logic alone needs the AuditValue tag. On SLC 500 and MicroLogix a certain result needs the instruction RPC in the program, otherwise the program ID is watched. On PLC-5 the program checksum is read; it counts as a hint until confirmed on a real device. Not available on Micro800 and panels.",
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let (mut c, port) = EnipClient::connect(ep).await?;
        let result = identify(&mut c, &port).await;
        c.finish(result).await
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let (mut c, port) = EnipClient::connect(ep).await?;
        let result = health(&mut c, &port).await;
        c.finish(result).await
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let (mut c, port) = EnipClient::connect(ep).await?;
        let result = fingerprint(&mut c, &port).await;
        c.finish(result).await
    }

    /// Answered without asking the device, because it is the same for every family.
    async fn read_io(&self, _: &Endpoint, _: &[IoRange]) -> DriverResult<IoReport> {
        Err(DriverError::Unsupported(
            "live inputs and outputs: Logix and Micro800 keep them in tags that the project names, and for the older controllers the file type is not certain; a wrong one can stop a MicroLogix"
                .into(),
        ))
    }

    async fn capture(&self, _: &Endpoint, _: &Progress) -> DriverResult<Capture> {
        Err(DriverError::Unsupported(
            "the program of these controllers can only be read with the software of Rockwell"
                .into(),
        ))
    }
}
