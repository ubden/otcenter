//! Mitsubishi MELSEC Q, L, iQ-R and FX5 over SLMP (MC protocol, 3E frame, binary code).
//!
//! Reads the type name, special relays and registers, inputs and outputs, and the list
//! of program files. Programs themselves are not read: that would lock the file in the
//! CPU until it is closed, and a broken connection would leave the lock behind.

mod files;
mod image;
mod status;
mod wire;

use std::collections::BTreeMap;

use async_trait::async_trait;
use otc_core::*;

pub use wire::{Device, SlmpClient};

use image::{Numbering, Place};
use status::Status;

pub struct SlmpDriver;

/// What decides the meaning of registers and the counting of terminals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    /// Q and L share their registers and the counting.
    Ql,
    IqR,
    Fx5,
    /// Answers, but the documents we have do not describe its registers.
    Other,
}

impl Family {
    /// The manual asks to tell CPUs apart by code. Without an answer to the type name
    /// it is the built-in port of a Q or L; every other family offers that command.
    fn of(type_name: Option<&(String, u16)>) -> Self {
        let Some((name, code)) = type_name else {
            return Self::Ql;
        };
        match code {
            0x0041..=0x0044 | 0x004B | 0x004C | 0x0230 | 0x0250..=0x0252 => Self::Ql,
            0x0260..=0x0263 | 0x0266..=0x026E | 0x0366..=0x0368 | 0x036A | 0x036C => Self::Ql,
            0x0541..=0x0545 => Self::Ql,
            // 0360 is an iQ-R behind a station of another series, or its remote head.
            0x0360 if name == "RCPU" => Self::IqR,
            0x4800..=0x4809 | 0x4841..=0x4844 | 0x4851..=0x4854 => Self::IqR,
            0x4891..=0x4894 | 0x48A0..=0x48A2 => Self::IqR,
            0x4A21..=0x4B5F if name.starts_with("FX5") => Self::Fx5,
            _ => Self::Other,
        }
    }
}

async fn read_status(c: &mut SlmpClient, family: Family) -> DriverResult<Status> {
    // The sources of the operating state come first and together, because they are
    // compared with each other.
    let relays = c.read(Device::SpecialRelay, 0, 26).await?;
    let run_monitor = match family {
        Family::Fx5 => {
            let word = c.read(Device::SpecialRelay, 8000, 1).await?;
            // The other 15 relays of the word are the inverse contact, clocks and so on.
            word.first().map(|w| w & 1 == 1)
        }
        _ => None,
    };
    let operation = c.read(Device::SpecialRegister, 200, 4).await?;
    // Q and L: error and time. The others also list the errors that are still present.
    let errors = if family == Family::Ql { 4 } else { 26 };
    Ok(Status {
        family,
        relays,
        run_monitor,
        operation,
        errors: c.read(Device::SpecialRegister, 0, errors).await?,
        scan: c.read(Device::SpecialRegister, 520, 8).await?,
    })
}

#[async_trait]
impl Driver for SlmpDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, note| Capability {
            function,
            access: Access::Automatic,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note,
        };
        DriverInfo {
            id: "slmp".into(),
            name: "Mitsubishi MELSEC (SLMP 3E)".into(),
            transport: Transport::Tcp,
            // SLMP has no standard TCP port, so the option below asks for it.
            default_port: 0,
            options: vec![OptionSpec {
                key: "port".into(),
                label: Text::new("Port (zorunlu)", "Port (required)"),
                default: String::new(),
                help: Text::new(
                    "Standart bir port yoktur. PLC projesinde SLMP (MC Protocol) bağlantısına verilen TCP portunu ondalık yazın; GX Works2'nin Open Setting penceresi onaltılık gösterir (1000H = 4096). Veri kodu Binary olmalı, çalışırken yazma izni kapalı kalmalı.",
                    "There is no standard port. Enter the TCP port given to the SLMP (MC Protocol) connection in the PLC project, in decimal; the Open Setting window of GX Works2 shows it in hexadecimal (1000H = 4096). The data code must be Binary; leave online change disabled.",
                ),
                ..Default::default()
            }],
            needs_credentials: false,
            capabilities: vec![
                cap(
                    Function::Identify,
                    Text::new(
                        "Q ve L serisinin CPU üzerindeki portu model adını vermez. Seri numarası okunamaz.",
                        "The built-in port of Q and L CPUs does not tell the model. The serial number cannot be read.",
                    ),
                ),
                cap(
                    Function::Health,
                    Text::new(
                        "Kaydedilen hata, PLC'de silinene kadar görünür. iQ-R ve L serisinde RUN/STOP bilgisinin yeri üretici belgesinden doğrulanmadı.",
                        "A recorded error stays until it is cleared in the PLC. For iQ-R and L no manufacturer document has confirmed where RUN/STOP is stored.",
                    ),
                ),
                cap(
                    Function::Fingerprint,
                    Text::new(
                        "Dosyaların adı, boyu ve tarihi karşılaştırılır; ipucudur, kanıt değildir. iQ-R ile Ethernet modülüne bağlı Q ve L içindir. FX5 ve CPU üzerindeki Q/L portu dosya listesi vermez.",
                        "Compares name, size and date of the files: a hint, not proof. For iQ-R, and for Q and L behind an Ethernet module. FX5 and the built-in port of Q and L give no file list.",
                    ),
                ),
                cap(
                    Function::Io,
                    Text::new(
                        "Programın gördüğü değer okunur: girişler X, çıkışlar Y. Q, L ve iQ-R'de sayım onaltılıktır (XF'den sonra X10), FX5'te sekizlidir (X7'den sonra X10).",
                        "Reads the values the program sees: inputs are X, outputs are Y. Q, L and iQ-R count in hexadecimal (X10 follows XF), FX5 counts in octal (X10 follows X7).",
                    ),
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let type_name = SlmpClient::connect(ep).await?.type_name().await?;
        let family = Family::of(type_name.as_ref());
        let mut id = Identity {
            vendor: Some("Mitsubishi Electric".into()),
            ..Identity::default()
        };
        match type_name {
            Some((name, code)) => {
                id.extra.insert("model_code".into(), format!("{code:04X}"));
                id.model = Some(name).filter(|n| !n.is_empty());
                // Only the FX5 answers with the full order code, others with the CPU type.
                if family == Family::Fx5 {
                    id.order_code = id.model.clone();
                }
            }
            None => {
                id.extra.insert("series".into(), "MELSEC Q/L".into());
            }
        }
        Ok(id)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let mut c = SlmpClient::connect(ep).await?;
        match Family::of(c.type_name().await?.as_ref()) {
            Family::Other => Ok(HealthReport {
                condition: Condition::Reachable,
                ..HealthReport::default()
            }),
            family => Ok(read_status(&mut c, family).await?.report()),
        }
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let mut c = SlmpClient::connect(ep).await?;
        let type_name = c.type_name().await?;
        let mut parts = BTreeMap::new();
        match (Family::of(type_name.as_ref()), type_name) {
            (Family::Ql, Some(_)) => {
                for drive in [0, 4] {
                    for f in c.drive_files(drive).await? {
                        parts.insert(format!("{drive}:\\{}", f.name), f.stamp);
                    }
                }
            }
            (Family::IqR, _) => {
                for f in c.project_files().await? {
                    parts.insert(format!("4:\\$MELPRJ$\\{}", f.name), f.stamp);
                }
            }
            _ => {
                return Err(DriverError::Unsupported(
                    "this port does not list the program files over SLMP".into(),
                ));
            }
        }
        if parts.is_empty() {
            return Err(DriverError::Unsupported("the CPU lists no files".into()));
        }
        let joined: String = parts.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        Ok(Fingerprint {
            method: "slmp-file-list".into(),
            value: sha256_hex(joined.as_bytes()),
            // The date of a file can be set by command, so equal lists prove nothing.
            confidence: Confidence::Hint,
            parts,
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        let places = |numbering| -> DriverResult<Vec<Place>> {
            ranges.iter().map(|r| Place::parse(r, numbering)).collect()
        };
        // Every octal number is a valid hexadecimal one, so typing errors show up here
        // without a connection.
        places(Numbering::Hexadecimal)?;
        let mut c = SlmpClient::connect(ep).await?;
        let places = match Family::of(c.type_name().await?.as_ref()) {
            Family::Ql | Family::IqR => places(Numbering::Hexadecimal)?,
            Family::Fx5 => places(Numbering::Octal)?,
            Family::Other => {
                return Err(DriverError::Unsupported(
                    "unknown CPU: it is not certain whether it counts X and Y in octal or hexadecimal"
                        .into(),
                ));
            }
        };
        let mut points = Vec::new();
        for p in places {
            let (start, words) = p.words();
            points.extend(p.points(&c.read(p.device, start, words).await?));
        }
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points,
        })
    }

    async fn capture(&self, _: &Endpoint, _: &Progress) -> DriverResult<Capture> {
        Err(DriverError::Unsupported(
            "reading a program over SLMP would lock its file in the CPU".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_follow_the_model_code() {
        let of = |name: &str, code| Family::of(Some(&(name.into(), code)));
        assert_eq!(of("Q02UCPU", 0x0263), Family::Ql);
        assert_eq!(of("L26CPU-BT", 0x0542), Family::Ql);
        assert_eq!(of("R120PCPU", 0x4844), Family::IqR);
        assert_eq!(of("RCPU", 0x0360), Family::IqR);
        assert_eq!(of("FX5S-80MT/ESS", 0x4B5F), Family::Fx5);
        assert_eq!(Family::of(None), Family::Ql);
        // Remote head, C controller, iQ-L and a code that no manual lists.
        for (name, code) in [
            ("RJ72GF15-T2", 0x0360),
            ("R12CCPU-V", 0x4820),
            ("L04HCPU", 0x48C0),
            ("NEWCPU", 0x4A40),
        ] {
            assert_eq!(of(name, code), Family::Other, "{name}");
        }
    }
}
