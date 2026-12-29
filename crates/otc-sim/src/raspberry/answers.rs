//! The texts that the commands of a Raspberry Pi OS print.

use std::fmt::Write;

use super::{Answer, KERNEL_DATE, PROGRAM_FOLDER, PinUse, RaspberryModel, RaspberryState, SimFile};

/// First line of `tools/raspberry/otcenter-read` for the probe, and its way to say no.
const SCRIPT: &str = "otcenter-read 1";
const SCRIPT_REFUSES: u32 = 77;

fn ok(out: impl Into<Vec<u8>>) -> Answer {
    Answer {
        out: out.into(),
        ..Answer::default()
    }
}

fn failed(status: u32, err: impl Into<String>) -> Answer {
    Answer {
        status,
        err: err.into(),
        ..Answer::default()
    }
}

pub fn answer(state: &RaspberryState, line: &str) -> Answer {
    if let Some(answer) = state.answers.get(line) {
        return answer.clone();
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let program = words.first().copied().unwrap_or("");
    let is_pi = state.model != RaspberryModel::Debian;
    if line == "uname -s" {
        let name = if state.limited { SCRIPT } else { "Linux" };
        return ok(format!("{name}\n"));
    }
    let missing = state.absent_programs.contains(program)
        || (!is_pi && matches!(program, "pinctrl" | "vcgencmd"));
    if !missing {
        match words[..] {
            ["pinctrl", "get"] => return pinctrl(state),
            ["gpioinfo"] => return ok(gpioinfo(state)),
            ["vcgencmd", what] => return vcgencmd(state, what),
            ["grep", "-Has", "''", ..] => return grep(state, &words[3..]),
            ["df", "-Pk", ..] => return df(state, &words[2..]),
            ["systemctl", "list-units", "--state=failed", ..] => {
                let units = state.failed_services.iter();
                let line = |u: &String| format!("{u} loaded failed failed Virtual service\n");
                return ok(units.map(line).collect::<String>());
            }
            ["systemctl", "list-unit-files", "--state=enabled", ..] => {
                return ok(
                    "cron.service enabled enabled\npress-line.service enabled enabled\nssh.service enabled enabled\n",
                );
            }
            ["timedatectl", "show"] => {
                let set = if state.clock_set { "yes" } else { "no" };
                return ok(format!(
                    "Timezone=Europe/Istanbul\nLocalRTC=no\nCanNTP=yes\nNTP=yes\nNTPSynchronized={set}\n"
                ));
            }
            ["ls", "-1", "/lib/modules"] => return ok(kernels(state)),
            ["apt-mark", "showmanual"] => return ok("gpiozero\npython3-lgpio\nssh\n"),
            ["dpkg-query", "-W"] => {
                return ok("adduser\t3.134\nbash\t5.2.15-2+b7\nlibc6:arm64\t2.36-9+rpt2+deb12u9\n");
            }
            _ => {}
        }
    }
    if state.limited {
        return failed(SCRIPT_REFUSES, "otcenter-read: not on the list\n");
    }
    failed(127, format!("bash: line 1: {program}: command not found\n"))
}

const PI4_LINES: [&str; 30] = [
    "RGMII_MDIO",
    "RGMIO_MDC",
    "CTS0",
    "RTS0",
    "TXD0",
    "RXD0",
    "SD1_CLK",
    "SD1_CMD",
    "SD1_DATA0",
    "SD1_DATA1",
    "SD1_DATA2",
    "SD1_DATA3",
    "PWM0_MISO",
    "PWM1_MOSI",
    "STATUS_LED_G_CLK",
    "SPIFLASH_CE_N",
    "SDA0",
    "SCL0",
    "RGMII_RXCLK",
    "RGMII_RXCTL",
    "RGMII_RXD0",
    "RGMII_RXD1",
    "RGMII_RXD2",
    "RGMII_RXD3",
    "RGMII_TXCLK",
    "RGMII_TXCTL",
    "RGMII_TXD0",
    "RGMII_TXD1",
    "RGMII_TXD2",
    "RGMII_TXD3",
];
const PI5_LINES: [&str; 26] = [
    "PCIE_RP1_WAKE",
    "FAN_TACH",
    "HOST_SDA",
    "HOST_SCL",
    "ETH_RST_N",
    "-",
    "CD0_IO0_MICCLK",
    "CD0_IO0_MICDAT0",
    "RP1_PCIE_CLKREQ_N",
    "-",
    "CD0_SDA",
    "CD0_SCL",
    "CD1_SDA",
    "CD1_SCL",
    "USB_VBUS_EN",
    "USB_OC_N",
    "RP1_STAT_LED",
    "FAN_PWM",
    "CD1_IO0_MICCLK",
    "2712_WAKE",
    "CD1_IO1_MICDAT1",
    "EN_MAX_USB_CUR",
    "-",
    "-",
    "-",
    "-",
];
/// Second chip of a Pi 5. Its pins have the same names as those of the header.
const PI5_OTHER: [&str; 36] = [
    "-",
    "2712_BOOT_CS_N",
    "2712_BOOT_MISO",
    "2712_BOOT_MOSI",
    "2712_BOOT_SCLK",
    "-",
    "-",
    "-",
    "-",
    "-",
    "-",
    "-",
    "-",
    "-",
    "PCIE_SDA",
    "PCIE_SCL",
    "-",
    "-",
    "-",
    "-",
    "PWR_GPIO",
    "2712_G21_FS",
    "-",
    "-",
    "BT_RTS",
    "BT_CTS",
    "BT_TXD",
    "BT_RXD",
    "WL_ON",
    "BT_ON",
    "WIFI_SDIO_CLK",
    "WIFI_SDIO_CMD",
    "WIFI_SDIO_D0",
    "WIFI_SDIO_D1",
    "WIFI_SDIO_D2",
    "WIFI_SDIO_D3",
];

/// Names of the lines behind the header.
fn further(state: &RaspberryState) -> &'static [&'static str] {
    match state.model {
        RaspberryModel::Pi5 => &PI5_LINES,
        _ => &PI4_LINES,
    }
}

fn header_label(n: usize) -> String {
    match n {
        0 => "ID_SDA".into(),
        1 => "ID_SCL".into(),
        n => format!("GPIO{n}"),
    }
}

/// `label/GPIOn` where the device tree has a name of its own.
fn full_name(label: &str, n: usize) -> String {
    match label == "-" || label == format!("GPIO{n}") {
        true => format!("GPIO{n}"),
        false => format!("{label}/GPIO{n}"),
    }
}

fn pinctrl(state: &RaspberryState) -> Answer {
    if !state.groups.contains("gpio") {
        // The program ends with -1.
        return Answer {
            status: 255,
            out: b"Must be root (or group 'gpio' on RPiOS)\n".into(),
            err: String::new(),
        };
    }
    let pi5 = state.model == RaspberryModel::Pi5;
    let mut out = String::new();
    // Without a word for the strength of an output there are two spaces in its place.
    let mut line = |n: usize, set: &str, drive: &str, pull: &str, level, name: &str, does: &str| {
        let _ = writeln!(
            out,
            "{n:2}: {set:>2} {drive:2} {pull} | {level} // {name} = {does}"
        );
    };
    for (n, pin) in state.pins.iter().enumerate() {
        let name = full_name(&header_label(n), n);
        let level = if pin.high { "hi" } else { "lo" };
        let pull = if n < 9 { "pu" } else { "pd" };
        match pin.usage {
            PinUse::Input => line(n, "ip", "", pull, level, &name, "input"),
            PinUse::Output if pi5 => {
                let drive = if pin.high { "dh" } else { "dl" };
                line(n, "op", drive, pull, level, &name, "output");
            }
            PinUse::Output => line(n, "op", "--", pull, level, &name, "output"),
            PinUse::Bus(f, does) => line(n, &format!("a{f}"), "", pull, level, &name, does),
            PinUse::Off => line(n, "no", "", pull, "--", &name, "none"),
        }
    }
    for (n, label) in further(state).iter().enumerate().map(|(i, l)| (i + 28, l)) {
        line(n, "ip", "", "pn", "lo", &full_name(label, n), "input");
    }
    if pi5 {
        for (n, label) in PI5_OTHER.iter().enumerate() {
            let name = full_name(label, n);
            match n {
                17 => line(100 + n, "op", "dh", "pn", "hi", &name, "output"),
                _ => line(100 + n, "ip", "", "pn", "hi", &name, "input"),
            }
        }
    }
    ok(out)
}

/// Version 1 on the older system of the Pi 4, version 2 on the Pi 5.
fn gpioinfo(state: &RaspberryState) -> String {
    let labels = (0..28).map(header_label);
    let rest = further(state).iter().map(|l| l.to_string());
    let labels: Vec<String> = labels.chain(rest).collect();
    let mut out = String::new();
    let old = state.model != RaspberryModel::Pi5;
    if !old {
        let _ = writeln!(out, "gpiochip10 - {} lines:", PI5_OTHER.len());
        for (n, label) in PI5_OTHER.iter().enumerate() {
            let _ = writeln!(out, "\tline {n:3}:\t{:<16}\tinput", format!("\"{label}\""));
        }
    }
    let _ = writeln!(out, "gpiochip0 - {} lines:", labels.len());
    for (n, label) in labels.iter().enumerate() {
        let pin = state.pins.get(n);
        let holder = pin.and_then(|p| p.holder.as_deref());
        let direction = match pin.map(|p| p.usage) {
            Some(PinUse::Output) => "output",
            _ => "input",
        };
        let name = format!("\"{label}\"");
        if old {
            let used = holder.map_or("unused".into(), |h| format!("\"{h}\""));
            let mark = if holder.is_some() { " [used]" } else { " " };
            let _ = writeln!(
                out,
                "\tline {n:3}: {name:>12} {used:>12} {direction:>8} {:>13}{mark}",
                "active-high"
            );
        } else {
            let used = holder.map_or(String::new(), |h| format!(" consumer=\"{h}\""));
            let _ = writeln!(out, "\tline {n:3}:\t{name:<16}\t{direction}{used}");
        }
    }
    out
}

fn vcgencmd(state: &RaspberryState, what: &str) -> Answer {
    if !state.groups.contains("video") {
        return Answer {
            status: 255,
            out: b"Can't open device file: /dev/vcio\nTry creating a device file with: sudo mknod /dev/vcio c 100 0\n".into(),
            err: String::new(),
        };
    }
    match what {
        "get_throttled" => ok(format!("throttled={:#x}\n", state.throttled)),
        "pmic_read_adc" if state.model == RaspberryModel::Pi5 => ok(format!(
            "   3V7_WL_SW_A current(0)=0.08978860A\n     EXT5V_V volt(24)={:.8}V\n      BATT_V volt(25)=0.00000000V\n",
            state.supply
        )),
        "bootloader_version" => ok(
            "2025/05/08 15:13:17\nversion 69471177 (release)\ntimestamp 1746713597\nupdate-time 1750000000\ncapabilities 0x0000007f\n",
        ),
        "bootloader_config" => ok("[all]\nBOOT_UART=0\nPOWER_OFF_ON_HALT=0\nBOOT_ORDER=0xf41\n"),
        _ => ok("error=1 error_msg=\"Command not registered\"\n"),
    }
}

fn kernel(state: &RaspberryState) -> &'static str {
    match state.model {
        RaspberryModel::Pi4 => "6.6.51+rpt-rpi-v8",
        RaspberryModel::Pi5 => "6.6.51+rpt-rpi-2712",
        RaspberryModel::Debian => "6.1.0-28-amd64",
    }
}

fn kernels(state: &RaspberryState) -> String {
    match state.model {
        RaspberryModel::Debian => format!("{}\n", kernel(state)),
        _ => "6.6.51+rpt-rpi-2712\n6.6.51+rpt-rpi-v8\n".into(),
    }
}

/// Every line of the files that exist, with the path in front. A missing file is passed
/// over in silence, but the exit status tells of it.
fn grep(state: &RaspberryState, paths: &[&str]) -> Answer {
    let mut answer = Answer::default();
    for path in paths {
        let Some(text) = contents(state, path) else {
            answer.status = 2;
            continue;
        };
        for line in text.split_inclusive('\n') {
            let line = line.strip_suffix('\n').unwrap_or(line);
            answer.out.extend(format!("{path}:{line}\n").bytes());
        }
    }
    answer
}

fn contents(state: &RaspberryState, path: &str) -> Option<String> {
    let is_pi = state.model != RaspberryModel::Debian;
    let up = state.uptime_before as f64 + state.started.elapsed().as_secs_f64();
    let options = if state.root_read_only { "ro" } else { "rw" };
    let of_pi = |text: String| is_pi.then_some(text);
    let of_pc = |text: &str| (!is_pi).then(|| text.to_owned());
    match path {
        "/proc/uptime" => Some(format!("{up:.2} {:.2}\n", up * 3.9)),
        "/proc/loadavg" => Some(format!("{:.2} 0.12 0.09 1/212 4021\n", state.load)),
        "/proc/meminfo" => Some(format!(
            "MemTotal:        3884108 kB\nMemFree:          412300 kB\nMemAvailable:    {} kB\nSwapTotal:        524284 kB\n",
            state.memory_free_kb
        )),
        "/proc/mounts" => Some(format!(
            "sysfs /sys sysfs rw,nosuid 0 0\n/dev/mmcblk0p2 / ext4 {options},noatime 0 0\n/dev/mmcblk0p1 /boot/firmware vfat rw,relatime 0 0\n"
        )),
        "/proc/sys/kernel/osrelease" => Some(format!("{}\n", kernel(state))),
        // Values of the device tree end with a NUL and without a new line.
        "/proc/device-tree/model" => of_pi(match state.model {
            RaspberryModel::Pi5 => "Raspberry Pi 5 Model B Rev 1.0\0".into(),
            _ => "Raspberry Pi 4 Model B Rev 1.4\0".into(),
        }),
        "/proc/device-tree/serial-number" => of_pi("10000000a1b2c3d4\0".into()),
        "/etc/rpi-issue" => of_pi(
            "Raspberry Pi reference 2024-11-19\nGenerated using pi-gen, https://github.com/RPi-Distro/pi-gen\n".into(),
        ),
        "/sys/class/hwmon/hwmon0/name" => of_pi("cpu_thermal\n".into()),
        "/sys/class/hwmon/hwmon1/name" => of_pi("rpi_volt\n".into()),
        "/sys/class/hwmon/hwmon1/in0_lcrit_alarm" => of_pi(format!("{}\n", state.throttled & 1)),
        "/sys/class/dmi/id/sys_vendor" => of_pc("Example Computers\n"),
        "/sys/class/dmi/id/product_name" => of_pc("Box 7\n"),
        "/sys/class/dmi/id/product_version" => of_pc("To Be Filled By O.E.M.\n"),
        "/sys/class/thermal/thermal_zone0/temp" => Some(format!("{}\n", state.millidegrees)),
        "/run/reboot-required" => state
            .restart_needed
            .then(|| "*** System restart required ***\n".into()),
        "/etc/hostname" => Some(format!("{}\n", state.name)),
        other => state
            .files
            .get(other)
            .map(|f| String::from_utf8_lossy(&f.bytes).into_owned()),
    }
}

fn df(state: &RaspberryState, places: &[&str]) -> Answer {
    let size = 30_000_000u64;
    let used = size * u64::from(state.disk_percent) / 100;
    let mut out =
        String::from("Filesystem     1024-blocks    Used Available Capacity Mounted on\n");
    for _ in places {
        let _ = writeln!(
            out,
            "/dev/mmcblk0p2    {size} {used}  {} {:>7}% /",
            size - used,
            state.disk_percent
        );
    }
    ok(out)
}

/// Puts the files of a fresh system in place, some of which nobody but root may read.
pub fn furnish(state: &mut RaspberryState) {
    let mut put = |path: &str, mode: u32, text: &str| {
        state.files.insert(
            path.into(),
            SimFile {
                bytes: text.into(),
                mode,
                owner: 0,
                modified: KERNEL_DATE,
                link: None,
            },
        );
    };
    put(
        "/etc/os-release",
        0o644,
        "PRETTY_NAME=\"Debian GNU/Linux 12 (bookworm)\"\nNAME=\"Debian GNU/Linux\"\nVERSION_ID=\"12\"\nID=debian\n",
    );
    put(
        "/etc/hosts",
        0o644,
        "127.0.0.1\tlocalhost\n127.0.1.1\tpress-line\n",
    );
    put(
        "/etc/fstab",
        0o644,
        "proc /proc proc defaults 0 0\nPARTUUID=4e639091-02 / ext4 defaults,noatime 0 1\n",
    );
    put(
        "/etc/passwd",
        0o644,
        "root:x:0:0:root:/root:/bin/bash\npi:x:1000:1000:,,,:/home/pi:/bin/bash\n",
    );
    put(
        "/etc/nsswitch.conf",
        0o644,
        "passwd:         files\nshadow:         files\n",
    );
    put("/etc/shadow", 0o640, "root:*:19700:0:99999:7:::\n");
    put(
        "/etc/ssh/sshd_config",
        0o644,
        "PasswordAuthentication yes\nSubsystem sftp /usr/lib/openssh/sftp-server\n",
    );
    put("/etc/ssh/ssh_host_ed25519_key", 0o600, "never sent\n");
    put(
        "/etc/ssh/ssh_host_ed25519_key.pub",
        0o644,
        "ssh-ed25519 AAAA root@press-line\n",
    );
    put(
        "/etc/wpa_supplicant/wpa_supplicant.conf",
        0o644,
        "network={\n\tssid=\"hall\"\n\tpsk=\"wifi-of-the-hall\"\n}\n",
    );
    put("/etc/sudoers", 0o440, "root ALL=(ALL:ALL) ALL\n");
    put(
        "/etc/systemd/system/press-line.service",
        0o644,
        "[Service]\nExecStart=/usr/bin/python3 /home/pi/line/main.py\nUser=pi\n",
    );
    put(
        "/etc/line-broker.conf",
        0o644,
        "host = broker\nuser = line\npassword = broker-of-the-hall\n",
    );
    put("/opt/scales/read.py", 0o644, "PORT = \"/dev/ttyUSB0\"\n");
    put(
        "/var/lib/dpkg/status",
        0o644,
        "Package: bash\nStatus: install ok installed\n",
    );
    put(
        &format!("{PROGRAM_FOLDER}/settings.json"),
        0o644,
        "{\"count_edge\": \"rising\"}\n",
    );
    put(
        &format!("{PROGRAM_FOLDER}/.env"),
        0o644,
        "LINE_TOKEN=token-of-the-line\n",
    );
    put(
        &format!("{PROGRAM_FOLDER}/press.log"),
        0o644,
        "2026-12-01 started\n",
    );
    if state.model != RaspberryModel::Debian {
        let mut put = |path: &str, text: &str| {
            let mut file = state.files["/etc/hosts"].clone();
            file.bytes = text.into();
            file.mode = 0o755;
            state.files.insert(path.into(), file);
        };
        put(
            "/boot/firmware/config.txt",
            "dtparam=i2c_arm=on\ndtparam=spi=on\n\n[all]\nenable_uart=1\n",
        );
        put(
            "/boot/firmware/cmdline.txt",
            "console=serial0,115200 console=tty1 root=PARTUUID=4e639091-02 rootfstype=ext4 rootwait\n",
        );
        put("/boot/firmware/kernel8.img", "a kernel");
        put("/boot/firmware/overlays/README", "Overlays\n");
    }
    let mut link = state.files["/etc/hosts"].clone();
    link.bytes.clear();
    link.mode = 0o777;
    link.link = Some("/usr/share/zoneinfo/Europe/Istanbul".into());
    state.files.insert("/etc/localtime".into(), link);
}

#[cfg(test)]
mod tests {
    use crate::raspberry::Raspberry;

    use super::*;

    fn text(device: &Raspberry, line: &str) -> String {
        String::from_utf8(answer(&device.state(), line).out).unwrap()
    }

    /// Lines as the source of `pinctrl` builds them.
    #[test]
    fn pins_have_the_form_of_the_program() {
        let device = Raspberry::new(RaspberryModel::Pi4);
        device.set_pin(17, true);
        let pi4 = text(&device, "pinctrl get");
        for line in [
            " 0: ip    pu | hi // ID_SDA/GPIO0 = input",
            " 2: a0    pu | hi // GPIO2 = SDA1",
            "17: op -- pd | hi // GPIO17 = output",
        ] {
            assert!(pi4.lines().any(|l| l == line), "{line}");
        }
        let pi5 = text(&Raspberry::new(RaspberryModel::Pi5), "pinctrl get");
        for line in [
            " 2: a3    pu | hi // GPIO2 = SDA1",
            "17: op dl pd | lo // GPIO17 = output",
            "22: no    pd | -- // GPIO22 = none",
            "101: ip    pn | hi // 2712_BOOT_CS_N/GPIO1 = input",
        ] {
            assert!(pi5.lines().any(|l| l == line), "{line}");
        }
    }

    #[test]
    fn undervoltage_leaves_its_trace() {
        let device = Raspberry::new(RaspberryModel::Pi4);
        let line = "vcgencmd get_throttled";
        assert_eq!(text(&device, line), "throttled=0x0\n");
        device.set_undervoltage(true);
        assert_eq!(text(&device, line), "throttled=0x50005\n");
        device.set_undervoltage(false);
        assert_eq!(text(&device, line), "throttled=0x50000\n");
    }

    #[test]
    fn unknown_commands_do_nothing() {
        let device = Raspberry::new(RaspberryModel::Pi4);
        for line in ["pinctrl set 17 op dh", "reboot", "", "vcgencmd"] {
            assert_eq!(answer(&device.state(), line).status, 127, "{line}");
        }
        device.state().limited = true;
        assert_eq!(answer(&device.state(), "reboot").status, SCRIPT_REFUSES);
    }
}
