//! The controllers and the panel of the virtual plant that need nothing but a simulator.

use std::io;

use jiff::{ToSpan, ZonedDateTime};
use otc_core::RunMode;
use otc_sim::{
    Behavior, Sim, Wire,
    fatek::FatekPlc,
    fins::FinsPlc,
    ftp::{FtpDevice, FtpSim, SimFile},
    modbus_maps::{MapDevice, MapFamily},
    shelly::{self, Shelly},
    slmp::MelsecCpu,
    umas::ModiconCpu,
    xgt::XgtPlc,
};

use super::{DATA_ACCOUNT, DemoAction, FILES_ACCOUNT, Spec, bind, first, wireless};
use DemoAction::*;

/// A running device, and what the demo panel can do to it.
pub trait Station: Send {
    fn behave(&self, behavior: Behavior);
    fn actions(&self) -> &'static [DemoAction];
    fn act(&self, action: DemoAction);
    /// Moves the machine by half a second.
    fn turn(&self, _step: u32) {}
    /// Where the program comes over a protocol of its own.
    fn program_port(&self) -> Option<u16> {
        None
    }
}

const FULL: &[DemoAction] = &[Run, Stop, Fault, Clear, EditProgram, Disconnect, Connect];
/// For a device whose driver cannot notice another program.
const UNNOTICED: &[DemoAction] = &[Run, Stop, Fault, Clear, Disconnect, Connect];
const QUIET: &[DemoAction] = &[EditProgram, Disconnect, Connect];
/// For a device without RUN and STOP.
pub const GADGET: &[DemoAction] = &[Fault, Clear, EditProgram, Disconnect, Connect];

/// What differs between the simulators.
trait Machine: Wire {
    fn actions(&self) -> &'static [DemoAction];
    fn act(&self, action: DemoAction);
    fn turn(&self, _step: u32) {}
}

impl<M: Machine> Station for Sim<M> {
    fn behave(&self, behavior: Behavior) {
        self.set_behavior(behavior);
    }

    fn actions(&self) -> &'static [DemoAction] {
        self.device.actions()
    }

    fn act(&self, action: DemoAction) {
        self.device.act(action);
    }

    fn turn(&self, step: u32) {
        self.device.turn(step);
    }
}

/// Starts the simulator for a driver, on the port where that driver looks for it.
pub async fn launch(spec: &Spec) -> io::Result<Option<(Box<dyn Station>, u16)>> {
    // An FX5 has no port of its own for SLMP; this one is taken from the example in its manual.
    let port = otc_drivers::by_id(spec.kind).map_or(0, |d| d.info().default_port);
    let port = if port == 0 { 5007 } else { port };
    macro_rules! start {
        ($make:expr) => {
            start!($make, Sim::tcp)
        };
        ($make:expr, $open:expr) => {{
            let sim = bind(spec.host, port, $make, $open).await?;
            let port = sim.addr.port();
            Some((Box::new(sim) as Box<dyn Station>, port))
        }};
    }
    Ok(match spec.kind {
        "slmp" => start!(MelsecCpu::fx5u),
        "fins" => start!(FinsPlc::cp1l, Sim::udp),
        "fatek" => start!(FatekPlc::fbs_20mc),
        "xgt" => start!(XgtPlc::xbc),
        "umas" => start!(capper),
        "delta-dvp" => start!(labeller),
        "weintek" => start!(MapDevice::weintek),
        "shelly" => start!(cabinet_fan),
        wireless::INSTALLATION => Some(wireless::launch(spec).await?),
        _ => None,
    })
}

/// A controller that shows its state in registers and keeps its program in files.
pub struct WithFiles {
    state: Sim<MapDevice>,
    files: FtpSim,
}

pub async fn with_files(spec: &Spec, certificate: &str, key: &str) -> io::Result<(WithFiles, u16)> {
    let state = bind(spec.host, 502, MapDevice::m241, Sim::tcp).await?;
    let files = first(spec.host, 21, async |addr| {
        let device = FtpDevice::m241(certificate, key)?;
        {
            let mut state = device.state();
            (state.user, state.password) = (FILES_ACCOUNT.0.into(), FILES_ACCOUNT.1.into());
        }
        FtpSim::start(addr, device).await
    })
    .await?;
    let port = state.addr.port();
    Ok((WithFiles { state, files }, port))
}

impl Station for WithFiles {
    fn behave(&self, behavior: Behavior) {
        self.state.set_behavior(behavior);
        self.files.set_behavior(behavior);
    }

    fn actions(&self) -> &'static [DemoAction] {
        FULL
    }

    fn act(&self, action: DemoAction) {
        self.state.device.act(action);
        if action == EditProgram {
            let path = "/usr/App/Application.app";
            let mut program = (self.files.device.state().files)
                .get(path)
                .map(|f| f.bytes.clone())
                .unwrap_or_default();
            program.push(0);
            self.files.device.edit_file(path, &program);
        }
    }

    fn program_port(&self) -> Option<u16> {
        Some(self.files.addr.port())
    }
}

/// A panel with recipes for a syrup mixer. It writes a line into the log of the day every ten
/// seconds and keeps the logs of three days.
pub struct DataPanel(FtpSim);

const RECIPE: &str = "/RECIPE/surup.csv";
const LOGS: &str = "/HISTORY/";

pub async fn data_panel(spec: &Spec) -> io::Result<(DataPanel, u16)> {
    let sim = first(spec.host, 21, async |addr| {
        let device = FtpDevice::dop100();
        {
            let mut state = device.state();
            (state.user, state.password) = (DATA_ACCOUNT.0.into(), DATA_ACCOUNT.1.into());
            state.files.clear();
        }
        FtpSim::start(addr, device).await
    })
    .await?;
    let port = sim.addr.port();
    let panel = DataPanel(sim);
    let now = ZonedDateTime::now();
    panel.write(
        RECIPE,
        &now,
        "No;Ürün;Şeker (kg);Su (L);Sıcaklık (°C);Süre (dk)\r\n\
         1;Limon;120;400;65;20\r\n2;Portakal;135;390;68;22\r\n3;Vişne;150;380;70;25\r\n",
    );
    panel.write(
        "/RECIPE/yikama.csv",
        &now,
        "Adım;Süre (dk)\r\nSu;5\r\nKostik;12\r\nDurulama;8\r\n",
    );
    for days in [2, 1] {
        let day = &now - days.days();
        let path = format!("{LOGS}{}.csv", day.strftime("%Y%m%d"));
        panel.write(
            &path,
            &day,
            &(0..60).map(|n| measured(&day, n)).collect::<String>(),
        );
    }
    Ok((panel, port))
}

/// Time, temperature in the vessel and level.
fn measured(at: &ZonedDateTime, step: u32) -> String {
    let place = step % 40;
    let (tenths, level) = (640 + place.min(40 - place) * 2, 20 + place * 2);
    format!(
        "{};{},{};{level}\r\n",
        at.strftime("%H:%M:%S"),
        tenths / 10,
        tenths % 10
    )
}

impl DataPanel {
    fn write(&self, path: &str, at: &ZonedDateTime, text: &str) {
        let date = [at.month(), at.day(), at.hour(), at.minute()].map(|n| n as u8);
        let file = SimFile {
            bytes: text.into(),
            date,
            announced: None,
        };
        self.0.device.state().files.insert(path.into(), file);
    }

    fn read(&self, path: &str) -> String {
        let state = self.0.device.state();
        let bytes = state.files.get(path).map(|f| f.bytes.clone());
        String::from_utf8(bytes.unwrap_or_default()).unwrap_or_default()
    }
}

impl Station for DataPanel {
    fn behave(&self, behavior: Behavior) {
        self.0.set_behavior(behavior);
    }

    // The state comes from a ping, which this computer answers by itself.
    fn actions(&self) -> &'static [DemoAction] {
        &[EditRecipe]
    }

    /// Two degrees more for the lemon syrup, and back to the start in the end.
    fn act(&self, _: DemoAction) {
        let old = self.read(RECIPE);
        let line = old
            .lines()
            .find(|l| l.starts_with("1;"))
            .unwrap_or_default();
        let degrees = line
            .split(';')
            .nth(4)
            .and_then(|n| n.parse().ok())
            .unwrap_or(65);
        let next = if degrees >= 75 { 65 } else { degrees + 2 };
        let new = old.replace(line, &format!("1;Limon;120;400;{next};20"));
        self.write(RECIPE, &ZonedDateTime::now(), &new);
    }

    fn turn(&self, step: u32) {
        if step % 20 != 0 {
            return;
        }
        let now = ZonedDateTime::now();
        let path = format!("{LOGS}{}.csv", now.strftime("%Y%m%d"));
        self.write(
            &path,
            &now,
            &(self.read(&path) + &measured(&now, step / 20)),
        );
        let mut state = self.0.device.state();
        let logs: Vec<_> = state
            .files
            .keys()
            .filter(|p| p.starts_with(LOGS))
            .cloned()
            .collect();
        for old in logs.iter().rev().skip(3) {
            state.files.remove(old);
        }
    }
}

fn capper() -> ModiconCpu {
    let mut plc = ModiconCpu::m340();
    plc.name = "BMX P34 2020".into();
    plc.state.lock().unwrap().project = "Kapaklama".into();
    plc
}

/// A relay on the rail that runs the fan of a cabinet.
fn cabinet_fan() -> Shelly {
    let mut fan = shelly::Device::fan_relay(None);
    fan.id = "shellypro1pm-441793a1b2c4";
    fan.model = "SPSW-201PE16EU";
    fan.application = "Pro1PM";
    fan.moving = true;
    Shelly::new(fan)
}

/// A DVP32ES2 with its 16 inputs and 16 outputs.
fn labeller() -> MapDevice {
    let plc = MapDevice::dvp();
    // Program capacity and sum, then the numbers of inputs and outputs.
    plc.set(0x13EA, &[15_872, 0x51C4]);
    plc.set(0x1476, &[16, 16]);
    plc
}

/// A machine whose cylinders go out one after the other and come back the same way. Each has
/// a sensor at its back and one at its front; the last output is the green lamp.
fn cylinders(step: u32, inputs: u32, outputs: u32) -> (u32, u32) {
    let count = (inputs / 2).min(outputs - 1);
    let place = step % (2 * count + 2);
    let is_out = |i: u32, place: u32| (i + 1..=i + count).contains(&place);
    let (mut sensors, mut valves) = (0, 1 << (outputs - 1));
    for i in 0..count {
        let (now, before) = (is_out(i, place), is_out(i, place.saturating_sub(1)));
        valves |= u32::from(now) << i;
        sensors |= u32::from(!now && !before) << (2 * i);
        sensors |= u32::from(now && before) << (2 * i + 1);
    }
    (sensors, valves)
}

/// Writes the lowest bits of `word` to the points from the first one on.
fn spread(points: &mut [bool], word: u32) {
    for (n, point) in (0..32).zip(points) {
        *point = word >> n & 1 == 1;
    }
}

impl Machine for MelsecCpu {
    fn actions(&self) -> &'static [DemoAction] {
        UNNOTICED
    }

    fn act(&self, action: DemoAction) {
        match action {
            Run => self.set_mode(RunMode::Run),
            Stop => self.set_mode(RunMode::Stop),
            // A battery that runs low.
            Fault => self.raise(0x1090),
            _ => {
                let mut s = self.state.lock().unwrap();
                s.sm[..2].fill(false);
                s.sd[..26].fill(0);
            }
        }
    }

    fn turn(&self, step: u32) {
        let mut s = self.state.lock().unwrap();
        let (inputs, outputs) = match s.sd[203] {
            0 => cylinders(step, 16, 16),
            _ => return s.y.fill(false),
        };
        spread(&mut s.x, inputs);
        spread(&mut s.y, outputs);
    }
}

impl Machine for Shelly {
    fn actions(&self) -> &'static [DemoAction] {
        GADGET
    }

    fn act(&self, action: DemoAction) {
        self.with(|fan| match action {
            Fault => fan.overheat(),
            EditProgram => fan.scripts[0].code.push_str("// Yeni ayar\n"),
            _ => fan.recover(),
        });
    }
}

impl Machine for FinsPlc {
    fn actions(&self) -> &'static [DemoAction] {
        FULL
    }

    fn act(&self, action: DemoAction) {
        if action == EditProgram {
            let old = self.state.lock().unwrap().program[600];
            return self.edit_program(600, &[old.wrapping_add(1)]);
        }
        let mut s = self.state.lock().unwrap();
        match action {
            Run => s.mode = 4,
            Stop => s.mode = 0,
            Fault => {
                (s.non_fatal, s.error_code) = (0x8000, 0x410C);
                s.message = "FILM BITTI".into();
            }
            _ => {
                (s.fatal, s.non_fatal, s.error_code) = (0, 0, 0);
                s.message.clear();
            }
        }
    }

    /// Twelve inputs in word 0, eight outputs in word 100.
    fn turn(&self, step: u32) {
        let mut s = self.state.lock().unwrap();
        if s.mode == 0 {
            s.cio[100] = 0;
            return;
        }
        let (inputs, outputs) = cylinders(step, 12, 8);
        (s.cio[0], s.cio[100]) = (inputs as u16, outputs as u16);
    }
}

impl Machine for FatekPlc {
    fn actions(&self) -> &'static [DemoAction] {
        UNNOTICED
    }

    fn act(&self, action: DemoAction) {
        match action {
            Run => self.set_running(true),
            Stop => self.set_running(false),
            // Battery low.
            Fault => self.state.lock().unwrap().status |= 1 << 1,
            _ => self.state.lock().unwrap().status &= 1,
        }
    }

    fn turn(&self, step: u32) {
        let mut s = self.state.lock().unwrap();
        if s.status & 1 == 0 {
            return s.y.fill(false);
        }
        let (inputs, outputs) = cylinders(step, 12, 8);
        spread(&mut s.x, inputs);
        spread(&mut s.y, outputs);
    }
}

impl Machine for XgtPlc {
    fn actions(&self) -> &'static [DemoAction] {
        FULL
    }

    fn act(&self, action: DemoAction) {
        match action {
            Run => self.set_mode(RunMode::Run),
            Stop => self.set_mode(RunMode::Stop),
            EditProgram => self.edit_program(),
            // Program error.
            Fault => self.state.lock().unwrap().errors = 1 << 12,
            _ => self.state.lock().unwrap().errors = 0,
        }
    }

    /// Eighteen inputs from P0000 and twelve outputs from P0040.
    fn turn(&self, step: u32) {
        let mut s = self.state.lock().unwrap();
        if s.mode != 1 {
            s.p[4] = 0;
            return;
        }
        let (inputs, outputs) = cylinders(step, 18, 12);
        s.p[..2].copy_from_slice(&[inputs as u16, (inputs >> 16) as u16]);
        s.p[4] = outputs as u16;
    }
}

impl Machine for ModiconCpu {
    fn actions(&self) -> &'static [DemoAction] {
        QUIET
    }

    fn act(&self, _: DemoAction) {
        self.save_project();
    }
}

impl Machine for MapDevice {
    fn actions(&self) -> &'static [DemoAction] {
        match self.family {
            MapFamily::Dvp => FULL,
            _ => QUIET,
        }
    }

    fn act(&self, action: DemoAction) {
        match (self.family, action) {
            (_, EditProgram) => self.edit_program(),
            // State, stored program, cause of the last stop and last error of the program: the
            // switch at the front, and a division by zero.
            (MapFamily::M2x1, Stop) => self.set(60_012, &[1, 0xFFFF, 0x0C, 0]),
            (MapFamily::M2x1, Fault) => self.set(60_012, &[4, 0xFFFF, 3, 0x0102]),
            (MapFamily::M2x1, _) => self.set(60_012, &[2, 0xFFFF, 4, 0]),
            // Of a DVP: M1000 is on in RUN, M1065 tells a syntax error.
            (_, Run | Stop) => self.set_coil(0x0BE8, action == Run),
            _ => self.set_coil(0x0C29, action == Fault),
        }
    }

    fn turn(&self, step: u32) {
        if self.family != MapFamily::Dvp {
            return;
        }
        let running = self.memory().coils[&0x0BE8];
        let (inputs, outputs) = labelling(step);
        for n in 0..16 {
            if running {
                let on = inputs >> n & 1 == 1;
                self.memory().discrete.insert(0x0400 + n, on);
            }
            self.set_coil(0x0500 + n, running && outputs >> n & 1 == 1);
        }
    }
}

/// A labelling machine in cycles of six seconds, with a second lane half a cycle later.
fn labelling(step: u32) -> (u16, u16) {
    let bit = |on: bool, n: u8| u16::from(on) << n;
    let lane = |step: u32| {
        let place = step % 12;
        let inputs = bit((2..5).contains(&place), 0) // bottle in front of the station
            | bit((5..9).contains(&place), 1) // bottle in the station
            | bit(place == 7, 2) // mark on the label tape
            | bit(place > 9, 3); // bottle behind the station
        let outputs = bit(!(6..8).contains(&place), 0) // belt
            | bit((5..8).contains(&place), 1) // label motor
            | bit((7..9).contains(&place), 2); // pressing roller
        (inputs, outputs)
    };
    let ((in_1, out_1), (in_2, out_2)) = (lane(step), lane(step.wrapping_add(6)));
    let always = bit(true, 14) | bit(true, 15); // guard closed, main switch
    (
        in_1 | in_2 << 8 | always,
        out_1 | out_2 << 8 | bit(true, 15),
    ) // green lamp
}
