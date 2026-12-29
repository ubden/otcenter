//! A Raspberry Pi 4, a Raspberry Pi 5 and an ordinary Debian computer behind a real SSH
//! server. The answers follow the source of `pinctrl` and `gpioinfo`, the documentation
//! of `vcgencmd` and the manual pages of the other commands. No command is run: a line
//! that this computer does not know gets the answer of a shell that finds no program.

mod answers;
mod server;
mod transfer;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Mutex, MutexGuard, PoisonError},
    time::Instant,
};

pub use server::RaspberrySim;
pub use transfer::TransferTrouble;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaspberryModel {
    Pi4,
    Pi5,
    /// A PC without pins and without the tools of the Raspberry Pi.
    Debian,
}

/// What a header pin is set up for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinUse {
    Input,
    Output,
    /// A bus, by the number of the function in the chip and its name.
    Bus(u8, &'static str),
    /// The input stage is off, as on a Pi 5 after a start.
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderPin {
    pub usage: PinUse,
    pub high: bool,
    /// Program or driver that holds the line.
    pub holder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimFile {
    pub bytes: Vec<u8>,
    pub mode: u32,
    pub owner: u32,
    pub modified: u32,
    /// Where a link points to; `bytes` is empty then.
    pub link: Option<String>,
}

/// An answer that replaces the usual one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    pub status: u32,
    pub out: Vec<u8>,
    pub err: String,
}

/// Everything a client asked for, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Received {
    /// A finished attempt to sign in.
    SignIn {
        user: String,
        accepted: bool,
    },
    Command(String),
    Subsystem(String),
    /// A packet of the file transfer; with flags when it opens a file.
    File {
        kind: u8,
        flags: Option<u32>,
    },
    /// A terminal, a shell, forwarding and the like.
    Other(&'static str),
}

pub struct RaspberryState {
    pub model: RaspberryModel,
    pub name: String,
    pub user: String,
    /// `None` switches passwords off.
    pub password: Option<String>,
    /// Public half of an Ed25519 key.
    pub key: Option<[u8; 32]>,
    /// The account runs `tools/raspberry/otcenter-read` and nothing else.
    pub limited: bool,
    /// After a refusal the computer offers no other way to sign in.
    pub one_attempt: bool,
    /// Seed of the host key: another seed is another computer.
    pub host_seed: u8,
    /// GPIO0 to GPIO27.
    pub pins: Vec<HeaderPin>,
    /// Bits of `vcgencmd get_throttled`.
    pub throttled: u32,
    pub supply: f64,
    pub millidegrees: u32,
    pub load: f64,
    pub memory_free_kb: u32,
    pub disk_percent: u8,
    pub root_read_only: bool,
    pub failed_services: Vec<String>,
    pub clock_set: bool,
    pub restart_needed: bool,
    pub started: Instant,
    /// Seconds that the computer had been up when it was made.
    pub uptime_before: u64,
    pub groups: BTreeSet<&'static str>,
    pub absent_programs: BTreeSet<&'static str>,
    pub files: BTreeMap<String, SimFile>,
    pub answers: BTreeMap<String, Answer>,
    /// Commands that start and never end.
    pub unanswered: BTreeSet<String>,
    pub transfer: TransferTrouble,
    pub received: Vec<Received>,
}

/// Folder of the program that the virtual board runs.
pub const PROGRAM_FOLDER: &str = "/home/pi/line";
const KERNEL_DATE: u32 = 1_760_000_000;

pub struct Raspberry {
    state: Mutex<RaspberryState>,
}

impl Raspberry {
    pub fn new(model: RaspberryModel) -> Self {
        let mut state = RaspberryState {
            model,
            name: match model {
                RaspberryModel::Debian => "office-pc".into(),
                _ => "press-line".into(),
            },
            user: "otcenter".into(),
            password: Some("sim-raspberry".into()),
            key: None,
            limited: false,
            one_attempt: false,
            host_seed: 1,
            pins: header(model),
            throttled: 0,
            supply: 5.07,
            millidegrees: 48_212,
            load: 0.18,
            memory_free_kb: 3_100_000,
            disk_percent: 32,
            root_read_only: false,
            failed_services: Vec::new(),
            clock_set: true,
            restart_needed: false,
            started: Instant::now(),
            uptime_before: 86_400,
            groups: BTreeSet::from(["gpio", "video"]),
            absent_programs: BTreeSet::new(),
            files: BTreeMap::new(),
            answers: BTreeMap::new(),
            unanswered: BTreeSet::new(),
            transfer: TransferTrouble::None,
            received: Vec::new(),
        };
        answers::furnish(&mut state);
        let device = Self {
            state: Mutex::new(state),
        };
        device.load_program("1.0.0");
        device
    }

    pub fn state(&self) -> MutexGuard<'_, RaspberryState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// As `ssh-keygen -lf` prints it on the computer.
    pub fn host_key(&self) -> String {
        server::fingerprint(self.state().host_seed)
    }

    /// Level of a header pin. A pin on a bus keeps its function.
    pub fn set_pin(&self, pin: usize, high: bool) {
        if let Some(p) = self.state().pins.get_mut(pin) {
            p.high = high;
        }
    }

    /// The bits for "since the last start" stay when the supply recovers.
    pub fn set_undervoltage(&self, on: bool) {
        let mut state = self.state();
        match on {
            true => {
                state.throttled |= 1 | 1 << 2 | 1 << 16 | 1 << 18;
                state.supply = 4.52;
            }
            false => {
                state.throttled &= !0xf;
                state.supply = 5.07;
            }
        }
    }

    /// Puts another version of the program in its folder.
    pub fn load_program(&self, version: &str) {
        let text = format!(
            "\"\"\"Counts the parts of a press line.\"\"\"\nfrom gpiozero import LED, Button\n\nVERSION = \"{version}\"\nrelay = LED(17)\nsensor = Button(23)\n"
        );
        self.write(&format!("{PROGRAM_FOLDER}/main.py"), text);
    }

    /// Writes a file that everybody may read, a little later than all before it.
    pub fn write(&self, path: &str, bytes: impl Into<Vec<u8>>) {
        let mut state = self.state();
        let latest = state.files.values().map(|f| f.modified).max();
        state.files.insert(
            path.into(),
            SimFile {
                bytes: bytes.into(),
                mode: 0o644,
                owner: 0,
                modified: latest.unwrap_or(KERNEL_DATE) + 1,
                link: None,
            },
        );
    }

    /// Commands, transfer packets and everything else but the sign-ins.
    pub fn requests(&self) -> Vec<Received> {
        let state = self.state();
        let all = state.received.iter();
        all.filter(|r| !matches!(r, Received::SignIn { .. }))
            .cloned()
            .collect()
    }

    pub fn sign_ins(&self) -> usize {
        let state = self.state();
        let all = state.received.iter();
        all.filter(|r| matches!(r, Received::SignIn { .. })).count()
    }
}

/// Pins as the program of the press line sets them up: relay, lamp, two sensors, a bus
/// and the serial line.
fn header(model: RaspberryModel) -> Vec<HeaderPin> {
    let pi5 = model == RaspberryModel::Pi5;
    let bus = |n4, n5, name| PinUse::Bus(if pi5 { n5 } else { n4 }, name);
    (0..28)
        .map(|n| {
            let (usage, high, holder) = match n {
                0 | 1 => (PinUse::Input, true, None),
                2 => (bus(0, 3, "SDA1"), true, None),
                3 => (bus(0, 3, "SCL1"), true, None),
                7 => (PinUse::Output, true, Some("spi0 CS1")),
                8 => (PinUse::Output, true, Some("spi0 CS0")),
                9 => (bus(0, 0, "SPI0_MISO"), false, None),
                10 => (bus(0, 0, "SPI0_MOSI"), false, None),
                11 => (bus(0, 0, "SPI0_SCLK"), false, None),
                14 => (bus(0, 4, "TXD0"), true, None),
                15 => (bus(0, 4, "RXD0"), true, None),
                17 | 27 => (PinUse::Output, false, Some("lg")),
                23 | 24 => (PinUse::Input, false, Some("lg")),
                _ if pi5 => (PinUse::Off, false, None),
                n => (PinUse::Input, n < 9, None),
            };
            HeaderPin {
                usage,
                high,
                holder: holder.map(Into::into),
            }
        })
        .collect()
}
