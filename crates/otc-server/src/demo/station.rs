//! The controllers and the panel of the virtual plant that need nothing but a simulator.

use std::io;

use otc_core::RunMode;
use otc_sim::{
    Behavior, Sim, Wire,
    fatek::FatekPlc,
    fins::FinsPlc,
    modbus_maps::{MapDevice, MapFamily},
    slmp::MelsecCpu,
    umas::ModiconCpu,
    xgt::XgtPlc,
};

use super::{DemoAction, Spec, bind};
use DemoAction::*;

/// A running device, and what the demo panel can do to it.
pub trait Station: Send {
    fn behave(&self, behavior: Behavior);
    fn actions(&self) -> &'static [DemoAction];
    fn act(&self, action: DemoAction);
    /// Moves the machine by half a second.
    fn turn(&self, _step: u32) {}
}

const FULL: &[DemoAction] = &[Run, Stop, Fault, Clear, EditProgram, Disconnect, Connect];
/// For a device whose driver cannot notice another program.
const UNNOTICED: &[DemoAction] = &[Run, Stop, Fault, Clear, Disconnect, Connect];
const QUIET: &[DemoAction] = &[EditProgram, Disconnect, Connect];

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
        _ => None,
    })
}

fn capper() -> ModiconCpu {
    let mut plc = ModiconCpu::m340();
    plc.name = "BMX P34 2020".into();
    plc.state.lock().unwrap().project = "Kapaklama".into();
    plc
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
        match action {
            EditProgram => self.edit_program(),
            // Of a DVP: M1000 is on in RUN, M1065 tells a syntax error.
            Run | Stop => self.set_coil(0x0BE8, action == Run),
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
