//! LS ELECTRIC XGK, XGI, XGR and XGB over the dedicated protocol of their FEnet module.
//!
//! Reads the state of the CPU, its flags, and inputs and outputs. The protocol has no
//! documented way to read the program. Sources: `docs/protokol/ls-xgt.md`.

mod family;
mod image;
mod permit;
mod status;
mod wire;

use std::collections::BTreeMap;

use async_trait::async_trait;
use otc_core::*;

pub use status::{CpuInfo, Flags, Status};
pub use wire::{Answer, XgtClient};

use crate::net::Bytes;
use family::Family;
use image::Place;

pub struct XgtDriver;

/// Turns "this PLC does not have it" into `None` and keeps real failures.
fn optional<T>(r: DriverResult<T>) -> DriverResult<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(DriverError::Unsupported(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// No manual tells the addresses of the flags on XGI and XGR. They are taken to be those
/// of the XGK only if the mode and the CPU type found there agree with the status.
async fn flags_confirmed(c: &mut XgtClient, status: &Status) -> DriverResult<bool> {
    let Some(state) = optional(c.flags(0, 2).await?.data)? else {
        return Ok(false);
    };
    let bits = state.le32(0)? & 0xF;
    if bits == 0 || bits != status.flags.mode_bits() {
        return Ok(false);
    }
    let Some(cpu_type) = optional(c.flags(44, 1).await?.data)? else {
        return Ok(false);
    };
    Ok(status.cpu_type != 0 && cpu_type.le16(0)? == status.cpu_type)
}

/// A003 to A008 stand in the source of one untested program only.
fn xgk_model(cpu_type: u16) -> Result<&'static str, Option<&'static str>> {
    match cpu_type {
        0xA001 => Ok("XGK-CPUH"),
        0xA002 => Ok("XGK-CPUS"),
        0xA003 => Err(Some("XGK-CPUA")),
        0xA004 => Err(Some("XGK-CPUE")),
        0xA005 => Err(Some("XGK-CPUU")),
        0xA006 => Err(Some("XGK-CPUHN")),
        0xA007 => Err(Some("XGK-CPUSN")),
        0xA008 => Err(Some("XGK-CPUUN")),
        _ => Err(None),
    }
}

/// All that is certain when the flags cannot be trusted.
fn mode_only(cpu: CpuInfo) -> HealthReport {
    let gap = Diagnostic {
        severity: Severity::Info,
        code: format!("CPU info {:02X}", cpu.code),
        text: Text::new(
            "Yalnızca çalışma durumu okunabildi; arıza ve uyarı ayrıntıları bilinmiyor. PLC ailesi seçimini denetleyin.",
            "Only the operating mode could be read; details of faults and warnings are unknown. Check the chosen PLC family.",
        ),
    };
    let findings = cpu.finding().into_iter().chain([gap]).collect();
    HealthReport::assess(status::mode(cpu.mode_bits()), findings, vec![])
        .unjudged(status::unread_flags())
}

fn scan_metrics(data: &[u8]) -> DriverResult<Vec<Metric>> {
    [
        ("scan_time", 2, "Tarama süresi", "Scan time"),
        (
            "scan_time_min",
            1,
            "Tarama süresi, en kısa",
            "Scan time, shortest",
        ),
        (
            "scan_time_max",
            0,
            "Tarama süresi, en uzun",
            "Scan time, longest",
        ),
    ]
    .into_iter()
    .map(|(id, word, tr, en)| {
        Ok(Metric {
            id: id.into(),
            label: Text::new(tr, en),
            value: f64::from(data.le16(word * 2)?) / 10.0,
            unit: "ms".into(),
        })
    })
    .collect()
}

#[async_trait]
impl Driver for XgtDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, tr: &str, en: &str| Capability {
            function,
            access: Access::Automatic,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note: Text::new(tr, en),
        };
        DriverInfo {
            id: "xgt".into(),
            name: "LS ELECTRIC XGT (FEnet)".into(),
            transport: Transport::Tcp,
            default_port: wire::PORT,
            options: vec![OptionSpec {
                key: "family".into(),
                label: Text::new("PLC ailesi (zorunlu)", "PLC family (required)"),
                default: String::new(),
                help: Text::new(
                    "PLC, ailesini kesin olarak bildirmez. FEnet modülünde host table açıksa bu bilgisayarın IP adresini listeye ekleyin.",
                    "The PLC does not tell its family reliably. If the host table of the FEnet module is enabled, add the IP address of this computer to it.",
                ),
                ask: Ask::one_of([
                    ("", "Seçin", "Choose"),
                    ("xgk", "XGK", "XGK"),
                    ("xgi", "XGI", "XGI"),
                    ("xgr", "XGR", "XGR"),
                    ("xgb", "XGB (XBC, XBM)", "XGB (XBC, XBM)"),
                    ("xec", "XEC", "XEC"),
                ]),
                ..Default::default()
            }],
            needs_credentials: false,
            capabilities: vec![
                cap(
                    Function::Identify,
                    "Model yalnızca XGK-CPUH ve XGK-CPUS için kesindir; öbürlerinde CPU kodu gösterilir. Seri numarası okunamaz.",
                    "The model is certain only for XGK-CPUH and XGK-CPUS; for others the CPU code is shown. The serial number cannot be read.",
                ),
                cap(
                    Function::Health,
                    "XBC ve XBM pil durumunu bildirmez. PLC kendini seçilen aileden farklı tanıtıyorsa yalnızca çalışma durumu gösterilir.",
                    "XBC and XBM do not report their battery. If the PLC calls itself something else than the chosen family, only the operating mode is shown.",
                ),
                cap(
                    Function::Fingerprint,
                    "Sistem geçmişi sayacına bakılır. Sayaç program değişmeden de artabilir; ipucudur, kanıt değildir. XGI ve XGR'de sayacın yeri belgeli değildir; PLC'nin verdiği bilgiler birbirini tutmazsa kullanılmaz.",
                    "Looks at the counter of the system history. It can move without a change of the program: a hint, not proof. On XGI and XGR the place of the counter is not documented; it is not used if the data of the PLC is inconsistent.",
                ),
                cap(
                    Function::Io,
                    "XGK ve XGB'de P0000F gibi (sözcük onluk, bit onaltılık), XGI, XGR ve XEC'te %IX0.0.0 gibi (taban, yuva, nokta) yazılır. P adresinin giriş mi çıkış mı olduğu okunamaz. Zorlanmış çıkışta programın değeri görünür, klemensteki değer farklı olabilir. %IX ve %QX için kullanılan istek belgelerde açıkça yazmaz, çıkarımdır.",
                    "Written like P0000F on XGK and XGB (word decimal, bit hexadecimal) and like %IX0.0.0 on XGI, XGR and XEC (base, slot, point). A P address does not tell inputs from outputs. For a forced output the value of the program is shown; the terminal can differ. The request used for %IX and %QX is not spelled out in the manuals; it is deduced.",
                ),
            ],
        }
    }

    /// Works without a chosen family too: any answer carries the code of the CPU, and most
    /// codes belong to one family only.
    async fn greet(&self, ep: &Endpoint) -> DriverResult<Greeting> {
        if Family::of(ep).is_ok() {
            return self.identify(ep).await.map(Into::into);
        }
        let ep = ep.clone().with_option("family", "xgb");
        let Answer { cpu, .. } = XgtClient::connect(&ep).await?.flags(0, 1).await?;
        let family = Family::told_by(cpu.code);
        let family = family.map(|f| ("family".to_owned(), f.to_owned()));
        Ok(Greeting {
            identity: Identity {
                vendor: Some("LS ELECTRIC".into()),
                extra: [("cpu_info".into(), format!("{:02X}", cpu.code))].into(),
                ..Identity::default()
            },
            options: family.into_iter().collect(),
            ..Greeting::default()
        })
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let mut c = XgtClient::connect(ep).await?;
        let family = c.family();
        let mut id = Identity {
            vendor: Some("LS ELECTRIC".into()),
            ..Identity::default()
        };
        let mut extra = |key: &str, value: String| id.extra.insert(key.into(), value);
        if family.has_status() {
            let (cpu, status) = c.status().await?;
            extra("cpu_info", format!("{:02X}", cpu.code));
            if !family.agrees_with(cpu.code) {
                return Ok(id);
            }
            let status = status?;
            extra("cpu_type", format!("{:04X}", status.cpu_type));
            extra("version_code", format!("{:04X}", status.version));
            if family == Family::Xgr {
                let role = if cpu.is_standby() {
                    "standby"
                } else {
                    "master or single"
                };
                extra("role", role.into());
            }
            let model = match family {
                Family::Xgk => xgk_model(status.cpu_type),
                _ => Err(None),
            };
            if let Err(Some(probable)) = model {
                extra("probable_model", probable.into());
            }
            id.model = Some(model.unwrap_or(family.name()).into());
            id.firmware = status.firmware();
            return Ok(id);
        }
        let Answer { cpu, data } = c.flags(44, 6).await?;
        extra("cpu_info", format!("{:02X}", cpu.code));
        if !family.agrees_with(cpu.code) {
            return Ok(id);
        }
        // The manuals name these words but not their format.
        if let Some(data) = optional(data)? {
            extra("cpu_type", format!("{:04X}", data.le16(0)?));
            extra("cpu_version", format!("{:04X}", data.le16(2)?));
            extra("os_version", format!("{:08X}", data.le32(4)?));
            extra("os_date", format!("{:08X}", data.le32(8)?));
        }
        id.model = Some(family.name().into());
        Ok(id)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let mut c = XgtClient::connect(ep).await?;
        let family = c.family();
        let (cpu, flags) = if family.has_status() {
            let (cpu, status) = c.status().await?;
            (cpu, status.map(|s| Some(s.flags)))
        } else {
            let Answer { cpu, data } = c.flags(0, 6).await?;
            let flags = optional(data).and_then(|d| d.map(|d| Flags::parse(&d)).transpose());
            (cpu, flags)
        };
        // A PLC of another family may well refuse; what it tells in the header still counts.
        if !family.agrees_with(cpu.code) {
            return Ok(mode_only(cpu));
        }
        let Some(flags) = flags? else {
            return Ok(mode_only(cpu));
        };
        let mut mode = status::mode(flags.mode_bits());
        let mut findings = flags.findings(family);
        let mut open = Vec::new();
        if let Some(error) = cpu.finding() {
            // A flag says it better, but the header still says it too.
            if findings.iter().any(|d| d.severity == Severity::Fault) {
                open.push(error.code);
            } else {
                findings.push(error);
            }
        }
        if let Some(doubt) = cpu.contradicts(mode) {
            mode = RunMode::Unknown;
            findings.push(doubt);
        }
        let mut metrics = Vec::new();
        if mode == RunMode::Run
            && family.has_flag_addresses()
            && let Some(times) = optional(c.flags(50, 3).await?.data)?
        {
            metrics = scan_metrics(&times)?;
        }
        Ok(HealthReport::assess(mode, findings, metrics).unjudged(open))
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let mut c = XgtClient::connect(ep).await?;
        let family = c.family();
        if !family.has_flag_addresses() {
            let (cpu, status) = c.status().await?;
            family.check(cpu.code)?;
            if !flags_confirmed(&mut c, &status?).await? {
                return Err(DriverError::Unsupported(
                    "the history counter was not found where an XGK keeps it".into(),
                ));
            }
        }
        // F140 to F147: power failures, errors, mode changes, history entries.
        let Answer { cpu, data } = c.flags(140, 8).await?;
        family.check(cpu.code)?;
        let data = data?;
        let (mode_changes, history) = (data.le32(8)?, data.le32(12)?);
        Ok(Fingerprint {
            method: "xgt-system-history".into(),
            value: history.to_string(),
            confidence: Confidence::Hint,
            parts: BTreeMap::from([
                ("mode_changes".into(), mode_changes.to_string()),
                ("system_history".into(), history.to_string()),
            ]),
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        let family = Family::of(ep)?;
        let places = ranges
            .iter()
            .map(|r| Place::parse(r, family))
            .collect::<DriverResult<Vec<_>>>()?;
        let mut c = XgtClient::connect(ep).await?;
        let mut points = Vec::new();
        for place in places {
            let mut data = Vec::new();
            for (name, bytes) in place.blocks() {
                let answer = c.read(&name, bytes).await?;
                family.check(answer.cpu.code)?;
                data.extend(answer.data?);
            }
            points.extend(place.points(&data)?);
        }
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points,
        })
    }

    async fn capture(&self, _: &Endpoint, _: &Progress) -> DriverResult<Capture> {
        Err(DriverError::Unsupported(
            "the dedicated protocol has no documented command that reads the program; save the XG5000 project instead"
                .into(),
        ))
    }
}
