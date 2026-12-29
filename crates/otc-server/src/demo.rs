//! A small virtual plant to try OTCenter without hardware.

use std::{collections::HashMap, io, net::SocketAddr, sync::Mutex};

use otc_core::{RunMode, ScreenMethod};
use otc_sim::{
    Behavior, Sim,
    modbus::ModbusDevice,
    s7::S7Cpu,
    vnc::{PanelOptions, VncSim},
};
use otc_store::{
    Area, DeviceInput, Placement, ScreenInput, areas, create_area, create_device, devices,
    place_devices, set_area_plan, set_screen, set_setting,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    App,
    api::areas::keep_plan,
    error::{ApiError, ApiResult},
};

enum Unit {
    S7(Sim<S7Cpu>),
    Modbus(Sim<ModbusDevice>),
    Panel(VncSim),
}

/// Running virtual devices by their address, which stays the same between starts.
#[derive(Default)]
pub struct Demo(Mutex<HashMap<String, Unit>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DemoAction {
    Run,
    Stop,
    Fault,
    Clear,
    Disconnect,
    Connect,
    /// Changes the program the way an engineering tool would, without telling OTCenter.
    EditProgram,
    Protect,
    Unprotect,
    /// The VNC server of a panel.
    ScreenOn,
    ScreenOff,
}

struct Spec {
    host: &'static str,
    kind: &'static str,
    model: &'static str,
    name: &'static str,
    tag: &'static str,
    area: usize,
    /// Position on the drawing of its own area, and on the floor plan.
    at: (f64, f64),
    plan: (f64, f64),
}

const AREAS: [&str; 3] = ["Dolum hattı", "Paketleme", "Enerji merkezi"];

/// The virtual panel is not a secret; real passwords are typed in by the user.
const PANEL_PASSWORD: &str = "demo";

const PLANT: [Spec; 7] = [
    Spec {
        host: "127.77.0.11",
        kind: "s7",
        model: "siemens.s7-300.cpu-315-2-pn-dp",
        name: "Dolum PLC",
        tag: "PLC-101",
        area: 0,
        at: (200.0, 200.0),
        plan: (230.0, 480.0),
    },
    Spec {
        host: "127.77.0.12",
        kind: "modbus",
        model: "schneider.m340.bmxp342020",
        name: "Kapaklama PLC",
        tag: "PLC-102",
        area: 0,
        at: (520.0, 200.0),
        plan: (700.0, 480.0),
    },
    Spec {
        host: "127.77.0.13",
        kind: "ping",
        model: "siemens.comfort.tp900",
        name: "Dolum paneli",
        tag: "HMI-103",
        area: 0,
        at: (840.0, 200.0),
        plan: (460.0, 700.0),
    },
    Spec {
        host: "127.77.0.21",
        kind: "s7",
        model: "siemens.s7-300.cpu-317-2-pn-dp",
        name: "Paletleme PLC",
        tag: "PLC-201",
        area: 1,
        at: (200.0, 200.0),
        plan: (1700.0, 470.0),
    },
    Spec {
        host: "127.77.0.22",
        kind: "modbus",
        model: "delta.dvp-es2.dvp32es200r",
        name: "Etiketleme PLC",
        tag: "PLC-202",
        area: 1,
        at: (520.0, 200.0),
        plan: (1250.0, 480.0),
    },
    Spec {
        host: "127.77.0.31",
        kind: "modbus",
        model: "schneider.m580.bmep582040",
        name: "Pano ölçüm PLC",
        tag: "PLC-301",
        area: 2,
        at: (200.0, 200.0),
        plan: (120.0, 1010.0),
    },
    Spec {
        host: "127.77.0.32",
        kind: "modbus",
        model: "generic.gateway.din",
        name: "Kompresör ağ geçidi",
        tag: "GW-302",
        area: 2,
        at: (520.0, 200.0),
        plan: (620.0, 1000.0),
    },
];

/// Listens on the standard port, or on a high one where the system reserves low ports.
async fn bind<W, F>(
    host: &str,
    port: u16,
    make: impl Fn() -> W,
    open: impl Fn(SocketAddr, W) -> F,
) -> io::Result<Sim<W>>
where
    F: Future<Output = io::Result<Sim<W>>>,
{
    let addr = |p: u16| {
        format!("{host}:{p}")
            .parse::<SocketAddr>()
            .map_err(io::Error::other)
    };
    match open(addr(port)?, make()).await {
        Ok(sim) => Ok(sim),
        Err(_) => open(addr(port + 20_000)?, make()).await,
    }
}

async fn launch(spec: &Spec) -> io::Result<(Unit, u16)> {
    Ok(match spec.kind {
        "ping" => {
            let open = async |port: u16| {
                let addr = format!("{}:{port}", spec.host).parse::<SocketAddr>();
                let options = PanelOptions::new(spec.name, PANEL_PASSWORD);
                VncSim::start(addr.map_err(io::Error::other)?, options).await
            };
            let sim = match open(5900).await {
                Ok(sim) => sim,
                Err(_) => open(25900).await?,
            };
            let port = sim.addr.port();
            (Unit::Panel(sim), port)
        }
        "s7" => {
            let sim = bind(spec.host, 102, || S7Cpu::cpu_315(spec.name), Sim::tcp).await?;
            let port = sim.addr.port();
            (Unit::S7(sim), port)
        }
        _ => {
            let make = || {
                let d = ModbusDevice::with_identification(&[
                    (0, "OTCenter"),
                    (1, spec.model),
                    (2, "V1.0"),
                    (4, spec.name),
                ]);
                (0..64).for_each(|i| d.set(i, i * 10));
                d
            };
            let sim = bind(spec.host, 502, make, Sim::tcp).await?;
            let port = sim.addr.port();
            (Unit::Modbus(sim), port)
        }
    })
}

/// Starts the virtual devices. One that cannot start simply appears offline.
pub async fn start(app: &App) -> HashMap<&'static str, u16> {
    let mut ports = HashMap::new();
    for spec in &PLANT {
        match launch(spec).await {
            Ok((unit, port)) => {
                app.demo.0.lock().unwrap().insert(spec.host.into(), unit);
                ports.insert(spec.host, port);
            }
            Err(e) => tracing::warn!("virtual device {} did not start: {e}", spec.name),
        }
    }
    ports
}

/// Creates the demo areas and devices and starts them.
pub async fn install(app: &App) -> ApiResult<()> {
    let exists = app
        .db
        .run(|c| {
            Ok(devices(c)?
                .iter()
                .any(|d| PLANT.iter().any(|s| s.host == d.host)))
        })
        .await?;
    if exists {
        return Err(ApiError::conflict("demo_exists"));
    }
    let ports = start(app).await;
    let plan = keep_plan(app, include_bytes!("../assets/demo-plan.png")).await?;
    let known: Vec<_> = PLANT
        .iter()
        .map(|s| {
            app.library
                .find(s.model)
                .map(|(_, f, m)| (m.id.clone(), f.driver_options.clone()))
        })
        .collect();
    let vault = app.vault.clone();
    app.db
        .run(move |c| {
            let tx = c.transaction()?;
            let plant = match areas(&tx)?.into_iter().find(|a| a.parent_id.is_none()) {
                Some(a) => a,
                None => create_area(&tx, None, "Demo fabrika")?,
            };
            let mut spots = vec![];
            let mut panels = vec![];
            let existing = areas(&tx)?;
            let mut places: Vec<Area> = vec![];
            for name in AREAS {
                places.push(match existing.iter().find(|a| a.name == name) {
                    Some(a) => a.clone(),
                    None => create_area(&tx, Some(&plant.id), name)?,
                });
            }
            for (spec, model) in PLANT.iter().zip(known) {
                let (model_id, options) =
                    model.unwrap_or_else(|| ("generic.plc.compact".into(), Default::default()));
                let d = create_device(
                    &tx,
                    &DeviceInput {
                        area_id: places[spec.area].id.clone(),
                        model_id,
                        name: spec.name.into(),
                        asset_tag: spec.tag.into(),
                        note: String::new(),
                        driver: Some(spec.kind.into()),
                        host: spec.host.into(),
                        port: ports
                            .get(spec.host)
                            .copied()
                            .filter(|_| spec.kind != "ping"),
                        options: if spec.kind == "s7" {
                            options
                        } else {
                            Default::default()
                        },
                        username: String::new(),
                        poll_seconds: 5,
                    },
                )?;
                if spec.kind == "ping" {
                    panels.push((d.id.clone(), ports.get(spec.host).copied()));
                }
                for (area_id, (x, y)) in [(&places[spec.area].id, spec.at), (&plant.id, spec.plan)]
                {
                    spots.push(Placement {
                        area_id: area_id.clone(),
                        device_id: d.id.clone(),
                        x: Some(x),
                        y: Some(y),
                    });
                }
            }
            if plant.plan_image.is_none() {
                set_area_plan(&tx, &plant.id, Some((&plan, 2400.0, 1350.0)))?;
            }
            set_setting(&tx, "demo", &true)?;
            tx.commit()?;
            place_devices(c, &spots)?;
            for (id, port) in panels {
                let screen = ScreenInput {
                    method: ScreenMethod::Vnc,
                    host: String::new(),
                    port,
                    url: String::new(),
                    seats: 3,
                    view_password: Some(PANEL_PASSWORD.into()),
                    control_password: None,
                };
                set_screen(c, &vault, &id, &screen)?;
            }
            Ok(())
        })
        .await?;
    Ok(())
}

/// What the demo panel can do to one virtual device.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct DemoDevice {
    pub host: String,
    pub actions: Vec<DemoAction>,
}

pub fn list(app: &App) -> Vec<DemoDevice> {
    use DemoAction::*;
    let units = app.demo.0.lock().unwrap();
    let mut out: Vec<_> = units
        .iter()
        .map(|(host, unit)| DemoDevice {
            host: host.clone(),
            actions: match unit {
                Unit::S7(_) => vec![
                    Run,
                    Stop,
                    Fault,
                    Clear,
                    EditProgram,
                    Protect,
                    Unprotect,
                    Disconnect,
                    Connect,
                ],
                Unit::Modbus(_) => vec![Disconnect, Connect],
                Unit::Panel(_) => vec![ScreenOff, ScreenOn],
            },
        })
        .collect();
    out.sort_by(|a, b| a.host.cmp(&b.host));
    out
}

pub fn act(app: &App, host: &str, action: DemoAction) -> ApiResult<()> {
    use DemoAction::*;
    let units = app.demo.0.lock().unwrap();
    let unit = units
        .get(host)
        .ok_or_else(|| ApiError::not_found("virtual device"))?;
    match (unit, action) {
        (Unit::S7(s), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::S7(s), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Modbus(s), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::Modbus(s), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Panel(s), ScreenOff) => s.switch_off(),
        (Unit::Panel(s), ScreenOn) => s.switch_on()?,
        (Unit::S7(s), EditProgram) => {
            let current = {
                let state = s.device.state.lock().unwrap();
                state
                    .blocks
                    .iter()
                    .find(|b| b.kind == b'C' && b.number == 1)
                    .map(|b| b.code.clone())
                    .unwrap_or_default()
            };
            // One more network in FC1: A I0.0, = Q0.0 with a counting bit address.
            let bit = (current.len() / 4 % 8) as u8;
            let mut code = current[..current.len().saturating_sub(2)].to_vec();
            code.extend([0xC0 | bit, 0x00, 0xD8 | bit, 0x80, 0x65, 0x00]);
            s.device.edit_block(b'C', 1, &code);
        }
        (Unit::S7(s), action) => {
            let mut state = s.device.state.lock().unwrap();
            match action {
                Run => state.mode = RunMode::Run,
                Stop => state.mode = RunMode::Stop,
                Fault => state.fault = true,
                Clear => state.fault = false,
                Protect => state.read_protected = true,
                _ => state.read_protected = false,
            }
        }
        _ => return Err(ApiError::invalid("invalid_action")),
    }
    Ok(())
}
