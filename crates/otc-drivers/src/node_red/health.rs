//! What is wrong with a runtime. The first check, whether strangers can change the
//! program, needs no password.

use std::time::{SystemTime, UNIX_EPOCH};

use otc_core::{Diagnostic, DriverError, DriverResult, Endpoint, HealthReport, Metric, Severity};

use super::{
    answer::{Diagnostics, FlowState, Run},
    permit::{Node, Rights},
    program::{missing_types, text},
    session::{Access, Link},
    text::{finding, metric, some_of},
};

/// Below this share of the memory the system soon starts to end programs.
const LITTLE_MEMORY: f64 = 0.05;
/// Older ones count memory as used that Linux only borrows for files.
const NODEJS_WITH_TRUE_FREE_MEMORY: u32 = 18;
const MEGABYTE: f64 = 1024.0 * 1024.0;
/// The newest major versions that get, or got, no more corrections after a day: the day as
/// text and its end in Unix seconds. From https://nodered.org/about/releases/, read on
/// 2026-12-29; the project may move these days. Version 5 has none yet.
const LAST_DAYS: [(u32, &str, u64); 2] = [
    (4, "2026-12-31", 1_798_761_600),
    (3, "2025-06-30", 1_751_328_000),
];
const NOTICE: u64 = 90 * 24 * 60 * 60;

pub async fn report(ep: &Endpoint) -> DriverResult<HealthReport> {
    let link = Link::open(ep).await?;
    let mut findings = at_the_door(&link);
    let mut metrics = Vec::new();
    let inside = async {
        let access = link.enter(ep, Rights::Read).await?;
        look_around(&access, &mut findings, &mut metrics).await
    };
    match inside.await {
        Ok(()) => {}
        // The fault is known without a password and must not hide behind a missing one or
        // behind a runtime that is slow with the rest.
        Err(e) if findings.iter().any(|f| f.severity == Severity::Fault) => {
            findings.push(unchecked(&e));
        }
        Err(e) => return Err(e),
    }
    Ok(HealthReport::of_computer(findings, metrics))
}

fn at_the_door(link: &Link) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    if link.is_open() {
        findings.push(finding(
            Severity::Fault,
            "nodered.open",
            "Düzenleyici herkese açık: adrese ulaşan herkes bu bilgisayarda komut çalıştırabilir. settings.js içinde adminAuth ile oturum açmayı zorunlu kılın.",
            "The editor is open to everybody: whoever reaches the address can run commands on this computer. Require a sign-in with adminAuth in settings.js.",
        ));
    }
    if link.strangers_may_write() {
        findings.push(finding(
            Severity::Fault,
            "nodered.write",
            "Oturum açmadan da değişiklik yapılabiliyor. settings.js içinde adminAuth.default iznini read yapın.",
            "Changes are possible without a sign-in. Set the permissions of adminAuth.default in settings.js to read.",
        ));
    }
    if link.wants_password() && link.settings.is_readable {
        findings.push(finding(
            Severity::Warning,
            "nodered.plain",
            "Parola ağda şifrelenmeden taşınıyor. settings.js içinde https ayarını yapın, sonra bu cihazın TLS seçeneğini açın.",
            "The password crosses the network without encryption. Set up https in settings.js, then turn on the TLS option of this device.",
        ));
    }
    findings
}

async fn look_around(
    access: &Access<'_>,
    findings: &mut Vec<Diagnostic>,
    metrics: &mut Vec<Metric>,
) -> DriverResult<()> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    findings.extend(support(
        &access.about.version,
        now.map_or(0, |n| n.as_secs()),
    ));
    if let Some(program) = access.program().await? {
        check_state(access, findings).await?;
        check_program(access, &program.flows, findings).await?;
    } else {
        findings.push(finding(
            Severity::Fault,
            "nodered.not_loaded",
            "Node-RED programını yükleyemedi, hiçbir akış çalışmıyor. Düzenleyiciyi açın, nedeni orada yazar.",
            "Node-RED could not load its program, no flow is running. Open the editor, it shows the reason.",
        ));
    }

    let answer = access.get("/diagnostics").await?;
    // Can be switched off in settings.js.
    if answer.is_refused() || answer.is_unknown() {
        findings.push(finding(
            Severity::Info,
            "nodered.diagnostics",
            "Bellek ve yük okunamıyor: tanılama kapalı, hesabın izni yok ya da Node-RED 3'ten eski.",
            "Memory and load cannot be read: diagnostics are off, the account has no right to them, or Node-RED is older than 3.",
        ));
        return Ok(());
    }
    computer(&answer.expect("/diagnostics")?, findings, metrics);
    Ok(())
}

async fn check_state(access: &Access<'_>, findings: &mut Vec<Diagnostic>) -> DriverResult<()> {
    let answer = access.get("/flows/state").await?;
    if answer.is_unknown() {
        findings.push(finding(
            Severity::Info,
            "nodered.state",
            "Akışların durdurulup durdurulmadığı okunamıyor: bunun için Node-RED 3 veya yenisi gerekir.",
            "Whether the flows are stopped cannot be read: this needs Node-RED 3 or newer.",
        ));
        return Ok(());
    }
    match answer.expect::<FlowState>("/flows/state")?.state {
        Run::Start => {}
        Run::Stop => findings.push(finding(
            Severity::Warning,
            "nodered.stopped",
            "Akışlar durdurulmuş, program çalışmıyor. Bilerek yapılmadıysa düzenleyicide Deploy menüsünden başlatın.",
            "The flows are stopped, the program does not run. If that is not on purpose, start them in the Deploy menu of the editor.",
        )),
        Run::Safe => findings.push(finding(
            Severity::Warning,
            "nodered.safe",
            "Node-RED güvenli kipte, program çalışmıyor. Düzenleyicide hatayı giderip Deploy ile başlatın.",
            "Node-RED is in safe mode, the program does not run. Repair it in the editor and start it with Deploy.",
        )),
    }
    Ok(())
}

async fn check_program(
    access: &Access<'_>,
    flows: &[Node],
    findings: &mut Vec<Diagnostic>,
) -> DriverResult<()> {
    let missing = missing_types(flows, &access.node_sets().await?);
    if !missing.is_empty() {
        let names = some_of(&missing);
        findings.push(finding(
            Severity::Fault,
            "nodered.missing_types",
            format!(
                "Program çalışmıyor, şu düğüm türleri eksik ya da yüklenemedi: {}. Modüllerini kurun ya da bu düğümleri silin.",
                names.tr
            ),
            format!(
                "The program does not run, these node types are missing or did not load: {}. Install their modules or delete these nodes.",
                names.en
            ),
        ));
    }
    let commands = flows.iter().filter(|n| text(n, "type") == "exec").count();
    if commands > 0 {
        findings.push(finding(
            Severity::Info,
            "nodered.exec",
            format!(
                "Programda bu bilgisayarda komut çalıştırabilen düğümler var (exec): {commands}."
            ),
            format!(
                "The program contains nodes that can run commands on this computer (exec): {commands}."
            ),
        ));
    }
    Ok(())
}

fn computer(d: &Diagnostics, findings: &mut Vec<Diagnostic>, metrics: &mut Vec<Metric>) {
    let real = |v: Option<f64>| v.filter(|v| v.is_finite() && *v >= 0.0);
    let (free, total) = (real(d.os.freemem), real(d.os.totalmem));
    if let (Some(free), Some(total)) = (free, total)
        && total > 0.0
        && free / total < LITTLE_MEMORY
        && major(&d.nodejs.version) >= Some(NODEJS_WITH_TRUE_FREE_MEMORY)
    {
        let (free, total) = (free / MEGABYTE, total / MEGABYTE);
        findings.push(finding(
            Severity::Warning,
            "nodered.memory",
            format!(
                "Bilgisayarın belleği dolmak üzere: {total:.0} MB içinden {free:.0} MB boş. Çok bellek kullanan programı bulun."
            ),
            format!(
                "The computer is running out of memory: {free:.0} MB of {total:.0} MB are free. Find the program that uses most of it."
            ),
        ));
    }
    let mut add = |id, label, value: Option<f64>, unit| {
        metrics.extend(real(value).map(|v| metric(id, label, v, unit)));
    };
    // Checked before rounding, which would turn a small negative value into 0.
    let used = real(d.nodejs.memory_usage.as_ref().and_then(|m| m.rss));
    let megabytes = |bytes: f64| (bytes / MEGABYTE).round();
    add(
        "memory_used",
        ("Node-RED belleği", "Memory of Node-RED"),
        used.map(megabytes),
        "MB",
    );
    add(
        "memory_free",
        ("Boş bellek", "Free memory"),
        free.map(megabytes),
        "MB",
    );
    // Windows has no such value; Node.js then says 0.
    let load = d.os.loadavg.first().copied();
    let load = load.filter(|_| d.os.platform.as_deref() != Some("win32"));
    add("load", ("Yük (1 dakika)", "Load (1 minute)"), load, "");
    add(
        "uptime",
        ("Bilgisayarın çalışma süresi", "Uptime of the computer"),
        real(d.os.uptime).map(f64::round),
        "s",
    );
}

/// Whether the version still gets corrections, at a time in Unix seconds.
fn support(version: &str, now: u64) -> Option<Diagnostic> {
    let major = major(version)?;
    let known = LAST_DAYS.iter().find(|(m, ..)| *m == major);
    let is_older = LAST_DAYS.iter().all(|(m, ..)| major < *m);
    match known {
        Some((_, day, end)) if now < *end => (now + NOTICE >= *end).then(|| {
            finding(
                Severity::Info,
                "nodered.support_ends",
                format!(
                    "Node-RED {major} sürümüne {day} gününden sonra güvenlik düzeltmesi gelmeyecek. Yeni sürüme geçişi planlayın."
                ),
                format!(
                    "Node-RED {major} gets no security corrections after {day}. Plan the change to a newer version."
                ),
            )
        }),
        Some(_) => Some(unsupported(major)),
        None => is_older.then(|| unsupported(major)),
    }
}

fn unsupported(major: u32) -> Diagnostic {
    finding(
        Severity::Warning,
        "nodered.unsupported",
        format!(
            "Node-RED {major} sürümüne artık güvenlik düzeltmesi gelmiyor. Akışların yedeğini alıp yeni sürüme geçin."
        ),
        format!(
            "Node-RED {major} no longer gets security corrections. Back up the flows and change to a newer version."
        ),
    )
}

/// `v24.24.0` is 24.
fn major(version: &str) -> Option<u32> {
    let number = version.trim_start_matches('v').split('.').next()?;
    number.parse().ok()
}

fn unchecked(error: &DriverError) -> Diagnostic {
    let (tr, en) = match error {
        DriverError::Auth => (
            "kullanıcı adı veya parola eksik ya da reddedildi",
            "the user name or password is missing or was refused",
        ),
        DriverError::Protected(_) => (
            "hesabın izni yok ya da hesap kilitli",
            "the account has no right to it or is locked",
        ),
        e if e.is_transient() => (
            "Node-RED zamanında yanıt vermedi",
            "Node-RED did not answer in time",
        ),
        _ => (
            "Node-RED beklenmeyen bir yanıt verdi",
            "Node-RED gave an unexpected answer",
        ),
    };
    finding(
        Severity::Warning,
        "nodered.unchecked",
        format!("Diğer denetimler yapılamadı: {tr}."),
        format!("The other checks were not possible: {en}."),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn read(json: Value) -> (Vec<Diagnostic>, Vec<Metric>) {
        let (mut findings, mut metrics) = (Vec::new(), Vec::new());
        let d = serde_json::from_value(json).unwrap();
        computer(&d, &mut findings, &mut metrics);
        (findings, metrics)
    }

    #[test]
    fn old_versions_are_named_in_time() {
        let says = |version: &str, now| support(version, now).map(|d| (d.code, d.severity));
        let end = LAST_DAYS[0].2;
        let ends = Some(("nodered.support_ends".to_owned(), Severity::Info));
        let over = Some(("nodered.unsupported".to_owned(), Severity::Warning));
        assert_eq!(says("4.1.20", end - NOTICE - 1), None);
        assert_eq!(says("4.1.20", end - NOTICE), ends);
        assert_eq!(says("4.1.20", end - 1), ends);
        assert_eq!(says("4.1.20", end), over);
        for old in ["3.1.15", "2.2.2", "0.20.8"] {
            assert_eq!(says(old, end - 1), over, "{old}");
        }
        for unknown in ["5.0.12", "6.0.0", "", "x"] {
            assert_eq!(says(unknown, end * 2), None, "{unknown}");
        }
    }

    #[test]
    fn little_free_memory_counts_only_where_the_value_is_true() {
        let with = |version: &str, free: u64| {
            read(json!({
                "nodejs": {"version": version},
                "os": {"totalmem": 1000 << 20, "freemem": free << 20},
            }))
            .0
        };
        assert_eq!(with("v24.24.0", 49)[0].code, "nodered.memory");
        assert!(with("v24.24.0", 51)[0..].is_empty());
        assert!(with("v16.20.2", 10).is_empty());
        assert!(with("", 10).is_empty());
    }

    #[test]
    fn values_that_are_missing_or_impossible_are_left_out() {
        let ids = |json| -> Vec<String> { read(json).1.into_iter().map(|m| m.id).collect() };
        assert!(ids(json!({"nodejs": {}, "os": {}})).is_empty());
        assert_eq!(
            ids(json!({
                "nodejs": {"memoryUsage": {"rss": -1}},
                "os": {"platform": "win32", "loadavg": [0, 0, 0], "uptime": 5.2},
            })),
            ["uptime"]
        );
        assert_eq!(
            ids(json!({"nodejs": {}, "os": {"platform": "linux", "loadavg": [0, 0, 0]}})),
            ["load"]
        );
    }
}
