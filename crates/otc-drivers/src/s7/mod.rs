//! S7-300, S7-400 and compatible CPUs over classic S7 communication.
//!
//! Reads identification, operating state and the compiled program blocks. The
//! blocks hold no symbols or comments because these CPUs do not store them.

mod image;
mod wire;

use std::{collections::BTreeMap, time::Duration};

use async_trait::async_trait;
use otc_core::*;
use serde_json::json;
use tokio::time::sleep;

pub use wire::{Area, BlockInfo, S7Client};

use crate::net::{self, Bytes, text};

pub struct S7Driver;

/// Where the CPU sits: S7-300, S7-400, S7-1200 and 1500, some of them also in 0.
const SLOTS: [&str; 4] = ["2", "3", "1", "0"];

/// User blocks. System blocks (SFC, SFB) belong to the firmware and are skipped.
const USER_BLOCKS: [(u8, &str); 5] = [
    (b'8', "OB"),
    (b'E', "FB"),
    (b'C', "FC"),
    (b'A', "DB"),
    (b'B', "SDB"),
];

fn mode_from_szl(value: u8) -> RunMode {
    match value & 0x0F {
        1..=4 => RunMode::Stop,
        5..=7 | 0x0B | 0x0C => RunMode::Startup,
        8 | 9 => RunMode::Run,
        0x0A => RunMode::Pause,
        _ => RunMode::Unknown,
    }
}

/// The LEDs that [`led_finding`] knows.
const LEDS: [u16; 6] = [0x01, 0x06, 0x08, 0x0B, 0x0C, 0x15];

fn led_code(id: u16) -> String {
    format!("LED {id:#06x}")
}

fn led_finding(id: u16) -> Option<(Severity, Text)> {
    Some(match id & 0xFF {
        0x01 => (
            Severity::Fault,
            Text::new("Grup hatası (SF)", "Group fault (SF)"),
        ),
        0x08 => (
            Severity::Warning,
            Text::new("Pil hatası (BAF)", "Battery fault (BAF)"),
        ),
        0x06 => (
            Severity::Warning,
            Text::new("Zorlanmış (force) değer var", "Force job is active"),
        ),
        0x0B => (
            Severity::Fault,
            Text::new("Veri yolu hatası (BUS1F)", "Bus fault (BUS1F)"),
        ),
        0x0C => (
            Severity::Fault,
            Text::new("Veri yolu hatası (BUS2F)", "Bus fault (BUS2F)"),
        ),
        0x15 => (
            Severity::Warning,
            Text::new("Bakım gerekiyor (MAINT)", "Maintenance required (MAINT)"),
        ),
        _ => return None,
    })
}

/// Turns "this CPU does not offer the list" into `None` and keeps real failures.
fn optional<T>(r: DriverResult<T>) -> DriverResult<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(DriverError::Unsupported(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

async fn read_identity(c: &mut S7Client) -> DriverResult<Identity> {
    let mut id = Identity {
        vendor: Some("Siemens".into()),
        ..Identity::default()
    };
    for r in optional(c.szl(0x0011, 0).await)?.unwrap_or_default() {
        match r.be16(0)? {
            1 => {
                id.order_code = text(r.slice(2, 20)?);
                id.hardware = Some(r.be16(24)?.to_string());
            }
            7 if r.u8_at(24)? == b'V' => {
                id.firmware = Some(format!(
                    "V{}.{}.{}",
                    r.u8_at(25)?,
                    r.u8_at(26)?,
                    r.u8_at(27)?
                ));
            }
            _ => {}
        }
    }
    for r in optional(c.szl(0x001C, 0).await)?.unwrap_or_default() {
        let value = text(r.get(2..).unwrap_or_default());
        match r.be16(0)? {
            1 => id.name = value,
            2 => {
                value.map(|v| id.extra.insert("module_name".into(), v));
            }
            3 => {
                value.map(|v| id.extra.insert("plant_designation".into(), v));
            }
            5 => id.serial = value,
            7 => id.model = value,
            8 => {
                value.map(|v| id.extra.insert("memory_card".into(), v));
            }
            _ => {}
        }
    }
    if id.order_code.is_none() && id.model.is_none() {
        return Err(DriverError::Unsupported(
            "CPU returned no identification".into(),
        ));
    }
    Ok(id)
}

/// Block information of every user block, keyed `OB1`, `DB10` and so on.
async fn read_blocks(c: &mut S7Client) -> DriverResult<BTreeMap<String, (u8, u16, BlockInfo)>> {
    let counts = c.block_counts().await?;
    let mut all = BTreeMap::new();
    for (kind, prefix) in USER_BLOCKS {
        if counts.iter().any(|(k, n)| *k == kind && *n > 0) {
            for number in c.block_numbers(kind).await? {
                all.insert(
                    format!("{prefix}{number}"),
                    (kind, number, c.block_info(kind, number).await?),
                );
            }
        }
    }
    Ok(all)
}

fn block_stamp(b: &BlockInfo) -> String {
    let ((ms, day), (ims, iday)) = (b.code_changed, b.interface_changed);
    format!("{day}.{ms}/{iday}.{ims}/{}/{:04x}", b.load_size, b.checksum)
}

#[async_trait]
impl Driver for S7Driver {
    fn info(&self) -> DriverInfo {
        let cap = |function, access, note| Capability {
            function,
            access,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note,
        };
        DriverInfo {
            id: "s7".into(),
            name: "Siemens S7 (ISO-on-TCP)".into(),
            transport: Transport::Tcp,
            default_port: wire::PORT,
            options: vec![
                OptionSpec {
                    key: "rack".into(),
                    label: Text::new("Raf", "Rack"),
                    default: "0".into(),
                    help: Text::new("Çoğu sistemde 0", "0 in most systems"),
                    ..Default::default()
                },
                OptionSpec {
                    key: "slot".into(),
                    label: Text::new("Yuva", "Slot"),
                    default: "2".into(),
                    help: Text::new(
                        "S7-300: 2, S7-400: 3, S7-1200/1500: 1",
                        "S7-300: 2, S7-400: 3, S7-1200/1500: 1",
                    ),
                    ..Default::default()
                },
            ],
            needs_credentials: false,
            capabilities: vec![
                cap(Function::Identify, Access::Automatic, Text::default()),
                cap(Function::Health, Access::Automatic, Text::default()),
                cap(Function::Fingerprint, Access::Automatic, Text::default()),
                cap(
                    Function::Io,
                    Access::Automatic,
                    Text::new(
                        "Proses görüntüsü okunur. S7-1200 ve S7-1500'de CPU ayarlarından PUT/GET erişimine izin verilmelidir.",
                        "Reads the process image. On S7-1200 and S7-1500 the CPU settings must permit PUT/GET access.",
                    ),
                ),
                cap(
                    Function::ProgramRead,
                    Access::Automatic,
                    Text::new(
                        "Derlenmiş bloklar okunur. CPU sembol ve yorum saklamadığı için bunlar yedekte olmaz.",
                        "Reads compiled blocks. The CPU stores no symbols or comments, so the backup has none.",
                    ),
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        read_identity(&mut S7Client::connect(ep).await?).await
    }

    /// Finds the slot as well, which is the one thing about these CPUs that nobody knows by heart.
    async fn greet(&self, ep: &Endpoint) -> DriverResult<Greeting> {
        drop(net::connect(ep, wire::PORT).await?);
        let given = ep.options.get("slot").map(String::as_str);
        let others = SLOTS.into_iter().filter(|s| Some(*s) != given);
        let mut why = DriverError::Timeout;
        for slot in given.into_iter().chain(others) {
            // The CPU needs a moment to give the last connection back.
            sleep(Duration::from_millis(100)).await;
            let identity = match self.identify(&ep.clone().with_option("slot", slot)).await {
                Ok(identity) => identity,
                Err(DriverError::Unsupported(_)) => Identity::default(),
                Err(DriverError::Timeout) => return Err(DriverError::Timeout),
                Err(e) => {
                    why = e;
                    continue;
                }
            };
            return Ok(Greeting {
                options: [("slot".to_owned(), slot.to_owned())].into(),
                ..identity.into()
            });
        }
        Err(why)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let mut c = S7Client::connect(ep).await?;
        let state = optional(c.szl(0x0424, 0).await)?.unwrap_or_default();
        let mode = state
            .first()
            .map_or(Ok(RunMode::Unknown), |r| r.u8_at(3).map(mode_from_szl))?;
        let mut findings = Vec::new();
        // An LED that is not in the list is not off.
        let mut unread = LEDS.to_vec();
        for r in optional(c.szl(0x0019, 0).await)?.unwrap_or_default() {
            let id = r.be16(0)?;
            unread.retain(|led| *led != id);
            if r.u8_at(2)? != 0
                && let Some((severity, text)) = led_finding(id)
            {
                findings.push(Diagnostic {
                    severity,
                    code: led_code(id),
                    text,
                });
            }
        }
        let unread = unread.into_iter().map(led_code);
        Ok(HealthReport::assess(mode, findings, vec![]).unjudged(unread))
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let blocks = read_blocks(&mut S7Client::connect(ep).await?).await?;
        let parts: BTreeMap<_, _> = blocks
            .iter()
            .map(|(name, (_, _, b))| (name.clone(), block_stamp(b)))
            .collect();
        let joined = parts
            .iter()
            .map(|(k, v)| format!("{k}={v}\n"))
            .collect::<String>();
        Ok(Fingerprint {
            method: "s7-block-info".into(),
            value: sha256_hex(joined.as_bytes()),
            confidence: Confidence::Hint,
            parts,
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        let places = ranges
            .iter()
            .map(image::Place::parse)
            .collect::<DriverResult<Vec<_>>>()?;
        let mut c = S7Client::connect(ep).await?;
        let mut points = Vec::new();
        for p in places {
            let (start, count) = p.bytes();
            points.extend(p.points(&c.read_image(p.area, start, count).await?)?);
        }
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points,
        })
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        let mut c = S7Client::connect(ep).await?;
        let identity = read_identity(&mut c).await?;
        let blocks = read_blocks(&mut c).await?;
        let mut artifacts = Vec::with_capacity(blocks.len() + 1);
        let mut index = serde_json::Map::new();
        for (i, (name, (kind, number, info))) in blocks.iter().enumerate() {
            progress.step(i as u32, blocks.len() as u32, name);
            let class = if name.starts_with("SDB") {
                ArtifactClass::Configuration
            } else {
                ArtifactClass::CompiledApplication
            };
            artifacts.push(Artifact::new(
                format!("blocks/{name}.mc7"),
                class,
                c.upload(*kind, *number).await?,
            ));
            index.insert(name.clone(), json!(info));
        }
        progress.step(blocks.len() as u32, blocks.len() as u32, "");
        let listing =
            serde_json::to_vec_pretty(&index).map_err(|e| DriverError::Io(e.to_string()))?;
        artifacts.push(Artifact::new(
            "blocks.json",
            ArtifactClass::SourceExport,
            listing,
        ));
        Ok(Capture {
            identity,
            artifacts,
            included: vec![
                ArtifactClass::CompiledApplication,
                ArtifactClass::Configuration,
            ],
            missing: vec![
                Text::new(
                    "Semboller, yorumlar ve STEP 7 proje dosyası. CPU bunları saklamaz.",
                    "Symbols, comments and the STEP 7 project. The CPU does not store them.",
                ),
                Text::new(
                    "Çalışma anındaki veri bloğu değerleri.",
                    "Live data block values.",
                ),
            ],
            // Loading blocks into a CPU is not documented by Siemens, so OTCenter does not do it.
            restorable: false,
        })
    }
}
