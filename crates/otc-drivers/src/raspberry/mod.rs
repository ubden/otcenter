//! Raspberry Pi boards and other Linux computers over SSH, reading only.
//!
//! The host key is pinned: without a confirmed fingerprint no credentials are sent. Each
//! command is a complete text from [`permit`], files travel over the file transfer of SSH
//! and never through a shell. An account that is limited to the script in
//! `tools/raspberry` works the same way. Sources: `docs/arastirma/iot-pinler-saglik.md`
//! chapters 2.1 to 2.4 and the source of `pinctrl` and `gpioinfo`.

mod computer;
mod files;
mod health;
mod permit;
mod pins;
mod pool;
pub(crate) mod secrets;
mod settings;
mod sftp;
mod ssh;
mod text;
mod trouble;

use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use async_trait::async_trait;
use otc_core::{
    Access, Artifact, ArtifactClass, Capability, Capture, Driver, DriverError, DriverInfo,
    DriverResult, Endpoint, Evidence, Fingerprint, Function, Greeting, HealthReport, Identity,
    IoRange, IoReport, IoSource, OptionSpec, Progress, RunMode, Text, Transport,
};
use serde_json::json;
use tokio::time::Instant;

pub use permit::Command;
pub use pool::forget_refusal;
use settings::Settings;
use ssh::Session;

use crate::net::TcpLink;

pub const PORT: u16 = 22;
/// Longest time for finding or reading the files of one backup.
const FILES_TIME: Duration = Duration::from_secs(15 * 60);

pub struct RaspberryDriver;

/// Sends one command line. Everything outside the allow-list is `Blocked` before a
/// connection is made.
pub async fn send(ep: &Endpoint, line: &str) -> DriverResult<Vec<u8>> {
    permit::check(permit::Request::Command(line))?;
    let result = pool::with(ep, async |s: Arc<Session>| {
        let answer = s.send(line, 256 * 1024, s.timeout * 10).await?;
        Ok(answer.out)
    });
    Ok(result.await?)
}

/// The answer of a command that not every computer has, or that needs a right which the
/// account may lack. Losing the connection stays an error.
async fn optional(s: &Session, command: Command) -> DriverResult<Option<String>> {
    match s.run(command).await {
        Ok(answer) if answer.worked() => Ok(Some(answer.text().into_owned())),
        Ok(_) | Err(DriverError::Protected(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

async fn identity(s: &Session) -> DriverResult<Identity> {
    let answer = s.run(Command::Identity).await?;
    let text = answer.text();
    let files = computer::Files::of(&text);
    if files.is_empty() {
        return Err(DriverError::protocol(
            "the computer says nothing about itself",
        ));
    }
    Ok(computer::identity(&files, s.limited))
}

async fn health(s: &Session) -> DriverResult<HealthReport> {
    let status = s.run(Command::Status).await?.text().into_owned();
    let files = computer::Files::of(&status);
    if files.first("/proc/uptime").is_none() {
        return Err(DriverError::protocol(
            "the computer says nothing about its state",
        ));
    }
    let model = computer::pi_model(&files);
    let (is_pi, supply) = (
        model.is_some(),
        model.is_some_and(computer::measures_supply),
    );
    let mut answers = health::Answers {
        // `df` fails as soon as one folder is absent, yet it tells about the others.
        disks: Some(s.run(Command::Disks).await?.text().into_owned()),
        failed: optional(s, Command::FailedUnits).await?,
        clock: optional(s, Command::Clock).await?,
        kernels: optional(s, Command::Kernels).await?,
        ..Default::default()
    };
    if is_pi {
        answers.throttled = optional(s, Command::Throttled).await?;
    }
    if supply {
        answers.supply = optional(s, Command::Supply).await?;
    }
    drop(files);
    answers.status = status;
    Ok(health::judge(&answers))
}

async fn pins(s: &Session, ranges: &[IoRange]) -> DriverResult<IoReport> {
    let names = async {
        match s.no_line_names.load(Ordering::Relaxed) {
            true => Ok(None),
            false => s.run(Command::Lines).await.map(Some),
        }
    };
    let (answer, names) = tokio::join!(s.run(Command::Pins), names);
    let answer = answer?;
    if answer.is_missing() {
        return Err(DriverError::Unsupported(
            "the program pinctrl is not on this computer, so its pins cannot be read".into(),
        ));
    }
    let text = answer.text();
    // The program tells its own errors on the ordinary output.
    if text.starts_with("Must be root") {
        return Err(DriverError::Protected(
            "the account may not read the pins; add it to the group gpio".into(),
        ));
    }
    if text.starts_with("No GPIO chips found") {
        return Err(DriverError::Unsupported(
            "pinctrl knows no pins on this computer".into(),
        ));
    }
    if !answer.worked() {
        return Err(DriverError::Unsupported(format!(
            "pinctrl failed: {}",
            answer.complaint()
        )));
    }
    let mut points = pins::choose(pins::parse(&text)?, ranges)?;
    // Who holds a line is an extra: without it the levels are just as true.
    match names {
        Ok(Some(names)) if names.worked() => {
            let holders = pins::holders(&names.text());
            for point in &mut points {
                let pin = point.address.trim_start_matches("GPIO").parse().ok();
                if let Some(holder) = pin.and_then(|n: u16| holders.get(&n)) {
                    point.holder.clone_from(holder);
                }
            }
        }
        Ok(Some(names)) if names.is_missing() => s.no_line_names.store(true, Ordering::Relaxed),
        _ => {}
    }
    Ok(IoReport {
        source: IoSource::Pin,
        points,
    })
}

async fn listing(
    s: &Session,
    folders: &[String],
) -> DriverResult<(sftp::Files<impl Stream>, files::Listing)> {
    let end = Instant::now() + FILES_TIME;
    let mut files = match sftp::Files::start(s.files().await?, s.timeout, end).await {
        Err(_) if s.is_closed() => return Err(trouble::gone()),
        started => started?,
    };
    let listing = files::find(&mut files, folders).await?;
    Ok((files, listing))
}

trait Stream: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send {}
impl<T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send> Stream for T {}

async fn capture(s: &Session, folders: &[String], progress: &Progress) -> DriverResult<Capture> {
    let identity = identity(s).await?;
    let (mut files, listing) = listing(s, folders).await?;
    let files::Read {
        mut artifacts,
        mut manifest,
        mut missing,
    } = files::read(&mut files, listing, progress).await?;

    let mut lists = vec![
        (Command::ChosenPackages, "chosen-packages.txt"),
        (Command::Packages, "packages.txt"),
        (Command::EnabledUnits, "enabled-services.txt"),
    ];
    if identity.vendor.as_deref() == Some("Raspberry Pi") {
        lists.push((Command::BootLoader, "boot-loader.txt"));
        lists.push((Command::BootSettings, "boot-loader-settings.txt"));
    }
    let mut absent = Vec::new();
    for (command, name) in lists {
        match optional(s, command).await? {
            Some(text)
                if !text.trim().is_empty() && !secrets::holds_secret(name, text.as_bytes()) =>
            {
                artifacts.push(Artifact::new(
                    format!("system/{name}"),
                    ArtifactClass::Configuration,
                    text.into_bytes(),
                ));
            }
            _ => absent.push(name),
        }
    }
    if !absent.is_empty() {
        missing.push(Text::new(
            format!("Bu listeler okunamadı: {}.", absent.join(", ")),
            format!("These lists could not be read: {}.", absent.join(", ")),
        ));
    }
    missing.push(Text::new(
        "Bu bir kart imajı değildir. Geri dönüş: aynı işletim sistemini yazın, paketleri kurun, dosyaları geri koyun. fstab ve cmdline.txt eski kartın adlarını taşır, olduğu gibi kopyalamayın.",
        "This is no image of the card. To go back: write the same operating system, install the packages, put the files back. fstab and cmdline.txt name the old card, do not copy them unchanged.",
    ));
    manifest["system"] = json!({
        "model": identity.model,
        "revision": identity.hardware,
        "serial": identity.serial,
        "name": identity.name,
        "release": identity.firmware,
        "kernel": identity.extra.get("kernel"),
        "image": identity.extra.get("image"),
    });
    let manifest = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| DriverError::Io(format!("manifest: {e}")))?;
    artifacts.push(Artifact::new(
        "manifest.json",
        ArtifactClass::Configuration,
        manifest,
    ));
    let mut included: Vec<ArtifactClass> = artifacts.iter().map(|a| a.class).collect();
    included.sort();
    included.dedup();
    Ok(Capture {
        identity,
        artifacts,
        included,
        missing,
        // No maker describes a way back from files alone.
        restorable: false,
    })
}

#[async_trait]
impl Driver for RaspberryDriver {
    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "raspberry".into(),
            name: "Raspberry Pi / Linux (SSH)".into(),
            transport: Transport::Tcp,
            default_port: PORT,
            options: options(),
            needs_credentials: true,
            capabilities: capabilities(),
        }
    }

    /// Only the line with which every SSH server begins. It tells the program and mostly the
    /// operating system.
    async fn greet(&self, ep: &Endpoint) -> DriverResult<Greeting> {
        let mut link = TcpLink::open(ep, PORT).await?;
        let line = link
            .receive(|seen| match seen.iter().position(|b| *b == b'\n') {
                Some(end) => Some(end + 1),
                // Longer than the 255 characters of RFC 4253 is no SSH server.
                None => (seen.len() > 255 || !b"SSH-".starts_with(&seen[..seen.len().min(4)]))
                    .then_some(0),
            })
            .await?;
        let name = crate::net::text(&line).unwrap_or_default();
        if !name.starts_with("SSH-") {
            return Err(DriverError::protocol("no SSH server"));
        }
        Ok(Greeting {
            identity: Identity {
                extra: [("greeting".into(), name)].into(),
                ..Identity::default()
            },
            ..Greeting::locked()
        })
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        Ok(pool::with(ep, async |s: Arc<Session>| identity(&s).await).await?)
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        match pool::with(ep, async |s: Arc<Session>| health(&s).await).await {
            Ok(report) => Ok(report),
            // The computer answers; what is missing is a decision of a person.
            Err(trouble) => match trouble.finding() {
                Some(f) => Ok(HealthReport::assess(RunMode::Unknown, vec![f], vec![])
                    .unjudged(["linux.", "pi."].map(String::from))),
                None => Err(trouble.into()),
            },
        }
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let folders = &Settings::of(ep)?.folders;
        let found = pool::with(ep, async |s: Arc<Session>| {
            Ok(files::fingerprint(&listing(&s, folders).await?.1))
        });
        Ok(found.await?)
    }

    async fn try_again(&self, ep: &Endpoint) {
        // Settings that cannot be read were never used to sign in.
        let _ = forget_refusal(ep).await;
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        Ok(pool::with(ep, async |s: Arc<Session>| pins(&s, ranges).await).await?)
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        let folders = &Settings::of(ep)?.folders;
        let taken = pool::with(ep, async |s: Arc<Session>| {
            capture(&s, folders, progress).await
        });
        Ok(taken.await?)
    }
}

fn options() -> Vec<OptionSpec> {
    vec![
        OptionSpec {
            key: "host_key".into(),
            label: Text::new("Bilgisayarın anahtarı (SHA256)", "Host key (SHA256)"),
            default: String::new(),
            help: Text::new(
                "İlk denemede cihazın gösterdiği değer ekrana gelir. Cihazdaki değerle aynıysa onaylayın.",
                "The first test shows the value the device presents. Confirm it if the device itself shows the same.",
            ),
            ..Default::default()
        },
        OptionSpec {
            key: "folders".into(),
            label: Text::new(
                "Yedeklenecek program klasörleri",
                "Program folders to back up",
            ),
            default: String::new(),
            help: Text::new(
                "Tam yol, virgülle ayırın: /home/pi/program, /home/pi/.node-red. Açılış klasörü, /etc, /opt, /srv ve /usr/local zaten alınır. Sürekli veri yazılan klasörleri seçmeyin; yedek alınırken değişen dosyalar yedeği engeller.",
                "Complete paths, separated by commas: /home/pi/program, /home/pi/.node-red. The boot folder, /etc, /opt, /srv and /usr/local are always included. Leave out folders that are written to all the time: files that change meanwhile prevent the backup.",
            ),
            ..Default::default()
        },
    ]
}

fn capabilities() -> Vec<Capability> {
    let can = |function, tr: &str, en: &str| Capability {
        function,
        access: Access::Automatic,
        evidence: Evidence::Simulated,
        requires_stop: Some(false),
        note: Text::new(tr, en),
    };
    vec![
        can(
            Function::Identify,
            "SSH ile okunur. SSH, Raspberry Pi OS'ta kapalı gelir; önce cihazda açılmalıdır.",
            "Read over SSH. SSH is off in Raspberry Pi OS and has to be switched on first.",
        ),
        can(
            Function::Health,
            "Besleme ve yavaşlatma durumu yalnızca Raspberry Pi'de ve \"video\" grubundaki hesapla okunur. Hafıza kartının aşınması okunamaz.",
            "Supply and throttling only on a Raspberry Pi and with an account in the group \"video\". The wear of a storage card cannot be read.",
        ),
        can(
            Function::Fingerprint,
            "Dosyaların adı, boyutu ve zamanından hesaplanır; içerik değişmeden de değişebilir.",
            "Made from names, sizes and times of the files; it can move without a changed content.",
        ),
        can(
            Function::ProgramRead,
            "Açılış klasörü, /etc, seçilen klasörler ve paket listesi; kart imajı değildir. Parola içeren dosyalar adından ve içeriğinden tanınır, alınmaz ve listelenir. Alışılmadık biçimde yazılmış bir parola gözden kaçabilir.",
            "Boot folder, /etc, chosen folders and package list, no image of the card. Files with passwords are recognised by name and content, left out and listed. A password written in an unusual way can be missed.",
        ),
        can(
            Function::Io,
            "Raspberry Pi'de \"pinctrl\" ile, hesap \"gpio\" grubunda olmalı. Seviyeler sorulduğu andaki değerdir; kısa darbeler görünmez.",
            "On a Raspberry Pi with \"pinctrl\", the account has to be in the group \"gpio\". Levels are those of the moment; short pulses are not seen.",
        ),
    ]
}
