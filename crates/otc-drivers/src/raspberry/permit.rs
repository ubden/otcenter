//! The only things this driver can send once a connection is open. A command line is
//! always one of the complete texts below: nothing is ever added to one.
//!
//! `tools/raspberry/otcenter-read` holds the same list for the device; a test compares them.

use otc_core::{DriverError, DriverResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Also tells an ordinary account from one that is limited to our script.
    Probe,
    Pins,
    /// Names the holder of each line. It asks for line information and never for a line.
    Lines,
    Identity,
    Status,
    Disks,
    FailedUnits,
    Clock,
    Kernels,
    Throttled,
    Supply,
    ChosenPackages,
    Packages,
    EnabledUnits,
    BootLoader,
    BootSettings,
}

const KB: usize = 1024;

impl Command {
    pub const ALL: [Self; 16] = [
        Self::Probe,
        Self::Pins,
        Self::Lines,
        Self::Identity,
        Self::Status,
        Self::Disks,
        Self::FailedUnits,
        Self::Clock,
        Self::Kernels,
        Self::Throttled,
        Self::Supply,
        Self::ChosenPackages,
        Self::Packages,
        Self::EnabledUnits,
        Self::BootLoader,
        Self::BootSettings,
    ];

    /// `grep -Has ''` prints each line of several files with the name of its file and
    /// passes over the files that a computer does not have.
    pub fn line(self) -> &'static str {
        match self {
            Self::Probe => "uname -s",
            Self::Pins => "pinctrl get",
            Self::Lines => "gpioinfo",
            Self::Identity => {
                "grep -Has '' /etc/os-release /etc/hostname /etc/rpi-issue /proc/sys/kernel/osrelease /proc/device-tree/model /proc/device-tree/serial-number /sys/class/dmi/id/sys_vendor /sys/class/dmi/id/product_name /sys/class/dmi/id/product_version"
            }
            Self::Status => {
                "grep -Has '' /proc/uptime /proc/loadavg /proc/meminfo /proc/mounts /etc/fstab /proc/sys/kernel/osrelease /proc/device-tree/model /sys/class/thermal/thermal_zone0/temp /run/reboot-required /sys/class/hwmon/hwmon0/name /sys/class/hwmon/hwmon0/in0_lcrit_alarm /sys/class/hwmon/hwmon1/name /sys/class/hwmon/hwmon1/in0_lcrit_alarm /sys/class/hwmon/hwmon2/name /sys/class/hwmon/hwmon2/in0_lcrit_alarm /sys/class/hwmon/hwmon3/name /sys/class/hwmon/hwmon3/in0_lcrit_alarm"
            }
            Self::Disks => "df -Pk / /var /home",
            Self::FailedUnits => {
                "systemctl list-units --state=failed --plain --no-legend --no-pager --full"
            }
            Self::Clock => "timedatectl show",
            Self::Kernels => "ls -1 /lib/modules",
            Self::Throttled => "vcgencmd get_throttled",
            Self::Supply => "vcgencmd pmic_read_adc",
            Self::ChosenPackages => "apt-mark showmanual",
            Self::Packages => "dpkg-query -W",
            Self::EnabledUnits => {
                "systemctl list-unit-files --state=enabled --plain --no-legend --no-pager --full"
            }
            Self::BootLoader => "vcgencmd bootloader_version",
            Self::BootSettings => "vcgencmd bootloader_config",
        }
    }

    /// Longest answer that is read.
    pub fn limit(self) -> usize {
        match self {
            Self::Probe => KB,
            Self::Packages => 4096 * KB,
            Self::ChosenPackages | Self::EnabledUnits => 1024 * KB,
            _ => 256 * KB,
        }
    }

    /// How many times the usual waiting time a small board may need for it.
    pub fn patience(self) -> u32 {
        match self {
            Self::ChosenPackages | Self::Packages | Self::EnabledUnits => 10,
            Self::FailedUnits | Self::Clock => 4,
            _ => 2,
        }
    }
}

/// What is about to go out over an open connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request<'a> {
    Command(&'a str),
    Subsystem(&'a str),
    /// A packet of the file transfer other than the one that opens a file.
    File(u8),
    Open {
        flags: u32,
    },
}

/// Packet types and flags of the file transfer, version 3
/// (draft-ietf-secsh-filexfer-02), as far as they only read.
pub mod file {
    pub const INIT: u8 = 1;
    pub const OPEN: u8 = 3;
    pub const CLOSE: u8 = 4;
    pub const READ: u8 = 5;
    pub const LSTAT: u8 = 7;
    pub const OPEN_DIR: u8 = 11;
    pub const READ_DIR: u8 = 12;
    pub const READ_LINK: u8 = 19;
    /// The one way in which a file may be opened.
    pub const FOR_READING: u32 = 1;
    pub const SUBSYSTEM: &str = "sftp";
}

/// Every request passes here before a byte of it is sent.
pub fn check(request: Request) -> DriverResult<()> {
    use file::*;
    let allowed = match request {
        Request::Command(line) => Command::ALL.iter().any(|c| c.line() == line),
        Request::Subsystem(name) => name == SUBSYSTEM,
        Request::File(kind) => {
            [INIT, CLOSE, READ, LSTAT, OPEN_DIR, READ_DIR, READ_LINK].contains(&kind)
        }
        Request::Open { flags } => flags == FOR_READING,
    };
    if allowed {
        return Ok(());
    }
    Err(DriverError::Blocked(match request {
        Request::Command(line) => format!("'{}'", super::text::clean(line, 60)),
        Request::Subsystem(name) => format!("subsystem '{}'", super::text::clean(name, 60)),
        Request::File(kind) => format!("file transfer packet {kind}"),
        Request::Open { flags } => format!("opening a file with flags {flags:#x}"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_complete_texts_pass() {
        for c in Command::ALL {
            assert_eq!(check(Request::Command(c.line())), Ok(()));
            for changed in [
                format!("{} ", c.line()),
                format!(" {}", c.line()),
                format!("{}; reboot", c.line()),
                format!("{} && reboot", c.line()),
                format!("{}\nreboot", c.line()),
                format!("sudo {}", c.line()),
                c.line().to_uppercase(),
            ] {
                assert!(matches!(
                    check(Request::Command(&changed)),
                    Err(DriverError::Blocked(_))
                ));
            }
        }
    }

    /// Text that a shell would act on has no place in a command that only reads.
    #[test]
    fn no_command_holds_signs_of_the_shell() {
        for c in Command::ALL {
            assert!(
                !c.line()
                    .contains(['|', '&', ';', '>', '<', '$', '`', '*', '"', '\\', '\n'])
            );
        }
    }

    #[test]
    fn files_can_only_be_read() {
        let passes = |k: &u8| check(Request::File(*k)).is_ok();
        let allowed: Vec<u8> = (0..=255).filter(passes).collect();
        assert_eq!(allowed, [1, 4, 5, 7, 11, 12, 19]);
        let flags: Vec<u32> = (0..64)
            .filter(|f| check(Request::Open { flags: *f }).is_ok())
            .collect();
        assert_eq!(flags, [1]);
        assert!(check(Request::Subsystem("sftp")).is_ok());
        assert!(check(Request::Subsystem("netconf")).is_err());
    }
}
