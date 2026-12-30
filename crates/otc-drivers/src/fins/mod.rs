//! Omron CS, CJ, CP1L and CP1H controllers over FINS, by UDP or TCP.
//!
//! Reads identification, operating state, inputs and outputs, the dates of the last
//! change, and the program with its settings as stored in the CPU. NJ, NX, CP2E and
//! unknown models are only identified and watched. Sources: `docs/protokol/fins.md`.

mod cpu;
mod health;
mod permit;
mod place;
mod wire;

use std::{collections::BTreeMap, time::Duration};

use async_trait::async_trait;
use otc_core::*;
use tokio::time::sleep;

pub use permit::Command;
pub use wire::FinsClient;

use cpu::{ChangeDates, Cpu, DatesKept, Family, Locks};
use permit::{MAX_PARAMETER_WORDS, MAX_PROGRAM_BYTES, PARAMETER_AREAS};

pub struct FinsDriver;

/// Every request costs the CPU a share of its cycle; a pause between blocks spreads it.
const PAUSE: Duration = Duration::from_millis(10);

/// File and plain name of each entry in [`PARAMETER_AREAS`].
const PARAMETER_FILES: [(&str, &str, &str); 4] = [
    ("plc-setup.bin", "PLC ayarları", "PLC setup"),
    (
        "io-table.bin",
        "Kayıtlı G/Ç tablosu",
        "Registered I/O table",
    ),
    ("routing.bin", "Yönlendirme tabloları", "Routing tables"),
    (
        "cpu-bus-setup.bin",
        "CPU bus birimi ayarları",
        "CPU bus unit settings",
    ),
];

/// Turns "this CPU does not offer it" into `None` and keeps real failures.
fn optional<T>(r: DriverResult<T>) -> DriverResult<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(DriverError::Unsupported(_) | DriverError::Precondition(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

async fn read_cpu(c: &mut FinsClient) -> DriverResult<Cpu> {
    Cpu::parse(&c.cpu_data().await?)
}

async fn read_identity(c: &mut FinsClient, cpu: &Cpu) -> DriverResult<Identity> {
    let mut id = cpu.identity()?;
    if cpu.family == Family::Rack {
        for (address, model) in optional(c.units().await)?.unwrap_or_default() {
            // Address 0 is the CPU itself.
            if address != 0 {
                id.extra.insert(format!("unit_{address:02x}"), model);
            }
        }
    }
    Ok(id)
}

/// What the CPU tells about its program without giving it out.
struct Change {
    dates: Option<ChangeDates>,
    /// Only where a manual describes the lock bits of this model.
    locks: Option<Locks>,
}

async fn read_change(c: &mut FinsClient, cpu: &Cpu) -> DriverResult<Change> {
    let kept = cpu.dates_kept();
    if kept == DatesKept::No {
        return Ok(Change {
            dates: None,
            locks: None,
        });
    }
    let words = c.change_dates().await?;
    let locks = Locks::parse(&words)?;
    Ok(Change {
        dates: ChangeDates::parse(&words)?,
        locks: (kept == DatesKept::Documented).then_some(locks),
    })
}

async fn read_program(
    c: &mut FinsClient,
    cpu: &Cpu,
    step: impl Fn(usize),
) -> DriverResult<Vec<u8>> {
    let mut program = Vec::new();
    loop {
        let (part, last) = c.program(program.len() as u32).await?;
        program.extend(part);
        if last {
            return Ok(program);
        }
        if program.len() > cpu.program_limit() {
            return Err(DriverError::protocol("the program does not end"));
        }
        step(program.len());
        sleep(PAUSE).await;
    }
}

/// `None` when the CPU does not hold the whole area; a part of it is worth nothing.
async fn read_area(c: &mut FinsClient, area: u16, size: u16) -> DriverResult<Option<Vec<u8>>> {
    let mut words = Vec::with_capacity(usize::from(size) * 2);
    let mut start = 0;
    loop {
        let count = (size - start).min(MAX_PARAMETER_WORDS);
        let Some((part, last)) = optional(c.parameters(area, start, count).await)? else {
            return Ok(None);
        };
        words.extend(part);
        start += count;
        if last || start == size {
            return Ok((last && start == size).then_some(words));
        }
        sleep(PAUSE).await;
    }
}

#[async_trait]
impl Driver for FinsDriver {
    fn info(&self) -> DriverInfo {
        let cap = |function, tr: &str, en: &str| Capability {
            function,
            access: Access::Automatic,
            evidence: Evidence::Simulated,
            requires_stop: Some(false),
            note: Text::new(tr, en),
        };
        DriverInfo {
            id: "fins".into(),
            name: "Omron FINS".into(),
            transport: Transport::Udp,
            default_port: wire::PORT,
            options: vec![
                OptionSpec {
                    key: "transport".into(),
                    label: Text::new("Bağlantı", "Transport"),
                    default: "udp".into(),
                    help: Text::new(
                        "UDP yanıt vermiyorsa TCP'yi deneyin.",
                        "Try TCP if UDP gets no answer.",
                    ),
                    ask: Ask::one_of([("udp", "UDP", "UDP"), ("tcp", "TCP", "TCP")]),
                    ..Default::default()
                },
                OptionSpec {
                    key: "node".into(),
                    label: Text::new("Düğüm no", "Node number"),
                    default: "0".into(),
                    help: Text::new("0 bağlanılan PLC demektir.", "0 means the connected PLC."),
                    ..Default::default()
                }
                .only_with("transport", "udp"),
            ],
            needs_credentials: false,
            capabilities: vec![
                cap(
                    Function::Identify,
                    "Seri numarası FINS ile okunamaz.",
                    "FINS does not give a serial number.",
                ),
                cap(
                    Function::Health,
                    "NJ ve NX yalnızca hata olup olmadığını bildirir, nedenini bildirmez.",
                    "NJ and NX only report that there is an error, not which one.",
                ),
                cap(
                    Function::Fingerprint,
                    "CPU'daki son değişiklik tarihine bakılır. Tarihler CS1-H, CJ1-H, CJ1M ve CS1D için belgeli; CP1L, CP1H, CJ2 ve CJ3M'de doğrulanmadı. Diğer modellerde okunmaz.",
                    "Looks at the date of the last change in the CPU. The dates are documented for CS1-H, CJ1-H, CJ1M and CS1D, and not confirmed for CP1L, CP1H, CJ2 and CJ3M. Not read on other models.",
                ),
                cap(
                    Function::Io,
                    "CS, CJ, CP1L ve CP1H için. Zorlanmış noktalar da görünür. CS ve CJ'de adresin giriş mi çıkış mı olduğu okunamaz. Analog değerler gösterilmez.",
                    "For CS, CJ, CP1L and CP1H. Forced points are shown. On CS and CJ the address does not tell inputs from outputs. Analog values are not shown.",
                ),
                cap(
                    Function::ProgramRead,
                    "CS, CJ, CP1L ve CP1H için. Program CPU'daki haliyle okunur; CX-Programmer projesi değildir, semboller ve açıklamalar yoktur. Okuma koruması varsa yedek alınmaz.",
                    "For CS, CJ, CP1L and CP1H. Reads the program as stored in the CPU; it is not a CX-Programmer project and has no symbols or comments. No backup is made if read protection is set.",
                ),
            ],
        }
    }

    async fn identify(&self, ep: &Endpoint) -> DriverResult<Identity> {
        let mut c = FinsClient::connect(ep).await?;
        let cpu = read_cpu(&mut c).await?;
        read_identity(&mut c, &cpu).await
    }

    async fn health(&self, ep: &Endpoint) -> DriverResult<HealthReport> {
        let mut c = FinsClient::connect(ep).await?;
        let family = read_cpu(&mut c).await?.family;
        let status = c.status().await?;
        let mode = health::mode(&status)?;
        let findings = health::findings(family, &status)?;
        let running = matches!(mode, RunMode::Run | RunMode::Monitor);
        let mut metrics = Vec::new();
        // An NX has no cycle time, and in PROGRAM mode there is none to read.
        if running
            && !matches!(family, Family::Nx | Family::Other)
            && let Some(times) = optional(c.cycle_time().await)?
        {
            metrics = cycle_metrics(family, times);
        }
        let open = health::unjudged(family, &status)?;
        Ok(HealthReport::assess(mode, findings, metrics).unjudged(open))
    }

    async fn fingerprint(&self, ep: &Endpoint) -> DriverResult<Fingerprint> {
        let mut c = FinsClient::connect(ep).await?;
        let cpu = read_cpu(&mut c).await?;
        cpu.require_classic("date of the last change")?;
        let Some(dates) = read_change(&mut c, &cpu).await?.dates else {
            return Err(DriverError::Unsupported(
                "this CPU keeps no date of the last change".into(),
            ));
        };
        Ok(Fingerprint {
            method: "fins-change-dates".into(),
            value: format!("{}|{}", dates.program, dates.parameters),
            confidence: Confidence::Hint,
            parts: BTreeMap::from([
                ("parameters".into(), dates.parameters),
                ("program".into(), dates.program),
            ]),
        })
    }

    async fn read_io(&self, ep: &Endpoint, ranges: &[IoRange]) -> DriverResult<IoReport> {
        IoRange::check(ranges)?;
        let places = ranges
            .iter()
            .map(place::Place::parse)
            .collect::<DriverResult<Vec<_>>>()?;
        let mut c = FinsClient::connect(ep).await?;
        let cpu = read_cpu(&mut c).await?;
        cpu.require_classic("inputs and outputs")?;
        if let Some((_, range)) = places
            .iter()
            .zip(ranges)
            .find(|(place, _)| !place.exists_in(cpu.family))
        {
            return Err(DriverError::Unsupported(format!(
                "{} is outside the inputs and outputs of this CPU",
                range.start
            )));
        }
        let mut points = Vec::new();
        for place in places {
            let (start, count) = place.words();
            points.extend(place.points(cpu.family, &c.io_words(start, count).await?));
        }
        Ok(IoReport {
            source: IoSource::ProcessImage,
            points,
        })
    }

    async fn capture(&self, ep: &Endpoint, progress: &Progress) -> DriverResult<Capture> {
        let mut c = FinsClient::connect(ep).await?;
        let cpu = read_cpu(&mut c).await?;
        cpu.require_classic("reading the program")?;
        let identity = read_identity(&mut c, &cpu).await?;
        let before = read_change(&mut c, &cpu).await?;
        if before.locks.as_ref().is_some_and(Locks::whole_program) {
            return Err(DriverError::Protected(
                "the program in the CPU is locked against reading".into(),
            ));
        }

        let blocks = cpu.program_limit().div_ceil(MAX_PROGRAM_BYTES.into()) as u32;
        let total = blocks + PARAMETER_AREAS.len() as u32;
        progress.step(0, total, "program.bin");
        let program = read_program(&mut c, &cpu, |bytes| {
            let done = (bytes / usize::from(MAX_PROGRAM_BYTES)) as u32;
            progress.step(done.min(blocks), total, "program.bin");
        })
        .await?;
        let mut artifacts = vec![Artifact::new(
            "program.bin",
            ArtifactClass::CompiledApplication,
            program,
        )];

        let mut missing = always_missing();
        for (i, ((area, size), (file, tr, en))) in
            PARAMETER_AREAS.into_iter().zip(PARAMETER_FILES).enumerate()
        {
            progress.step(blocks + i as u32, total, file);
            match read_area(&mut c, area, size).await? {
                Some(words) => {
                    artifacts.push(Artifact::new(file, ArtifactClass::Configuration, words));
                }
                None => missing.push(Text::new(
                    format!("{tr}: CPU bu bölümü eksiksiz vermedi."),
                    format!("{en}: the CPU did not give this part completely."),
                )),
            }
        }

        if read_change(&mut c, &cpu).await?.dates != before.dates {
            return Err(DriverError::Precondition(
                "the program was changed while it was being read".into(),
            ));
        }
        if before.dates.is_none() {
            missing.push(Text::new(
                "Değişiklik tarihi. Okuma sırasında program değiştirildiyse anlaşılamaz.",
                "Date of the last change. A change during the reading would go unnoticed.",
            ));
        }
        if before.locks.is_some_and(|l| l.some_tasks()) {
            missing.push(Text::new(
                "Bazı görevler okumaya karşı korumalı; yedekte açılamayabilirler.",
                "Some tasks are protected against reading; they may not open from this backup.",
            ));
        }
        progress.step(total, total, "");
        let mut included = vec![ArtifactClass::CompiledApplication];
        if artifacts.len() > 1 {
            included.push(ArtifactClass::Configuration);
        }
        Ok(Capture {
            identity,
            artifacts,
            included,
            missing,
            // Nobody has shown yet that a CPU can be brought back from these files alone.
            restorable: false,
        })
    }
}

fn cycle_metrics(family: Family, [average, longest, shortest]: [u32; 3]) -> Vec<Metric> {
    // An NJ answers with the time of its primary task.
    let (tr, en) = if family == Family::Nj {
        ("Birincil görev süresi", "Primary task time")
    } else {
        ("Çevrim süresi", "Cycle time")
    };
    [
        ("cycle_average", average, "ortalama", "average"),
        ("cycle_longest", longest, "en uzun", "longest"),
        ("cycle_shortest", shortest, "en kısa", "shortest"),
    ]
    .into_iter()
    .map(|(id, tenths, which_tr, which_en)| Metric {
        id: id.into(),
        label: Text::new(format!("{tr}, {which_tr}"), format!("{en}, {which_en}")),
        value: f64::from(tenths) / 10.0,
        unit: "ms".into(),
    })
    .collect()
}

fn always_missing() -> Vec<Text> {
    vec![
        Text::new(
            "Sembol adları, açıklamalar ve düzenlenebilir CX-Programmer projesi.",
            "Symbol names, comments and the editable CX-Programmer project.",
        ),
        Text::new(
            "DM, HR ve EM değerleri. Özel G/Ç birimlerinin ayarları da DM'dedir.",
            "DM, HR and EM values. The settings of special I/O units are kept in DM as well.",
        ),
        Text::new(
            "Haberleşme birimlerinin kendi belleği ve EtherNet/IP veri bağlantıları.",
            "The memory of communication units and the EtherNet/IP data links.",
        ),
    ]
}
