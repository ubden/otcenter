//! Judges the state of a computer. Whatever a computer does not answer is left out: no
//! value stands for "fine" that was not read.

use otc_core::{Diagnostic, HealthReport, Metric, Severity};

use super::{
    computer::{Files, measures_supply, pi_model},
    text::{clean, finding, metric},
};

const DISK_WARNING: f64 = 90.0;
const DISK_FAULT: f64 = 97.0;
const MEMORY_FREE: f64 = 0.10;
/// A Raspberry Pi slows down step by step between 80 and 85 degrees.
const HOT_PI: f64 = 80.0;
const HOT_PC: f64 = 95.0;
/// A clock needs some time after a start.
const CLOCK_WAIT: f64 = 600.0;
const MAX_NAMED: usize = 5;

/// Answers of the reading commands; `None` where a computer gave none.
#[derive(Default)]
pub struct Answers {
    pub status: String,
    pub disks: Option<String>,
    pub failed: Option<String>,
    pub clock: Option<String>,
    pub kernels: Option<String>,
    pub throttled: Option<String>,
    pub supply: Option<String>,
}

pub fn judge(a: &Answers) -> HealthReport {
    let files = Files::of(&a.status);
    let mut r = Report::default();
    let uptime = first_number(files.first("/proc/uptime"));
    r.value("uptime", ("Çalışma süresi", "Uptime"), uptime, "s");
    r.value(
        "load",
        ("İşlemci yükü (1 dk)", "Processor load (1 min)"),
        first_number(files.first("/proc/loadavg")),
        "",
    );
    let model = pi_model(&files);
    if model.is_some() {
        power(&mut r, &files, a);
    }
    temperature(&mut r, &files, model.is_some());
    memory(&mut r, &files);
    disks(&mut r, a.disks.as_deref().unwrap_or(""));
    root(&mut r, &files);
    failed_units(&mut r, a.failed.as_deref().unwrap_or(""));
    clock(&mut r, a.clock.as_deref().unwrap_or(""), uptime);
    restart(&mut r, &files, a.kernels.as_deref().unwrap_or(""));
    HealthReport::of_computer(r.found, r.metrics)
}

#[derive(Default)]
struct Report {
    found: Vec<Diagnostic>,
    metrics: Vec<Metric>,
}

impl Report {
    fn say(
        &mut self,
        severity: Severity,
        code: &str,
        tr: impl Into<String>,
        en: impl Into<String>,
    ) {
        self.found.push(finding(severity, code, tr, en));
    }

    fn value(&mut self, id: &str, label: (&str, &str), value: Option<f64>, unit: &str) {
        self.metrics
            .extend(value.map(|v| metric(id, label, v, unit)));
    }
}

fn first_number(line: Option<&str>) -> Option<f64> {
    number(line?.split_whitespace().next()?)
}

fn number(text: &str) -> Option<f64> {
    text.parse()
        .ok()
        .filter(|v: &f64| v.is_finite() && *v >= 0.0)
}

fn power(r: &mut Report, files: &Files, a: &Answers) {
    use Severity::{Fault, Info, Warning};
    if files
        .first("/proc/device-tree/model")
        .is_some_and(measures_supply)
    {
        let supply = a.supply.as_deref().and_then(supply);
        r.value(
            "supply",
            ("Besleme gerilimi", "Supply voltage"),
            supply,
            "V",
        );
    }
    let Some(bits) = a.throttled.as_deref().and_then(throttled) else {
        return match alarm(files) {
            Some(true) => low_voltage(r),
            Some(false) => {}
            None => r.say(
                Info,
                "pi.power_unknown",
                "Besleme ve yavaşlatma durumu okunamıyor. Hesabı cihazda \"video\" grubuna ekleyin.",
                "The state of supply and throttling cannot be read. Add the account to the group \"video\" on the device.",
            ),
        };
    };
    let has = |bit: u32| bits & 1 << bit != 0;
    if has(0) {
        low_voltage(r);
    } else if has(16) {
        r.say(
            Warning,
            "pi.undervoltage_since_start",
            "Son açılıştan beri besleme gerilimi en az bir kez düştü. Adaptörü ve kabloyu denetleyin; uyarı yeniden başlatınca silinir.",
            "The supply voltage dropped at least once since the last start. Check power supply and cable; a restart clears this warning.",
        );
    }
    if has(2) || has(1) || has(3) {
        r.say(
            Warning,
            "pi.throttled",
            "İşlemci şu anda yavaşlatılıyor. Soğutmayı ve beslemeyi denetleyin.",
            "The processor is being slowed down right now. Check cooling and power supply.",
        );
    } else if (has(17) || has(18) || has(19)) && !has(16) {
        r.say(
            Warning,
            "pi.throttled_since_start",
            "Son açılıştan beri işlemci en az bir kez yavaşlatıldı. Soğutmayı denetleyin; uyarı yeniden başlatınca silinir.",
            "The processor was slowed down at least once since the last start. Check the cooling; a restart clears this warning.",
        );
    }

    fn low_voltage(r: &mut Report) {
        r.say(
            Fault,
            "pi.undervoltage",
            "Besleme gerilimi şu anda çok düşük. Kart çökebilir ve hafıza kartı bozulabilir; adaptörü ve kabloyu değiştirin.",
            "The supply voltage is too low right now. The board may crash and damage its card; replace power supply and cable.",
        );
    }
}

/// `throttled=0x50005`
fn throttled(answer: &str) -> Option<u32> {
    let hex = answer.trim().strip_prefix("throttled=0x")?;
    u32::from_str_radix(hex, 16).ok()
}

/// `EXT5V_V volt(24)=5.06520000V` among the other values of the power chip.
fn supply(answer: &str) -> Option<f64> {
    let line = answer.lines().take(100).map(str::trim);
    let value = line
        .filter_map(|l| l.strip_prefix("EXT5V_V "))
        .find_map(|l| l.split_once('=')?.1.strip_suffix('V'))?;
    number(value).filter(|v| *v < 30.0)
}

/// The kernel's own watch over the supply, for a computer without `vcgencmd`.
fn alarm(files: &Files) -> Option<bool> {
    (0..4).find_map(|n| {
        let place = format!("/sys/class/hwmon/hwmon{n}");
        if files.first(&format!("{place}/name"))? != "rpi_volt" {
            return None;
        }
        match files.first(&format!("{place}/in0_lcrit_alarm"))? {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        }
    })
}

fn temperature(r: &mut Report, files: &Files, is_pi: bool) {
    let millis = first_number(files.first("/sys/class/thermal/thermal_zone0/temp"));
    // Zero and values beyond any chip come from a sensor that measures nothing.
    let Some(degrees) = millis
        .map(|m| (m / 100.0).round() / 10.0)
        .filter(|d| (1.0..150.0).contains(d))
    else {
        return;
    };
    r.value(
        "temperature",
        ("Sıcaklık", "Temperature"),
        Some(degrees),
        "°C",
    );
    if degrees >= if is_pi { HOT_PI } else { HOT_PC } {
        r.say(
            Severity::Warning,
            "linux.hot",
            format!("İşlemci çok sıcak ({degrees} °C). Soğutmayı ve pano sıcaklığını denetleyin."),
            format!("The processor is too hot ({degrees} °C). Check cooling and the temperature in the cabinet."),
        );
    }
}

fn memory(r: &mut Report, files: &Files) {
    let kilobytes = |key: &str| {
        let lines = files.lines("/proc/meminfo").iter();
        lines
            .filter_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
            .find_map(|rest| first_number(Some(rest)))
    };
    let (Some(total), Some(free)) = (kilobytes("MemTotal"), kilobytes("MemAvailable")) else {
        return;
    };
    if total <= 0.0 || free > total {
        return;
    }
    let megabytes = (free / 1024.0).round();
    r.value(
        "memory_free",
        ("Boş bellek", "Free memory"),
        Some(megabytes),
        "MB",
    );
    if free / total < MEMORY_FREE {
        r.say(
            Severity::Warning,
            "linux.memory",
            format!("Boş bellek azaldı ({megabytes} MB). Çok bellek kullanan programı bulun."),
            format!("Little memory is free ({megabytes} MB). Find the program that uses so much."),
        );
    }
}

/// `df -P`: file system, size, used, free, `43%`, place. One file system can answer for
/// several of the folders that were asked for.
fn disks(r: &mut Report, answer: &str) {
    let mut seen: Vec<&str> = Vec::new();
    for line in answer.lines().skip(1).take(20) {
        let mut words = line.split_whitespace().rev();
        let (Some(place), Some(used)) = (words.next(), words.next()) else {
            continue;
        };
        let Some(used) = used.strip_suffix('%').and_then(number) else {
            continue;
        };
        if !["/", "/var", "/home"].contains(&place) || seen.contains(&place) || used > 100.0 {
            continue;
        }
        seen.push(place);
        let id = match place {
            "/" => "disk".to_owned(),
            other => format!("disk_{}", &other[1..]),
        };
        let label = (
            format!("Disk doluluğu ({place})"),
            format!("Disk used ({place})"),
        );
        r.value(&id, (&label.0, &label.1), Some(used), "%");
        if used >= DISK_WARNING {
            let severity = match used >= DISK_FAULT {
                true => Severity::Fault,
                false => Severity::Warning,
            };
            r.say(
                severity,
                "linux.disk",
                format!("Disk dolmak üzere ({place}: %{used}). Eski kayıtları silin veya diski büyütün."),
                format!("The disk is nearly full ({place}: {used} %). Delete old records or use a larger disk."),
            );
        }
    }
}

fn root(r: &mut Report, files: &Files) {
    // The last entry for a place is the one in use.
    let mounted = files.lines("/proc/mounts").iter().rev();
    let Some((kind, options)) = mounted
        .map(|l| l.split(' ').collect::<Vec<_>>())
        .find(|w| w.len() >= 4 && w[1] == "/")
        .map(|w| (w[2], w[3]))
    else {
        return;
    };
    if kind == "overlay" {
        return r.say(
            Severity::Info,
            "linux.overlay",
            "Disk yazmaya karşı korumalı çalışıyor (overlay); değişiklikler yeniden başlatınca kaybolabilir.",
            "The disk runs protected against writing (overlay); changes may be lost with a restart.",
        );
    }
    // The second word is what newer kernels say after an error of ext4.
    if !options
        .split(',')
        .any(|o| matches!(o, "ro" | "emergency_ro"))
    {
        return;
    }
    let meant = files.lines("/etc/fstab").iter().any(|l| {
        let words: Vec<&str> = l.split_whitespace().collect();
        !l.trim_start().starts_with('#')
            && words.len() >= 4
            && words[1] == "/"
            && words[3].split(',').any(|o| o == "ro")
    });
    match meant {
        true => r.say(
            Severity::Info,
            "linux.read_only",
            "Disk, ayarlarda istendiği gibi yalnızca okunur bağlı.",
            "The disk is mounted read-only, as its settings ask for.",
        ),
        false => r.say(
            Severity::Fault,
            "linux.read_only",
            "Disk yalnızca okunur duruma düştü; programlar kayıt yapamıyor. Bu genellikle bozulan bir hafıza kartıdır: yedek alın ve kartı değiştirin.",
            "The disk fell back to read-only, so programs cannot save anything. This is usually a failing card: make a backup and replace it.",
        ),
    }
}

fn failed_units(r: &mut Report, answer: &str) {
    let units: Vec<String> = answer
        .lines()
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            let unit = words.next()?;
            // unit, load, active, sub, description
            (words.nth(1)? == "failed" && unit.contains('.')).then(|| clean(unit, 60))
        })
        .collect();
    if units.is_empty() {
        return;
    }
    let mut names = units[..units.len().min(MAX_NAMED)].join(", ");
    if units.len() > MAX_NAMED {
        names.push_str(", …");
    }
    let n = units.len();
    r.say(
        Severity::Warning,
        "linux.failed_services",
        format!("Çalışmayan hizmet: {names}. Nedenini cihazda \"journalctl -u\" ile okuyun."),
        format!(
            "{} not running: {names}. Read the reason on the device with \"journalctl -u\".",
            if n == 1 { "Service" } else { "Services" }
        ),
    );
}

fn clock(r: &mut Report, answer: &str, uptime: Option<f64>) {
    let says = |key: &str| {
        answer
            .lines()
            .find_map(|l| match l.trim().strip_prefix(key)? {
                "=yes" => Some(true),
                "=no" => Some(false),
                _ => None,
            })
    };
    if says("NTPSynchronized") != Some(false) || uptime.is_none_or(|s| s < CLOCK_WAIT) {
        return;
    }
    match says("NTP") {
        Some(false) => r.say(
            Severity::Info,
            "linux.clock_off",
            "Saat eşitleme kapalı. Saat kayarsa kayıtların zamanı yanlış olur.",
            "The clock is not kept in time. If it drifts, records carry a wrong time.",
        ),
        _ => r.say(
            Severity::Warning,
            "linux.clock",
            "Saat, zaman sunucusuyla eşitlenmemiş. Ağı ve zaman sunucusu ayarını denetleyin.",
            "The clock is not synchronised with a time server. Check the network and the time server setting.",
        ),
    }
}

fn restart(r: &mut Report, files: &Files, kernels: &str) {
    let running = files.first("/proc/sys/kernel/osrelease");
    let installed: Vec<&str> = kernels
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let newer = running.is_some_and(|running| {
        !installed.is_empty()
            && (!installed.contains(&running)
                || installed.iter().any(|other| is_newer(other, running)))
    });
    if files.first("/run/reboot-required").is_some() || newer {
        r.say(
            Severity::Info,
            "linux.restart",
            "Güncellemeler yeniden başlatmayı bekliyor. Uygun bir duruşta yeniden başlatın.",
            "Updates wait for a restart. Restart it when the machine stands still.",
        );
    }
}

/// A later kernel of the same kind: `6.6.62+rpt-rpi-v8` after `6.6.51+rpt-rpi-v8`.
fn is_newer(other: &str, running: &str) -> bool {
    // `6.1.21-v7l+` and `6.1.0-28-rt-amd64`: whatever is no number names the kind.
    let is_number =
        |part: &&str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let split = |k: &str| -> Option<(Vec<u32>, Vec<String>)> {
        let (numbers, kind): (Vec<&str>, Vec<&str>) = k.split(['-', '+']).partition(is_number);
        let numbers = numbers.join(".");
        let numbers = numbers.split('.').map(str::parse).collect::<Result<_, _>>();
        // The release of Debian, as in `6.12.41+deb13-amd64`, came with version 13.
        let kind = kind.into_iter().filter(|k| !k.starts_with("deb"));
        Some((numbers.ok()?, kind.map(str::to_owned).collect()))
    };
    match (split(other), split(running)) {
        (Some((a, x)), Some((b, y))) => x == y && a > b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use otc_core::Condition;

    use super::*;

    const PI: &str = "/proc/uptime:86400.12 300000.00\n\
        /proc/loadavg:0.42 0.30 0.20 1/200 4000\n\
        /proc/meminfo:MemTotal:        3884000 kB\n\
        /proc/meminfo:MemFree:          200000 kB\n\
        /proc/meminfo:MemAvailable:    3100000 kB\n\
        /proc/mounts:/dev/mmcblk0p2 / ext4 rw,noatime 0 0\n\
        /etc/fstab:PARTUUID=ab-02  /  ext4  defaults,noatime  0  1\n\
        /proc/sys/kernel/osrelease:6.6.51+rpt-rpi-v8\n\
        /proc/device-tree/model:Raspberry Pi 4 Model B Rev 1.4\0\n\
        /sys/class/thermal/thermal_zone0/temp:48212\n";
    const DF: &str = "Filesystem 1024-blocks Used Available Capacity Mounted on\n\
        /dev/mmcblk0p2 30000000 9000000 20000000 32% /\n\
        /dev/mmcblk0p2 30000000 9000000 20000000 32% /\n";

    fn well() -> Answers {
        Answers {
            status: PI.into(),
            disks: Some(DF.into()),
            failed: Some(String::new()),
            clock: Some("NTP=yes\nNTPSynchronized=yes\n".into()),
            kernels: Some("6.6.51+rpt-rpi-2712\n6.6.51+rpt-rpi-v8\n".into()),
            throttled: Some("throttled=0x0\n".into()),
            supply: None,
        }
    }

    fn codes(a: &Answers) -> Vec<String> {
        judge(a).diagnostics.into_iter().map(|d| d.code).collect()
    }

    fn value(a: &Answers, id: &str) -> Option<f64> {
        judge(a)
            .metrics
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.value)
    }

    #[test]
    fn a_healthy_pi_has_values_and_no_findings() {
        let report = judge(&well());
        assert_eq!(report.condition, Condition::Ok);
        assert_eq!(report.diagnostics, []);
        let ids: Vec<&str> = report.metrics.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(
            ids,
            ["uptime", "load", "temperature", "memory_free", "disk"]
        );
        assert_eq!(value(&well(), "temperature"), Some(48.2));
        assert_eq!(value(&well(), "memory_free"), Some(3027.0));
    }

    #[test]
    fn bits_of_now_and_since_the_start_are_told_apart() {
        for (bits, expected) in [
            ("0x0", &[][..]),
            ("0x1", &["pi.undervoltage"]),
            ("0x50005", &["pi.undervoltage", "pi.throttled"]),
            ("0x10000", &["pi.undervoltage_since_start"]),
            ("0x50000", &["pi.undervoltage_since_start"]),
            ("0x80000", &["pi.throttled_since_start"]),
            ("0x8", &["pi.throttled"]),
            ("error", &["pi.power_unknown"]),
        ] {
            let a = Answers {
                throttled: Some(format!("throttled={bits}\n")),
                ..well()
            };
            assert_eq!(codes(&a), expected, "{bits}");
        }
        let kernel = |alarm: &str| Answers {
            status: format!(
                "{PI}/sys/class/hwmon/hwmon1/name:rpi_volt\n/sys/class/hwmon/hwmon1/in0_lcrit_alarm:{alarm}\n"
            ),
            throttled: None,
            ..well()
        };
        assert_eq!(codes(&kernel("0")), [""; 0]);
        assert_eq!(codes(&kernel("1")), ["pi.undervoltage"]);
    }

    #[test]
    fn every_other_finding() {
        let with = |from: &str, to: &str| Answers {
            status: PI.replace(from, to),
            ..well()
        };
        assert_eq!(codes(&with("48212", "80000")), ["linux.hot"]);
        assert_eq!(codes(&with("3100000", "300000")), ["linux.memory"]);
        assert_eq!(codes(&with("ext4 rw", "ext4 ro")), ["linux.read_only"]);
        assert_eq!(
            codes(&with("ext4 rw", "ext4 rw,emergency_ro")),
            ["linux.read_only"]
        );
        assert_eq!(
            codes(&with("/dev/mmcblk0p2 / ext4", "overlay / overlay")),
            ["linux.overlay"]
        );
        assert_eq!(
            codes(&with("6.6.51+rpt-rpi-v8", "6.6.31+rpt-rpi-v8")),
            ["linux.restart"]
        );
        let meant = with("ext4 rw", "ext4 ro").status.replace("defaults", "ro");
        let report = judge(&Answers {
            status: meant,
            ..well()
        });
        assert_eq!(report.condition, Condition::Ok);

        let full = |percent: &str| Answers {
            disks: Some(DF.replace("32%", percent)),
            ..well()
        };
        assert_eq!(codes(&full("89%")), [""; 0]);
        assert_eq!(judge(&full("90%")).condition, Condition::Warning);
        assert_eq!(judge(&full("97%")).condition, Condition::Fault);

        let failed = "line.service loaded failed failed Line\n\
            ok.service loaded active running Fine\n";
        let a = Answers {
            failed: Some(failed.into()),
            ..well()
        };
        assert_eq!(codes(&a), ["linux.failed_services"]);
        let text = &judge(&a).diagnostics[0].text;
        assert!(text.en.contains("line.service") && !text.en.contains("ok.service"));

        let clock = |text: &str| Answers {
            clock: Some(text.into()),
            ..well()
        };
        assert_eq!(
            codes(&clock("NTP=yes\nNTPSynchronized=no\n")),
            ["linux.clock"]
        );
        assert_eq!(
            codes(&clock("NTP=no\nNTPSynchronized=no\n")),
            ["linux.clock_off"]
        );
        let early = Answers {
            status: PI.replace("86400.12", "599.0"),
            ..clock("NTP=yes\nNTPSynchronized=no\n")
        };
        assert_eq!(codes(&early), [""; 0]);

        let kernels = "6.6.51+rpt-rpi-v8\n6.6.62+rpt-rpi-v8\n6.12.1+rpt-rpi-2712\n";
        let a = Answers {
            kernels: Some(kernels.into()),
            ..well()
        };
        assert_eq!(codes(&a), ["linux.restart"]);
    }

    #[test]
    fn a_computer_that_answers_little_gets_no_invented_values() {
        let report = judge(&Answers {
            status: "/proc/uptime:12.5 9.0\n".into(),
            ..Answers::default()
        });
        assert_eq!(report.condition, Condition::Ok);
        assert_eq!(report.metrics.len(), 1);
        for junk in [
            "/proc/uptime:nan 1\n/proc/loadavg:-1\n",
            "/proc/uptime:inf\n/sys/class/thermal/thermal_zone0/temp:0\n",
            "/proc/meminfo:MemTotal: 0 kB\n/proc/meminfo:MemAvailable: 5 kB\n",
            "/proc/mounts:/\n/proc/mounts:\nno path here\n:::\n",
        ] {
            let a = Answers {
                status: junk.into(),
                disks: Some("x\n%\n/ /\n200% /\n-5% /\n".into()),
                ..Answers::default()
            };
            assert_eq!(judge(&a).metrics, [], "{junk}");
        }
    }

    #[test]
    fn the_supply_of_a_pi_5() {
        let a = Answers {
            status: PI.replace("Pi 4", "Pi 5"),
            supply: Some(
                "   3V7_WL_SW_A current(0)=0.08978860A\n     EXT5V_V volt(24)=5.06520000V\n".into(),
            ),
            ..well()
        };
        assert_eq!(value(&a, "supply"), Some(5.0652));
        assert_eq!(value(&well(), "supply"), None);
    }

    #[test]
    fn kernels_are_compared_within_their_kind() {
        assert!(is_newer("6.1.0-20-amd64", "6.1.0-18-amd64"));
        assert!(is_newer("6.10.1-amd64", "6.9.12-amd64"));
        assert!(!is_newer("6.6.62+rpt-rpi-2712", "6.6.51+rpt-rpi-v8"));
        assert!(!is_newer("6.6.51+rpt-rpi-v8", "6.6.51+rpt-rpi-v8"));
        assert!(!is_newer("99999999999999-v8", "6.6.51-v8"));
        // Raspberry Pi OS up to version 11 installs all four at once.
        let all = ["6.1.21+", "6.1.21-v7+", "6.1.21-v7l+", "6.1.21-v8+"];
        for running in all {
            assert!(!all.iter().any(|k| is_newer(k, running)), "{running}");
        }
        assert!(is_newer("6.1.21-v7l+", "5.15.84-v7l+"));
        assert!(!is_newer("6.1.0-28-rt-amd64", "6.1.0-27-amd64"));
        assert!(is_newer("6.12.41+deb13-amd64", "6.1.0-28-amd64"));
    }
}
