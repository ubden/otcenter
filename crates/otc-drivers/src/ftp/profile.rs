//! Which folders and files each device family hands out: sections 3.1 to 3.7 of the
//! protocol note. Nothing outside this table can be listed or read.

use std::time::Duration;

use otc_core::ArtifactClass;

use ArtifactClass::{
    CompiledApplication as Compiled, Configuration, DeviceImage, EditableSource, History, Recipes,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brand {
    /// Modicon M241, M251 and M262.
    Schneider,
    /// NJ and NX.
    Omron,
    Got2000,
    Weintek,
    Dop100,
}

pub struct Profile {
    pub brand: Brand,
    pub folders: &'static [Folder],
    /// The file without which there is no backup.
    pub essential: Option<&'static str>,
    /// How long the list has to stay the same before a file counts as finished. A device
    /// that is writing its backup does not keep others from reading it.
    pub settle: Duration,
    /// Limits of one backup.
    pub most_files: usize,
    pub most_bytes: u64,
    pub longest: Duration,
}

pub struct Folder {
    pub path: &'static str,
    /// Names with at most one `*`, compared without regard to case.
    pub files: &'static [(&'static str, ArtifactClass)],
    /// Folders below it belong to it as well.
    pub deep: bool,
    /// Part of the program: a change during the reading spoils the backup. Logs and
    /// recipes change all the time.
    pub steady: bool,
}

impl Folder {
    pub fn class_of(&self, name: &str) -> Option<ArtifactClass> {
        let found = self.files.iter().find(|(pattern, _)| fits(pattern, name));
        found.map(|(_, class)| *class)
    }
}

pub fn fits(pattern: &str, name: &str) -> bool {
    let (pattern, name) = (pattern.to_ascii_lowercase(), name.to_ascii_lowercase());
    match pattern.split_once('*') {
        None => pattern == name,
        Some((start, end)) => {
            name.len() >= start.len() + end.len() && name.starts_with(start) && name.ends_with(end)
        }
    }
}

pub const BOOT: &str = "Application.app";
pub const BOOT_CHECK: &str = "Application.crc";
pub const SOURCE: &str = "Archive.prj";
pub const VERSION: (&str, &str) = ("/sys/OS", "Version.ini");
pub const APPLICATION: &str = "/usr/App";
pub const SETTINGS: &str = "/usr/Cfg";
pub const SYSTEM_LOG: &str = "/usr/Syslog";
pub const CRASH: &str = "crash*.txt";

/// `/usr/pki` can hold keys and is not even listed. The rest of `/sys`, `/data` and the
/// hidden `/usr/Fdr` stay out as well.
pub const SCHNEIDER: Profile = Profile {
    brand: Brand::Schneider,
    folders: &[
        Folder {
            path: VERSION.0,
            files: &[(VERSION.1, Configuration)],
            deep: false,
            steady: true,
        },
        Folder {
            path: APPLICATION,
            files: &[
                (BOOT, Compiled),
                (BOOT_CHECK, Compiled),
                ("Application.map", Compiled),
                (SOURCE, EditableSource),
                ("settings.conf", Configuration),
                ("OpcUASymbolConf.map", Configuration),
            ],
            deep: false,
            steady: true,
        },
        Folder {
            path: SETTINGS,
            files: &[
                ("Machine.cfg", Configuration),
                ("CodesysLateConf.cfg", Configuration),
                ("FirewallDefault.cmd", Configuration),
            ],
            deep: false,
            steady: true,
        },
        Folder {
            path: "/usr/Rcp",
            files: &[("*", Recipes)],
            deep: true,
            steady: false,
        },
        Folder {
            path: "/usr/Log",
            files: &[("*", History)],
            deep: true,
            steady: false,
        },
        Folder {
            path: SYSTEM_LOG,
            files: &[
                ("PlcLog.txt", History),
                ("FwLog.txt", History),
                (CRASH, History),
                ("LoggerFile_*.mel", History),
            ],
            deep: false,
            steady: false,
        },
    ],
    essential: Some(BOOT),
    settle: Duration::ZERO,
    most_files: 500,
    most_bytes: 128 << 20,
    longest: Duration::from_secs(15 * 60),
};

/// The files that a restore may replace, in the order in which they are written. The two that
/// belong together come last, right after each other. The rules of the firewall are no part of
/// the application and stay as they are.
pub const WRITABLE: [(&str, &str); 8] = [
    (SETTINGS, "Machine.cfg"),
    (SETTINGS, "CodesysLateConf.cfg"),
    (APPLICATION, "settings.conf"),
    (APPLICATION, "OpcUASymbolConf.map"),
    (APPLICATION, "Application.map"),
    (APPLICATION, SOURCE),
    (APPLICATION, BOOT),
    (APPLICATION, BOOT_CHECK),
];

/// The memory card. The user can name a folder on it.
pub const OMRON: Profile = Profile {
    brand: Brand::Omron,
    folders: &[Folder {
        path: "/MEMCARD1",
        files: &[
            ("NJBackup.dat", DeviceImage),
            ("NXBackup.dat", DeviceImage),
            ("Backup.dat", DeviceImage),
            ("RestoreCommand.ini", DeviceImage),
            ("AutoloadCommand.ini", DeviceImage),
        ],
        deep: false,
        steady: true,
    }],
    essential: Some("*Backup.dat"),
    settle: Duration::from_secs(60),
    ..SCHNEIDER
};

/// The binary `.G2*` files stay out: whether they can be read depends on a setting that
/// would have to be written. Recipes cannot be told from logs by their names.
pub const GOT2000: Profile = Profile {
    brand: Brand::Got2000,
    folders: &[Folder {
        path: "A:/",
        files: &[
            ("*.csv", History),
            ("*.txt", History),
            ("*.bmp", History),
            ("*.jpg", History),
            ("*.3gp", History),
        ],
        deep: true,
        steady: false,
    }],
    essential: None,
    ..SCHNEIDER
};

pub const WEINTEK: Profile = Profile {
    brand: Brand::Weintek,
    folders: &[
        Folder {
            path: "/datalog",
            files: &[("*", History)],
            deep: true,
            steady: false,
        },
        Folder {
            path: "/eventlog",
            files: &[("*", History)],
            deep: true,
            steady: false,
        },
        Folder {
            path: "/recipe",
            files: &[("recipe.rcp", Recipes), ("recipe_a.rcp", Recipes)],
            deep: false,
            steady: false,
        },
    ],
    essential: None,
    ..SCHNEIDER
};

/// The root is a USB stick or an SD card. The manual names the types of its files, but not
/// the files.
pub const DOP100: Profile = Profile {
    brand: Brand::Dop100,
    folders: &[Folder {
        path: "/",
        files: &[
            ("*.csv", History),
            ("*.alm", History),
            ("*.bmp", History),
            ("*.jpg", History),
            ("*.png", History),
        ],
        deep: true,
        steady: false,
    }],
    essential: None,
    ..SCHNEIDER
};
