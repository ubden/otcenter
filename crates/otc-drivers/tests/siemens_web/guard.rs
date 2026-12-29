//! Nothing but the allow-list reaches the CPU.

use std::collections::BTreeSet;

use otc_core::{Driver, DriverError, IoRange, Progress};
use otc_drivers::siemens_web::{Call, Content, Request, SiemensWebDriver, send};
use otc_sim::siemens_web::{Family, METHODS};
use serde_json::{Value, json};

use super::plant::*;

type Params = Vec<(&'static str, Value)>;

/// The allow-list written down a second time, from section 5 of the protocol note: names
/// with the parameters that go with them. Tickets and backups belong to the backup job.
fn allowed() -> Vec<(&'static str, Params)> {
    let language = ("language", json!("en-US"));
    vec![
        (
            "Alarms.Browse",
            vec![language.clone(), ("count", json!(50))],
        ),
        ("Api.Browse", vec![]),
        ("Api.GetAuthenticationMode", vec![]),
        ("Api.GetPermissions", vec![]),
        (
            "Api.Login",
            vec![("user", json!("u")), ("password", json!("p"))],
        ),
        ("Api.Logout", vec![]),
        (
            "DiagnosticBuffer.Browse",
            vec![language.clone(), ("count", json!(0))],
        ),
        ("Failsafe.ReadParameters", vec![("hwid", json!(49))]),
        (
            "Modules.Browse",
            vec![("hwid", json!(32)), ("mode", json!("children"))],
        ),
        (
            "Modules.ReadIdentificationMaintenance",
            vec![
                ("hwid", json!(49)),
                ("number", json!(0)),
                ("type", json!("actual")),
            ],
        ),
        ("Modules.ReadStatus", vec![("hwid", json!(49)), language]),
        ("Plc.ReadCpuType", vec![]),
        ("Plc.ReadLoadMemoryInformation", vec![]),
        ("Plc.ReadModeSelectorState", vec![]),
        ("Plc.ReadModuleName", vec![]),
        ("Plc.ReadOperatingMode", vec![]),
        ("Plc.ReadRuntimeInformation", vec![]),
        ("Plc.ReadStationName", vec![]),
        ("Project.ReadInformation", vec![]),
        ("Project.ReadLanguages", vec![]),
        ("Redundancy.ReadSystemInformation", vec![]),
        ("Redundancy.ReadSystemState", vec![]),
    ]
}

/// Every method that the note says must never be sent.
const NEVER: [&str; 24] = [
    "Plc.RequestChangeOperatingMode",
    "Redundancy.RequestChangeSystemState",
    "Plc.RestoreBackup",
    "Modules.UpdateFirmware",
    "Modules.FlashLeds",
    "PlcProgram.Write",
    "Plc.SetSystemTime",
    "Plc.SetTimeSettings",
    "Files.Create",
    "Files.Rename",
    "Files.Delete",
    "Files.CreateDirectory",
    "Files.DeleteDirectory",
    "DataLogs.DownloadAndClear",
    "Alarms.Acknowledge",
    "Api.ChangePassword",
    "WebApp.Create",
    "WebApp.Delete",
    "WebApp.Rename",
    "WebApp.SetState",
    "WebServer.SetDefaultPage",
    "WebServer.ChangeResponseHeaders",
    "PlcProgram.Read",
    "PlcProgram.Browse",
];

async fn assert_blocked(line: &Line, request: Request) {
    let shown = format!("{request:?}");
    let result = send(&line.ep, request).await;
    let is_blocked = matches!(result, Err(DriverError::Blocked(_)));
    assert!(is_blocked, "{shown}: {result:?}");
}

/// Harmless on its own.
fn look_only() -> Call {
    Call::plain("Plc.ReadOperatingMode")
}

#[tokio::test]
async fn the_whole_range_of_methods_is_blocked_except_the_list() {
    let line = start(cpu(Family::S71500, 42)).await;
    let allowed = allowed();
    let is_allowed = |name: &str| allowed.iter().any(|(a, _)| *a == name);
    let known: BTreeSet<_> = METHODS.iter().map(|m| m.0).collect();
    assert!(NEVER.iter().all(|n| known.contains(n) && !is_allowed(n)));
    assert!(allowed.iter().all(|(a, _)| known.contains(a)));

    let shapes: [Params; 8] = [
        vec![],
        vec![("state", json!("stop")), ("mode", json!("stop"))],
        vec![("mode", json!("run"))],
        vec![("password", json!("p"))],
        vec![("hwid", json!(49))],
        vec![("id", json!("NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0"))],
        vec![("var", json!("\"DB\".x")), ("value", json!(1))],
        vec![("redundancy_id", json!(1))],
    ];
    let mut tried = 0;
    for name in known.iter().filter(|name| !is_allowed(name)) {
        for params in &shapes {
            let call = Call::with(name, params.clone());
            assert_blocked(&line, Request::calls(vec![call.clone()])).await;
            // Hidden between calls that are allowed.
            let hidden = vec![look_only(), call, look_only()];
            assert_blocked(&line, Request::calls(hidden)).await;
            tried += 2;
        }
    }
    assert_eq!(tried, (METHODS.len() - allowed.len()) * 16);
    for name in [
        "",
        "plc.ReadOperatingMode",
        "Plc.ReadOperatingMode ",
        "Plc.ReadOperatingMode\0",
        "Plc.Read",
        "Plc.",
        "Plc.RequestChangeOperatingMode\",\"x\":\"",
    ] {
        assert_blocked(&line, Request::calls(vec![Call::plain(name)])).await;
    }
    assert_eq!((line.connections(), line.sim.requests()), (0, 0));
}

#[tokio::test]
async fn allowed_methods_are_blocked_in_any_other_form() {
    let line = start(cpu(Family::S71500, 42)).await;
    for (name, params) in allowed() {
        let mut others: Vec<Params> = vec![
            [params.clone(), vec![("extra", json!(1))]].concat(),
            [params.clone(), params.clone(), vec![("id", json!("x"))]].concat(),
        ];
        if name != "Modules.Browse" && !params.is_empty() {
            others.push(vec![]);
        }
        for at in 0..params.len() {
            for value in [json!(null), json!([]), json!({}), json!(-1), json!(70_000)] {
                let mut other = params.clone();
                other[at].1 = value;
                others.push(other);
            }
            let mut other = params.clone();
            other[at].0 = "command";
            others.push(other);
        }
        for other in others {
            let request = Request::calls(vec![Call::with(name, other)]);
            assert_blocked(&line, request).await;
        }
    }
    for (name, params) in [
        // Another module, the configured instead of the real plate, or another side.
        ("Failsafe.ReadParameters", vec![("hwid", json!(50))]),
        (
            "Modules.Browse",
            vec![("hwid", json!(32)), ("mode", json!("parents"))],
        ),
        ("Plc.ReadOperatingMode", vec![("redundancy_id", json!(3))]),
        (
            "Api.Login",
            vec![("user", json!("")), ("password", json!(""))],
        ),
        (
            "Alarms.Browse",
            vec![("language", json!("en-US")), ("count", json!(51))],
        ),
        (
            "Api.Login",
            vec![
                ("user", json!("u")),
                ("password", json!("p".repeat(70_000))),
            ],
        ),
    ] {
        let request = Request::calls(vec![Call::with(name, params)]);
        assert_blocked(&line, request).await;
    }
    let sign_in = || {
        Call::with(
            "Api.Login",
            vec![("user", json!("u")), ("password", json!("p"))],
        )
    };
    assert_blocked(&line, Request::calls(vec![])).await;
    assert_blocked(&line, Request::calls(vec![sign_in(), sign_in()])).await;
    let many = (0..11).map(|_| look_only()).collect();
    assert_blocked(&line, Request::calls(many)).await;
    assert_eq!((line.connections(), line.sim.requests()), (0, 0));
}

#[tokio::test]
async fn no_other_address_is_called() {
    let line = start(cpu(Family::S71500, 42)).await;
    const PATHS: [&str; 9] = [
        "/api/jsonrpc",
        "/api/jsonrpc/",
        "/api/jsonrpc?x=1",
        "/api/ticket",
        "/api/ticket?id=1",
        "/api/",
        "/",
        "/Portal/Portal.mwsl",
        "/CPUCommands",
    ];
    for verb in [
        "GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "HEAD", "post",
    ] {
        for path in PATHS {
            let id = "NDU2Nzg5MDEyMzQ1Njc4OTAxMjM0".to_owned();
            for content in [Content::Ticket(id), Content::Calls(vec![look_only()])] {
                let is_look = matches!(content, Content::Calls(_));
                if is_look && (verb, path) == ("POST", "/api/jsonrpc") {
                    continue;
                }
                let request = Request {
                    verb,
                    path,
                    content,
                };
                assert_blocked(&line, request).await;
            }
        }
    }
    assert_eq!((line.connections(), line.sim.requests()), (0, 0));
    // The way itself is open.
    let request = Request::calls(vec![Call::plain("Api.Browse")]);
    assert_eq!(send(&line.ep, request).await, Ok(200));
}

#[tokio::test]
async fn all_functions_together_send_only_the_list() {
    let mut sent = BTreeSet::new();
    for (family, version) in [
        (Family::S71500, 28),
        (Family::S71500, 30),
        (Family::S71500, 31),
        (Family::S71500, 40),
        (Family::S71500, 42),
        (Family::Redundant, 42),
        (Family::G2, 10),
        (Family::G2, 42),
        (Family::S71200, 45),
    ] {
        let line = start(cpu(family, version).failsafe()).await;
        line.change(|s| s.mode = "stop".into());
        let ep = &line.ep;
        SiemensWebDriver.identify(ep).await.unwrap();
        SiemensWebDriver.health(ep).await.unwrap();
        let _ = SiemensWebDriver.fingerprint(ep).await;
        let _ = SiemensWebDriver.capture(ep, &Progress::silent()).await;
        let _ = SiemensWebDriver
            .read_io(ep, &[IoRange::new("I0.0", 8)])
            .await;

        // Only what this CPU said it offers.
        let mut state = line.state();
        let fits = |m: &(&str, u8, u8, u8)| match family {
            Family::S71500 => (1..=version).contains(&m.1),
            Family::Redundant => (1..=version).contains(&m.2),
            Family::G2 => (1..=version).contains(&m.3),
            Family::S71200 => (1..=28).contains(&m.1),
        };
        assert_eq!(state.strange, [""; 0]);
        assert_eq!(state.open_tickets(), 0);
        assert!(state.go_to_run());
        drop(state);
        for name in line.called() {
            let method = METHODS.iter().find(|m| m.0 == name).unwrap();
            assert!(fits(method), "{name} on {family:?} {version}");
            sent.insert(name);
        }
        for request in line.seen() {
            let line = (request.method.as_str(), request.path.as_str());
            assert!([("POST", "/api/jsonrpc"), ("GET", "/api/ticket")].contains(&line));
        }
    }
    let mut expected: BTreeSet<_> = allowed().iter().map(|(name, _)| name.to_string()).collect();
    let backup = ["Plc.CreateBackup", "Api.BrowseTickets", "Api.CloseTicket"];
    expected.extend(backup.map(String::from));
    assert_eq!(sent, expected);
}
