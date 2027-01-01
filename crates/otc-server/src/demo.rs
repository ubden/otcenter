//! A small virtual plant to try OTCenter without hardware.

mod board;
mod station;
mod wireless;

use std::{collections::HashMap, io, net::SocketAddr, sync::Mutex, time::Duration};

use otc_core::{RunMode, ScreenMethod};
use otc_sim::{
    Behavior, Sim,
    enip::EnipDevice,
    modbus::ModbusDevice,
    mqtt::{
        FULL_TOPIC, LoadTrouble, MqttBroker, NodePace, NodePin, NodeState, Rules, TasmotaState,
        VirtualNode, VirtualTasmota,
    },
    node_red::{NodeRed, NodeSet, Runtime},
    raspberry::{PROGRAM_FOLDER, Raspberry, RaspberryModel, RaspberrySim},
    s7::S7Cpu,
    siemens_web::{self, WebCpu},
    tls::TlsFront,
    vnc::{PanelOptions, VncSim},
};
use otc_store::{
    Area, DataWayInput, DeviceInput, Placement, ProgramWay, ScreenInput, Way, areas, create_area,
    create_device, devices, place_devices, replace_driver, replace_model, set_area_plan,
    set_data_port, set_data_way, set_device_secret, set_port, set_program_port, set_screen,
    set_setting, setting,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use station::Station;

use crate::{
    App,
    api::areas::keep_plan,
    cards,
    error::{ApiError, ApiResult},
    network::{Certificate, kept_certificate},
    pins,
};

enum Unit {
    Station(Box<dyn Station>),
    S7(Sim<S7Cpu>),
    Modbus(Sim<ModbusDevice>),
    Logix(Sim<EnipDevice>),
    /// A controller and the encryption of its web server.
    Web(
        Sim<WebCpu>,
        #[expect(dead_code, reason = "runs until it is dropped")] TlsFront,
    ),
    Panel(VncSim),
    /// A board and the broker it reports to. Both stop when they are dropped.
    Node(
        VirtualNode,
        #[expect(dead_code, reason = "runs until it is dropped")] MqttBroker,
    ),
    Switch(VirtualTasmota, MqttBroker),
    Computer(RaspberrySim),
    /// With the modules that a fault takes away.
    Flows(Sim<NodeRed>, Vec<NodeSet>),
}

/// Running virtual devices by their address, which stays the same between starts.
#[derive(Default)]
pub struct Demo(Mutex<HashMap<String, Unit>>);

impl Demo {
    pub fn has(&self, host: &str) -> bool {
        self.0.lock().unwrap().contains_key(host)
    }
}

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
    /// As if somebody had changed a value at the panel.
    EditRecipe,
    Protect,
    Unprotect,
    /// The board has no room for a new program.
    RefuseLoad,
    /// A new program does not hold, and the board goes back to its old one.
    FallBack,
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

const AREAS: [&str; 4] = [
    "Dolum hattı",
    "Paketleme",
    "Enerji merkezi",
    "Kartlar ve bilgisayarlar",
];

/// Setting with the number of virtual devices that were created. A plant from an older
/// version gets the new ones once; devices that somebody removed do not come back.
const CREATED: &str = "demo_devices";
const FIRST_PLANT: usize = 7;
/// Stands in for a model that the library does not have.
const PLAIN_MODEL: &str = "generic.plc.compact";
/// What older versions used for the brands that had no driver of their own.
const PLAIN_DRIVER: &str = "modbus";

/// The virtual panel is not a secret; real passwords are typed in by the user.
const PANEL_PASSWORD: &str = "demo";

/// Accounts of the virtual computers. They exist only on this machine.
const PI_ACCOUNT: (&str, &str) = ("otcenter", "sim-raspberry");
const FLOWS_ACCOUNT: (&str, &str) = ("izleme", "demo");
const CPU_ACCOUNT: (&str, &str) = ("izleme", "sim-s7-1500");
const FILES_ACCOUNT: (&str, &str) = ("otc-oku", "sim-m241");
const DATA_ACCOUNT: (&str, &str) = ("uploadhis", "sim-dop100");
/// Setting with the certificate of the virtual controllers that have one.
const CPU_CERTIFICATE: &str = "demo_certificate";
const NODE_NAME: &str = "dolum-1";
const SWITCH_NAME: &str = "pompa";

/// Stands for the memory card of the virtual panel.
const TRIAL_CARD: &str = "Deneme kartı (Dolum paneli)";

/// Where all of them live.
pub const NETWORK: &str = "127.77.0.0/26";

const PLANT: [Spec; 26] = [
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
        kind: "umas",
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
        kind: "delta-dvp",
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
    Spec {
        host: "127.77.0.41",
        kind: "otc-node",
        model: "espressif.esp32.devkitc-v4",
        name: "Dolum ölçüm kartı",
        tag: "ESP-401",
        area: 3,
        at: (200.0, 200.0),
        plan: (1000.0, 450.0),
    },
    Spec {
        host: "127.77.0.42",
        kind: "tasmota-mqtt",
        model: "nodemcu.devkit.v3",
        name: "Pompa röle kartı",
        tag: "ESP-402",
        area: 3,
        at: (520.0, 200.0),
        plan: (400.0, 990.0),
    },
    Spec {
        host: "127.77.0.43",
        kind: "raspberry",
        model: "raspberry-pi.pi-4.model-b",
        name: "Pres sayaç bilgisayarı",
        tag: "PI-403",
        area: 3,
        at: (840.0, 200.0),
        plan: (1480.0, 700.0),
    },
    Spec {
        host: "127.77.0.44",
        kind: "node-red",
        model: "openjs.node-red.runtime",
        name: "Dolum akışları",
        tag: "NR-404",
        area: 3,
        at: (1160.0, 200.0),
        plan: (930.0, 700.0),
    },
    Spec {
        host: "127.77.0.23",
        kind: "siemens-web",
        model: "siemens.s7-1500.cpu-1516-3",
        name: "Koli PLC",
        tag: "PLC-203",
        area: 1,
        at: (840.0, 200.0),
        plan: (1920.0, 700.0),
    },
    Spec {
        host: "127.77.0.24",
        kind: "cip",
        model: "rockwell.compactlogix-5370.l24er-qb1b",
        name: "Streç PLC",
        tag: "PLC-204",
        area: 1,
        at: (1160.0, 200.0),
        plan: (1700.0, 1000.0),
    },
    Spec {
        host: "127.77.0.14",
        kind: "slmp",
        model: "mitsubishi.iq-f.fx5u-32m",
        name: "Şişe yıkama PLC",
        tag: "PLC-104",
        area: 0,
        at: (1160.0, 200.0),
        plan: (900.0, 200.0),
    },
    Spec {
        host: "127.77.0.25",
        kind: "fins",
        model: "omron.cp1l.el20dr-d",
        name: "Film sarma PLC",
        tag: "PLC-205",
        area: 1,
        at: (200.0, 440.0),
        plan: (1740.0, 280.0),
    },
    Spec {
        host: "127.77.0.26",
        kind: "weintek",
        model: "weintek.ie.mt8071ie",
        name: "Paketleme paneli",
        tag: "HMI-206",
        area: 1,
        at: (520.0, 440.0),
        plan: (1300.0, 200.0),
    },
    Spec {
        host: "127.77.0.33",
        kind: "xgt",
        model: "ls.xbc.xbc-dr30e",
        name: "Kompresör PLC",
        tag: "PLC-303",
        area: 2,
        at: (840.0, 200.0),
        plan: (240.0, 1180.0),
    },
    Spec {
        host: "127.77.0.34",
        kind: "fatek",
        model: "fatek.fbs.fbs-20ma",
        name: "Su arıtma PLC",
        tag: "PLC-304",
        area: 2,
        at: (1160.0, 200.0),
        plan: (600.0, 1190.0),
    },
    Spec {
        host: "127.77.0.27",
        kind: FILES_BESIDE,
        model: "schneider.m241.tm241ce24t",
        name: "Tartım PLC",
        tag: "PLC-207",
        area: 1,
        at: (840.0, 440.0),
        plan: (2050.0, 1000.0),
    },
    Spec {
        host: "127.77.0.35",
        kind: "shelly",
        model: "shelly.pro.1pm",
        name: "Pano fanı",
        tag: "RL-305",
        area: 2,
        at: (200.0, 440.0),
        plan: (200.0, 800.0),
    },
    Spec {
        host: "127.77.0.45",
        kind: wireless::INSTALLATION,
        model: "zigbee2mqtt.bridge.runtime",
        name: "Zigbee ağı",
        tag: "ZB-405",
        area: 3,
        at: (200.0, 440.0),
        plan: (950.0, 1150.0),
    },
    Spec {
        host: "127.77.0.45",
        kind: wireless::SENSOR,
        model: "aqara.sensor.wsdcgq11lm",
        name: wireless::COLD_STORE,
        tag: "TT-208",
        area: 1,
        at: (1160.0, 440.0),
        plan: (1560.0, 1180.0),
    },
    Spec {
        host: "127.77.0.45",
        kind: wireless::SENSOR,
        model: "aqara.sensor.mccgq11lm",
        name: wireless::CABINET_DOOR,
        tag: "ZS-306",
        area: 2,
        at: (520.0, 440.0),
        plan: (770.0, 910.0),
    },
    Spec {
        host: "127.77.0.45",
        kind: wireless::SENSOR,
        model: "sonoff.zigbee-sensor.snzb-05p",
        name: wireless::LEAK,
        tag: "LS-307",
        area: 2,
        at: (840.0, 440.0),
        plan: (820.0, 980.0),
    },
    Spec {
        host: "127.77.0.45",
        kind: wireless::SENSOR,
        model: "nous.zigbee-plug.a1z",
        name: wireless::PLUG,
        tag: "PW-209",
        area: 1,
        at: (200.0, 680.0),
        plan: (1510.0, 430.0),
    },
    Spec {
        host: "127.77.0.28",
        kind: DATA_PANEL,
        model: "delta.dop-107.dop-107eg",
        name: "Şurup paneli",
        tag: "HMI-210",
        area: 1,
        at: (520.0, 680.0),
        plan: (1880.0, 1180.0),
    },
];

/// A panel that answers a ping and hands out its recipes and logs over FTP.
const DATA_PANEL: &str = "data-panel";

impl Spec {
    fn driver(&self) -> &'static str {
        match self.kind {
            DATA_PANEL => "ping",
            kind => kind,
        }
    }
}

/// The driver of the controller that hands out its program as files, over another protocol.
const FILES_BESIDE: &str = "schneider-m2x1";

/// Settings that the driver of a virtual device needs besides its address.
fn options(spec: &Spec, certificate: &str) -> Vec<(String, String)> {
    let of = |list: &[(&str, &str)]| {
        list.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    };
    match spec.kind {
        // As if one module with 16 inputs and 16 outputs were fitted.
        "s7" => of(&[(pins::OPTION, "I0.0:16, Q0.0:16")]),
        "otc-node" => of(&[("device", NODE_NAME)]),
        "tasmota-mqtt" => of(&[("device", SWITCH_NAME)]),
        "siemens-web" => of(&[("tls_sha256", certificate)]),
        wireless::INSTALLATION => of(&[("backup", "on")]),
        wireless::SENSOR => of(&[("device", wireless::address(spec.name))]),
        "raspberry" => of(&[
            ("host_key", &Raspberry::new(RaspberryModel::Pi4).host_key()),
            ("folders", PROGRAM_FOLDER),
        ]),
        _ => vec![],
    }
}

fn account(spec: &Spec) -> Option<(&'static str, &'static str)> {
    match spec.kind {
        "raspberry" => Some(PI_ACCOUNT),
        "node-red" => Some(FLOWS_ACCOUNT),
        "siemens-web" => Some(CPU_ACCOUNT),
        _ => None,
    }
}

/// The board on the filling station: an ESP32 with sensors, valves and an I2C display.
fn station_board() -> NodeState {
    NodeState {
        chip: "esp32",
        revision: Some(301),
        pins: vec![
            NodePin::digital("GPIO32", "in", false, "Şişe sensörü"),
            NodePin::digital("GPIO33", "in", true, "Kapak"),
            NodePin::digital("GPIO27", "in", false, "Çıkış sensörü"),
            NodePin::analog("GPIO34", "mV", 1650.0, "Basınç"),
            NodePin::analog("GPIO35", "mV", 900.0, "Seviye"),
            NodePin::digital("GPIO16", "out", false, "Bant"),
            NodePin::digital("GPIO17", "out", false, "Vana"),
            NodePin::digital("GPIO25", "out", true, "Yeşil lamba"),
            NodePin::digital("GPIO26", "out", false, "Damla tutucu"),
            NodePin::silent("GPIO21", "other", "I2C SDA"),
            NodePin::silent("GPIO22", "other", "I2C SCL"),
        ],
        ..NodeState::filling()
    }
}

/// Listens on the standard port, or on a high one where the system reserves low ports or
/// another plant runs on this computer.
async fn bind<W, F>(
    host: &str,
    port: u16,
    make: impl Fn() -> W,
    open: impl Fn(SocketAddr, W) -> F,
) -> io::Result<Sim<W>>
where
    F: Future<Output = io::Result<Sim<W>>>,
{
    first(host, port, |addr| open(addr, make())).await
}

/// Opens on the first port that the system gives away.
async fn first<T, F>(host: &str, port: u16, open: impl Fn(SocketAddr) -> F) -> io::Result<T>
where
    F: Future<Output = io::Result<T>>,
{
    let addr = |p: u16| {
        format!("{host}:{p}")
            .parse::<SocketAddr>()
            .map_err(io::Error::other)
    };
    for port in [port, port + 20_000] {
        if let Ok(it) = open(addr(port)?).await {
            return Ok(it);
        }
    }
    open(addr(0)?).await
}

async fn launch(
    spec: &Spec,
    (certificate, key): &(Certificate, String),
) -> io::Result<(Unit, u16)> {
    if let Some((station, port)) = station::launch(spec).await? {
        return Ok((Unit::Station(station), port));
    }
    if spec.kind == FILES_BESIDE {
        let (station, port) = station::with_files(spec, &certificate.pem, key).await?;
        return Ok((Unit::Station(Box::new(station)), port));
    }
    if spec.kind == DATA_PANEL {
        let (station, port) = station::data_panel(spec).await?;
        return Ok((Unit::Station(Box::new(station)), port));
    }
    let broker = || first(spec.host, 1883, |a| MqttBroker::start(a, Rules::default()));
    Ok(match spec.kind {
        "otc-node" => {
            let broker = broker().await?;
            let pace = NodePace {
                health: Duration::from_secs(5),
                ..NodePace::default()
            };
            let node = VirtualNode::start(broker.addr, NODE_NAME, None, station_board(), pace);
            let port = broker.addr.port();
            (Unit::Node(node, broker), port)
        }
        "tasmota-mqtt" => {
            let broker = broker().await?;
            let state = TasmotaState {
                module: "Generic",
                moving: true,
                ..TasmotaState::relay_box()
            };
            let board = VirtualTasmota::start(broker.addr, SWITCH_NAME, FULL_TOPIC, None, state);
            let port = broker.addr.port();
            (Unit::Switch(board, broker), port)
        }
        "raspberry" => {
            let open = |a| RaspberrySim::start(a, Raspberry::new(RaspberryModel::Pi4));
            let sim = first(spec.host, 22, open).await?;
            let port = sim.addr.port();
            (Unit::Computer(sim), port)
        }
        "node-red" => {
            let (user, password) = FLOWS_ACCOUNT;
            let make = || NodeRed::new(Runtime::filling_line(user, password));
            let sim = bind(spec.host, 1880, make, Sim::tcp).await?;
            let port = sim.addr.port();
            (Unit::Flows(sim, vec![]), port)
        }
        "ping" => {
            let open = |a| VncSim::start(a, PanelOptions::new(spec.name, PANEL_PASSWORD));
            let sim = first(spec.host, 5900, open).await?;
            let port = sim.addr.port();
            (Unit::Panel(sim), port)
        }
        "siemens-web" => {
            let (user, password) = CPU_ACCOUNT;
            let state = siemens_web::State::new(siemens_web::Family::S71500, 42);
            let state = state.with_user(user, password, &["read_diagnostics", "backup_plc"]);
            let cpu = Sim::tcp(([127, 0, 0, 1], 0), WebCpu::new(state)).await?;
            let open = |a| TlsFront::start(a, cpu.addr, &certificate.pem, key);
            let front = first(spec.host, 443, open).await?;
            let port = front.addr.port();
            (Unit::Web(cpu, front), port)
        }
        "cip" => {
            let sim = bind(spec.host, 44818, EnipDevice::compactlogix, Sim::tcp).await?;
            let port = sim.addr.port();
            (Unit::Logix(sim), port)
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

/// The ports of the virtual devices, and the certificate of the controller that has one.
struct Started {
    ports: HashMap<&'static str, u16>,
    /// Where a program comes over a second protocol.
    program_ports: HashMap<&'static str, u16>,
    /// Where a panel hands out its files.
    data_ports: HashMap<&'static str, u16>,
    certificate: String,
}

/// Starts the virtual devices. One that cannot start simply appears offline.
async fn start(app: &App) -> ApiResult<Started> {
    let papers = kept_certificate(app, CPU_CERTIFICATE, "PLC-203").await?;
    let (mut ports, mut program_ports) = (HashMap::new(), HashMap::new());
    let mut data_ports = HashMap::new();
    // What stands behind the wireless installation is started with it.
    for spec in PLANT.iter().filter(|s| s.kind != wireless::SENSOR) {
        match launch(spec, &papers).await {
            Ok((unit, port)) => {
                if let Unit::Station(station) = &unit
                    && let Some(port) = station.program_port()
                {
                    program_ports.insert(spec.host, port);
                }

                app.demo.0.lock().unwrap().insert(spec.host.into(), unit);
                match spec.kind {
                    DATA_PANEL => data_ports.insert(spec.host, port),
                    _ => ports.insert(spec.host, port),
                };
            }
            Err(e) => tracing::warn!("virtual device {} did not start: {e}", spec.name),
        }
    }
    tokio::spawn(operate(app.clone()));
    tokio::spawn(board::introduce(app.clone()));
    cards::offer_trial(app, TRIAL_CARD).await;
    Ok(Started {
        ports,
        program_ports,
        data_ports,
        certificate: papers.0.fingerprint,
    })
}

/// Starts the plant of an existing installation, with the devices this version adds to it.
pub async fn resume(app: &App) {
    let started = match start(app).await {
        Ok(started) => started,
        Err(e) => {
            tracing::warn!("the virtual plant did not start: {e:?}");
            return;
        }
    };
    if let Err(e) = follow(app, &started).await {
        tracing::warn!("cannot store the ports of the virtual devices: {e:?}");
    }
    let created = app.db.run(|c| setting::<usize>(c, CREATED)).await;
    let created = created.ok().flatten().unwrap_or(FIRST_PLANT);
    if created < PLANT.len() {
        let grown = match renew(app).await {
            Ok(()) => create(app, &started, created, None).await,
            e => e,
        };
        if let Err(e) = grown {
            tracing::warn!("cannot add the new virtual devices: {e:?}");
        }
    }
    board::prepare(app).await;
}

/// The virtual devices may stand on other ports than at the last start.
async fn follow(app: &App, started: &Started) -> ApiResult<()> {
    let (ports, program_ports) = (started.ports.clone(), started.program_ports.clone());
    let data_ports = started.data_ports.clone();
    app.db
        .run(move |c| {
            for (host, port) in ports {
                set_port(c, host, port)?;
            }
            for (host, port) in program_ports {
                set_program_port(c, host, port)?;
            }
            for (host, port) in data_ports {
                set_data_port(c, host, port)?;
            }
            Ok(())
        })
        .await?;
    Ok(())
}

/// Gives the devices of an older version the model and the driver that came since. Only once,
/// so that what a person chooses later stays.
async fn renew(app: &App) -> ApiResult<()> {
    let drawn: Vec<_> = PLANT
        .iter()
        .filter(|s| app.library.find(s.model).is_some())
        .collect();
    app.db
        .run(move |c| {
            for spec in drawn {
                replace_model(c, spec.host, PLAIN_MODEL, spec.model)?;
                replace_driver(c, spec.host, PLAIN_DRIVER, spec.driver())?;
            }
            Ok(())
        })
        .await?;
    Ok(())
}

/// Moves the machines, so that the terminals of the controllers show something.
async fn operate(app: App) {
    let mut tick = tokio::time::interval(Duration::from_millis(500));
    let mut step = 0u32;
    loop {
        tick.tick().await;
        step = step.wrapping_add(1);
        for unit in app.demo.0.lock().unwrap().values() {
            match unit {
                Unit::Station(station) => station.turn(step),
                Unit::S7(sim) => {
                    let mut state = sim.device.state.lock().unwrap();
                    if state.mode == RunMode::Run {
                        let (inputs, outputs) = filling(step);
                        state.inputs[..2].copy_from_slice(&inputs);
                        state.outputs[..2].copy_from_slice(&outputs);
                    } else {
                        // A stopped CPU switches its outputs off, and the belt no longer moves.
                        state.outputs.fill(0);
                    }
                }
                Unit::Node(node, _) => node.set(|s| measure(s, step)),
                Unit::Computer(sim) => {
                    // A press: the part lies in, the press goes down, the counter gets its pulse.
                    let place = step % 10;
                    sim.device.set_pin(23, place < 7);
                    sim.device.set_pin(17, (2..6).contains(&place));
                    sim.device.set_pin(24, (3..6).contains(&place));
                    sim.device.set_pin(27, place == 7);
                }
                _ => {}
            }
        }
    }
}

/// The board sees the same station as the controller, with its own sensors.
fn measure(state: &mut NodeState, step: u32) {
    let ([inputs, _], [outputs, _]) = filling(step);
    let bit = |byte: u8, n: u8| f64::from(byte >> n & 1);
    let place = f64::from(step % 16);
    for pin in &mut state.pins {
        pin.value = match pin.address.as_str() {
            "GPIO32" => Some(bit(inputs, 3)),
            "GPIO33" => Some(bit(inputs, 1)),
            "GPIO27" => Some(bit(inputs, 5)),
            "GPIO16" => Some(bit(outputs, 0)),
            "GPIO17" => Some(bit(outputs, 1)),
            "GPIO25" => Some(bit(outputs, 4)),
            "GPIO26" => Some(bit(outputs, 2)),
            // The pressure drops a little while the valve is open, the level rises with it.
            "GPIO34" => Some(1650.0 - 180.0 * bit(outputs, 1) + 6.0 * (place - 8.0)),
            "GPIO35" => Some(420.0 + 260.0 * (place - 4.0).clamp(0.0, 7.0)),
            _ => pin.value,
        };
    }
}

/// A filling station in cycles of eight seconds: a bottle arrives, is filled and leaves.
fn filling(step: u32) -> ([u8; 2], [u8; 2]) {
    let place = step % 16;
    let bit = |on: bool, n: u8| u8::from(on) << n;
    let (arrives, fills, leaves) = (place < 4, (4..11).contains(&place), place >= 12);
    let inputs = bit(true, 0) // main switch
        | bit(true, 1) // guard closed
        | bit(arrives && place > 1, 2) // light barrier in front of the station
        | bit((4..12).contains(&place), 3) // bottle under the nozzle
        | bit(place > 9 && !leaves, 4) // level reached
        | bit(leaves && place > 13, 5); // light barrier behind the station
    let outputs = bit(arrives || leaves, 0) // belt
        | bit(fills, 1) // valve
        | bit(place == 11, 2) // drip catcher
        | bit(true, 4); // green lamp
    ([inputs, (step / 16 % 24) as u8], [outputs, 0])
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
    let started = start(app).await?;
    let plan = keep_plan(app, include_bytes!("../assets/demo-plan.png")).await?;
    create(app, &started, 0, Some(plan)).await?;
    board::prepare(app).await;
    Ok(())
}

/// Creates the devices of the plant from number `from` on, with the areas they stand in.
async fn create(app: &App, started: &Started, from: usize, plan: Option<String>) -> ApiResult<()> {
    let (ports, certificate) = (started.ports.clone(), started.certificate.clone());
    let program_ports = started.program_ports.clone();
    let data_ports = started.data_ports.clone();
    let known: Vec<_> = PLANT[from..]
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
            let mut data_panels = vec![];
            let existing = areas(&tx)?;
            let mut places: Vec<Area> = vec![];
            for name in AREAS {
                places.push(match existing.iter().find(|a| a.name == name) {
                    Some(a) => a.clone(),
                    // An area that a person removed or renamed is not needed for its old devices.
                    None => create_area(&tx, Some(&plant.id), name)?,
                });
            }
            for (spec, model) in PLANT[from..].iter().zip(known) {
                let (model_id, defaults) =
                    model.unwrap_or_else(|| (PLAIN_MODEL.into(), Default::default()));
                let login = account(spec);
                let program = (spec.kind == FILES_BESIDE).then(|| ProgramWay {
                    driver: "schneider-ftp".into(),
                    port: program_ports.get(spec.host).copied(),
                    options: [("tls_sha256".to_owned(), certificate.clone())].into(),
                    username: FILES_ACCOUNT.0.into(),
                    ..ProgramWay::default()
                });
                let has_program = program.is_some();
                let d = create_device(
                    &tx,
                    &DeviceInput {
                        area_id: places[spec.area].id.clone(),
                        model_id,
                        name: spec.name.into(),
                        asset_tag: spec.tag.into(),
                        note: String::new(),
                        driver: Some(spec.driver().into()),
                        host: spec.host.into(),
                        port: ports
                            .get(spec.host)
                            .copied()
                            .filter(|_| spec.driver() != "ping"),
                        options: match spec.driver() {
                            "modbus" | "ping" => Default::default(),
                            _ => defaults
                                .into_iter()
                                .chain(options(spec, &certificate))
                                .collect(),
                        },
                        username: login.map(|(user, _)| user.into()).unwrap_or_default(),
                        poll_seconds: 5,
                        program,
                    },
                )?;
                if let Some((_, password)) = login {
                    let secret = vault.put(&tx, password)?;
                    set_device_secret(&tx, &d.id, Way::Device, Some(&secret))?;
                }
                if has_program {
                    let secret = vault.put(&tx, FILES_ACCOUNT.1)?;
                    set_device_secret(&tx, &d.id, Way::Program, Some(&secret))?;
                }
                if spec.kind == "ping" {
                    panels.push((d.id.clone(), ports.get(spec.host).copied()));
                }
                if spec.kind == DATA_PANEL {
                    data_panels.push((d.id.clone(), data_ports.get(spec.host).copied()));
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
            if let Some(plan) = plan.filter(|_| plant.plan_image.is_none()) {
                set_area_plan(&tx, &plant.id, Some((&plan, 2400.0, 1350.0)))?;
            }
            set_setting(&tx, "demo", &true)?;
            set_setting(&tx, CREATED, &PLANT.len())?;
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
            for (id, port) in data_panels {
                let way = DataWayInput {
                    port,
                    options: [("panel".to_owned(), "dop100".to_owned())].into(),
                    username: DATA_ACCOUNT.0.into(),
                    password: Some(DATA_ACCOUNT.1.into()),
                    every_hours: 1,
                    ..DataWayInput::usual("hmi-ftp")
                };
                set_data_way(c, &vault, &id, &way)?;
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
                Unit::Station(station) => station.actions().to_vec(),
                Unit::Modbus(_) => vec![Disconnect, Connect],
                Unit::Logix(_) | Unit::Web(..) => {
                    vec![Run, Stop, Fault, Clear, EditProgram, Disconnect, Connect]
                }
                Unit::Node(..) => {
                    vec![Fault, RefuseLoad, FallBack, Clear, Disconnect, Connect]
                }
                Unit::Switch(..) => vec![Fault, Clear, Disconnect, Connect],
                Unit::Computer(_) | Unit::Flows(..) => {
                    vec![Fault, Clear, EditProgram, Disconnect, Connect]
                }
                Unit::Panel(_) => vec![ScreenOff, ScreenOn],
            },
        })
        .collect();
    out.sort_by(|a, b| a.host.cmp(&b.host));
    out
}

pub fn act(app: &App, host: &str, action: DemoAction) -> ApiResult<()> {
    use DemoAction::*;
    let mut units = app.demo.0.lock().unwrap();
    let unit = units
        .get_mut(host)
        .ok_or_else(|| ApiError::not_found("virtual device"))?;
    match (unit, action) {
        (Unit::Station(s), action) if !s.actions().contains(&action) => {
            return Err(ApiError::invalid("invalid_action"));
        }
        (Unit::Station(s), Disconnect) => s.behave(Behavior::Silent),
        (Unit::Station(s), Connect) => s.behave(Behavior::Normal),
        (Unit::Station(s), action) => s.act(action),
        (Unit::S7(s), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::S7(s), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Logix(s), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::Logix(s), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Logix(s), EditProgram) => s.device.edit_tags(),
        // The status word: 6 is RUN and 7 PROGRAM in bits 4 to 7, bit 10 a major fault.
        (Unit::Logix(s), action @ (Run | Stop | Fault | Clear)) => {
            s.device.set_status(match action {
                Stop => 0x3070,
                Fault => 0x3450,
                _ => 0x3060,
            })
        }
        (Unit::Web(s, _), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::Web(s, _), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Web(s, _), action @ (Run | Stop | Fault | Clear | EditProgram)) => {
            let mut cpu = s.device.state();
            match action {
                Run => {
                    if !cpu.go_to_run() {
                        return Err(ApiError::conflict("demo_backup_runs"));
                    }
                }
                Stop => cpu.mode = "stop".into(),
                Fault => {
                    cpu.hardware.1 = "error".into();
                    cpu.alarms = vec![siemens_web::Alarm {
                        number: 7,
                        is_active: true,
                        text: "Koli itici: servo sürücüsü yanıt vermiyor".into(),
                    }];
                }
                Clear => {
                    cpu.hardware.1 = "good".into();
                    cpu.alarms.clear();
                }
                _ => cpu.edit_limit(),
            }
        }
        (Unit::Modbus(s), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::Modbus(s), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Panel(s), ScreenOff) => s.switch_off(),
        (Unit::Panel(s), ScreenOn) => s.switch_on()?,
        (Unit::Node(node, _), Fault) => node.set(NodeState::brown_out),
        (Unit::Node(node, _), Clear) => node.set(NodeState::recover),
        (Unit::Node(node, _), RefuseLoad) => {
            node.set(|s| s.loading = LoadTrouble::Refuses("space"));
        }
        (Unit::Node(node, _), FallBack) => node.set(|s| s.loading = LoadTrouble::FallsBack),
        // The board loses its power; its broker keeps running.
        (Unit::Node(node, _), Disconnect) => node.unplug(),
        (Unit::Node(node, _), Connect) => node.plug_in(),
        (Unit::Switch(board, _), Fault) => board.set(TasmotaState::crash),
        (Unit::Switch(board, _), Clear) => board.set(TasmotaState::recover),
        // Here the broker goes away, and the board with it.
        (Unit::Switch(_, broker), Disconnect) => {
            broker.set_behavior(Behavior::Refusing);
            broker.cut_connections();
        }
        (Unit::Switch(_, broker), Connect) => broker.set_behavior(Behavior::Normal),
        (Unit::Computer(s), Fault) => s.device.set_undervoltage(true),
        (Unit::Computer(s), Clear) => s.device.set_undervoltage(false),
        (Unit::Computer(s), EditProgram) => {
            let changes = s.device.state().files.values().map(|f| f.modified).max();
            s.device
                .load_program(&format!("1.{}.0", changes.unwrap_or(0) % 100));
        }
        (Unit::Computer(s), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::Computer(s), Connect) => s.set_behavior(Behavior::Normal),
        (Unit::Flows(s, gone), Fault) => {
            if gone.is_empty() {
                *gone = s.device.with(|r| r.uninstall("node-red-dashboard"));
            }
        }
        (Unit::Flows(s, gone), Clear) => {
            let back = std::mem::take(gone);
            s.device.with(|r| r.install(back));
        }
        (Unit::Flows(s, _), EditProgram) => s.device.with(|r| {
            const NODE: &str = "d100000000000003";
            let code = r.flows.iter().find(|n| n["id"] == NODE);
            let code = code.and_then(|n| n["func"].as_str()).unwrap_or_default();
            // Always another limit than the one in the program, or nothing would change.
            let (first, rest) = code.split_once(";\n").unwrap_or_default();
            let limit = first.rsplit(' ').next().and_then(|n| n.parse().ok());
            let next = limit.filter(|n| *n < 9.0).unwrap_or(5.0) + 0.1;
            let code = format!("const limit = {next:.1};\n{rest}");
            r.edit(NODE, "func", code);
        }),
        (Unit::Flows(s, _), Disconnect) => s.set_behavior(Behavior::Silent),
        (Unit::Flows(s, _), Connect) => s.set_behavior(Behavior::Normal),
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
