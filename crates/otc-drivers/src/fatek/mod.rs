//! FATEK FBs, B1 and M series over TCP.
//!
//! Reads the model, the operating state with its special registers, and the inputs and
//! outputs. No program is read: the FBs and M protocols have no command for it, and that
//! of the older FB does not say how a PLC with a password answers.

mod frame;
mod health;
mod place;
mod wire;

use async_trait::async_trait;
use otc_core::*;

pub use frame::Framing;
pub use wire::FatekClient;

use health::Findings;
use place::Place;

pub struct FatekDriver;

/// What the user says the controller is. The protocol does not tell a B1 from an FBs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Series {
    FbsOrB1,
    Fbs,
    B1,
    M,
}

impl Series {
    fn of(ep: &Endpoint) -> DriverResult<Self> {
        let named = ep.options.get("series").map_or("", |s| s.trim());
        match named.to_ascii_lowercase().as_str() {
            "" => Ok(Self::FbsOrB1),
            "fbs" => Ok(Self::Fbs),
            "b1" => Ok(Self::B1),
            "m" => Ok(Self::M),
            _ => Err(DriverError::Precondition(format!(
                "option series: '{named}' is not fbs, b1 or m"
            ))),
        }
    }

    fn framing(self) -> Framing {
        match self {
            Self::M => Framing::Binary,
            _ => Framing::Ascii,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::FbsOrB1 => "FBs/B1",
            Self::Fbs => "FBs",
            Self::B1 => "B1",
            Self::M => "M",
        }
    }
}

/// The special registers are documented from V4 on.
fn has_registers(os: u8) -> bool {
    os >= 0x40
}

/// FB, FBE and FBN have V3. What a B1 gives as its version is not documented.
fn is_older_fb(series: Series, os: u8) -> bool {
    series != Series::B1 && os >> 4 == 3
}

/// The manual gives `40` as V4.0x, so the last digit stays open.
fn firmware(os: u8) -> Option<String> {
    let (major, minor) = (os >> 4, os & 0xF);
    match major {
        3 if minor < 10 => Some(format!("V3.{minor}")),
        4..=9 if minor < 10 => Some(format!("V{major}.{minor}x")),
        _ => None,
    }
}

/// Main unit of an FBs from R4167. Output type and supply are not in it, so this is
/// not a complete order code.
fn fbs_model(code: u16) -> Option<String> {
    let kind = match code >> 8 {
        0 => "MA",
        1 => "MC",
        2 => "MN",
        _ => return None,
    };
    let points = match code & 0xFF {
        0 => 10,
        1 => 14,
        2 => 20,
        3 => 24,
        4 => 32,
        5 => 40,
        6 => 60,
        7 if kind == "MN" => 44,
        _ => return None,
    };
    Some(format!("FBs-{points}{kind}"))
}

/// Turns "the PLC does not offer this" into `None` and keeps real failures.
fn optional<T>(r: DriverResult<T>) -> DriverResult<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(DriverError::Unsupported(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

#[async_trait]
impl Driver for FatekDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, note| Capability {
            function,
            access: Access::Automatic,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note,
        };
        DriverInfo {
            id: "fatek".into(),
            name: "FATEK FBs, B1, M".into(),
            transport: Transport::Tcp,
            default_port: wire::PORT,
            options: vec![
                OptionSpec {
                    key: "series".into(),
                    label: Text::new("Seri", "Series"),
                    default: String::new(),
                    help: Text::new(
                        "Belli değilse cihaz FBs ya da B1 sayılır ve model adı gösterilmez. M serisinin belgelenmiş standart portu yoktur; portu da yazın.",
                        "If unknown, the device is taken for an FBs or B1 and no model name is shown. The M series has no documented standard port, so enter the port too.",
                    ),
                    ask: Ask::one_of([
                        ("", "Belli değil", "Unknown"),
                        ("fbs", "FBs", "FBs"),
                        ("b1", "B1", "B1"),
                        ("m", "M", "M"),
                    ]),
                    ..Default::default()
                },
                OptionSpec {
                    key: "station".into(),
                    label: Text::new("İstasyon numarası", "Station number"),
                    default: "1".into(),
                    help: Text::new(
                        "1-254 arası, fabrika ayarı 1",
                        "1 to 254, factory setting 1",
                    ),
                    ..Default::default()
                },
            ],
            needs_credentials: false,
            capabilities: vec![
                cap(
                    Function::Identify,
                    Text::new(
                        "Model adı yalnızca FBs için verilir, B1 ve M serisinin model kodu olduğu gibi gösterilir. Seri numarası okunamaz.",
                        "Only an FBs gets a model name; the model code of B1 and M is shown as it is. The serial number cannot be read.",
                    ),
                ),
                cap(
                    Function::Health,
                    Text::new(
                        "FBs ve B1'e Ethernet kartı veya modülü takılı ve sunucu kipinde olmalıdır. B1'in FBs ile aynı bilgileri verdiği belgelerden doğrulanmadı. M serisinde dış çıkışların kapatılmış olduğu (M9121) görünmez.",
                        "FBs and B1 need an Ethernet board or module in server mode. No document confirms that a B1 gives the same information as an FBs. On the M series, disabled external outputs (M9121) do not show.",
                    ),
                ),
                cap(
                    Function::Io,
                    Text::new(
                        "Girişler X, çıkışlar Y'dir; sayım onluktur (X9'dan sonra X10). Genişleme modülünün üstündeki numara yalnızca sırayı gösterir, gerçek adres önceki birimlerin noktalarından sonra başlar.",
                        "Inputs are X, outputs are Y, counted in decimal (X10 follows X9). The numbers printed on an expansion module only give the order; its real addresses start after the points of the units before it.",
                    ),
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let series = Series::of(ep)?;
        let mut c = FatekClient::connect(ep, series.framing()).await?;
        let mut id = Identity {
            vendor: Some("FATEK".into()),
            ..Identity::default()
        };
        let mut extra = |key: &str, value: String| id.extra.insert(key.into(), value);
        if series == Series::M {
            let r = c.m_registers().await?;
            let [major, minor_and_patch] = r.os;
            extra("series", series.name().into());
            extra("model_code", format!("{:04X}", r.model));
            extra("os_code", format!("{major:04X} {minor_and_patch:04X}"));
            id.firmware = (1..=9).contains(&major).then(|| format!("V{major}.x"));
            return Ok(id);
        }
        let detail = c.detail().await?;
        extra("program_memory_words", detail.program_words.to_string());
        let older = is_older_fb(series, detail.os);
        extra("series", if older { "FB" } else { series.name() }.into());
        if has_registers(detail.os)
            && let Some(r) = optional(c.fbs_registers().await)?
        {
            extra("model_code", format!("{:04X}", r.model));
            extra("os_code", format!("{:04X}", r.os));
            id.model = fbs_model(r.model).filter(|_| series == Series::Fbs);
        }
        id.firmware = firmware(detail.os);
        Ok(id)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let framing = Series::of(ep)?.framing();
        let mut c = FatekClient::connect(ep, framing).await?;
        let status = c.status().await?;
        let running = status & health::RUN != 0;
        let mut found = Findings::default();
        let mut scan = None;
        if framing == Framing::Binary {
            found.m_status(status);
            if let Some(r) = optional(c.m_registers().await)? {
                found.m_registers(&r);
                scan = Some(r.scan);
            } else {
                found.no_m_registers();
            }
        } else {
            let detail = c.detail().await?;
            // The FBs manual describes the battery bit for command 53 only.
            found.fbs_status(status | detail.status & health::BATTERY);
            if has_registers(detail.os) {
                if let Some(r) = optional(c.fbs_registers().await)? {
                    found.fbs_registers(&r, running);
                    scan = Some(r.scan);
                } else {
                    found.no_fbs_registers();
                }
                match optional(c.stop_relays().await)? {
                    Some(relays) => found.stop_relays(relays),
                    None => found.no_stop_relays(),
                }
            }
        }
        let mode = match running {
            false => RunMode::Stop,
            true if found.halted() => RunMode::Unknown,
            true => RunMode::Run,
        };
        let metrics = scan
            .filter(|_| mode == RunMode::Run)
            .map(health::scan_times);
        let report = HealthReport::assess(mode, found.found, metrics.unwrap_or_default());
        Ok(report.unjudged(found.open))
    }

    async fn fingerprint(&self, _: &Endpoint) -> DriverResult<Fingerprint> {
        Err(DriverError::Unsupported(
            "no document names a value that changes with the program".into(),
        ))
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        let framing = Series::of(ep)?.framing();
        let places = ranges
            .iter()
            .map(|r| Place::parse(r, framing))
            .collect::<DriverResult<Vec<_>>>()?;
        let mut c = FatekClient::connect(ep, framing).await?;
        let mut points = Vec::new();
        for p in places {
            points.extend(p.points(&c.points(p.letter, p.first, p.count).await?));
        }
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points,
        })
    }

    async fn capture(&self, ep: &Endpoint, _: &Progress) -> DriverResult<Capture> {
        // Only the M series tells whether passwords are set.
        if Series::of(ep)? == Series::M {
            let mut c = FatekClient::connect(ep, Framing::Binary).await?;
            if c.m_registers().await?.status & health::READ_PASSWORDS != 0 {
                return Err(DriverError::Protected(
                    "the program in the PLC has a password".into(),
                ));
            }
        }
        Err(DriverError::Unsupported(
            "reading the program over the FATEK protocol".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_names_follow_the_table_and_nothing_else() {
        let name = |code| fbs_model(code);
        assert_eq!(name(0x0102).as_deref(), Some("FBs-20MC"));
        assert_eq!(name(0x0000).as_deref(), Some("FBs-10MA"));
        assert_eq!(name(0x0006).as_deref(), Some("FBs-60MA"));
        assert_eq!(name(0x0207).as_deref(), Some("FBs-44MN"));
        for code in [0x0007, 0x0107, 0x0008, 0x0300, 0xFFFF] {
            assert_eq!(name(code), None, "{code:04X}");
        }
    }

    #[test]
    fn firmware_does_not_claim_the_last_digit() {
        for (os, text) in [
            (0x40, Some("V4.0x")),
            (0x41, Some("V4.1x")),
            (0x31, Some("V3.1")),
            (0x4A, None),
            (0x00, None),
            (0xFF, None),
        ] {
            assert_eq!(firmware(os).as_deref(), text, "{os:02X}");
        }
    }
}
