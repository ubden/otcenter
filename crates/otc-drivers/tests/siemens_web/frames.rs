//! The documented frames, byte by byte, on both sides. Section 4 of the protocol note.

use otc_core::{Driver, RunMode};
use otc_drivers::siemens_web::SiemensWebDriver;
use otc_sim::siemens_web::Family;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use super::plant::*;

/// Sends a body to the simulator without the driver.
async fn post(line: &Line, body: &str) -> Value {
    let mut cpu = TcpStream::connect(line.sim.addr).await.unwrap();
    let head = format!(
        "POST /api/jsonrpc HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n",
        body.len()
    );
    cpu.write_all(&[head.as_bytes(), body.as_bytes()].concat())
        .await
        .unwrap();
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n0\r\n\r\n") {
        assert!(cpu.read_buf(&mut answer).await.unwrap() > 0);
    }
    let answer = String::from_utf8(answer).unwrap();
    let (head, mut rest) = answer.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK"));
    let mut body = String::new();
    while let Some((size, after)) = rest.split_once("\r\n") {
        let size = usize::from_str_radix(size, 16).unwrap();
        body += &after[..size];
        rest = &after[(size + 2).min(after.len())..];
        if size == 0 {
            break;
        }
    }
    serde_json::from_str(&body).unwrap()
}

#[tokio::test]
async fn the_simulator_answers_the_documented_requests() {
    let line = start(cpu(Family::S71500, 28)).await;
    let list = post(&line, r#"[{"jsonrpc":"2.0","method":"Api.Browse","id":1}]"#).await;
    let names = [
        "Api.Browse",
        "Api.GetCertificateUrl",
        "Api.GetPermissions",
        "Api.Login",
        "Api.Logout",
        "Api.Ping",
        "Api.Version",
        "PlcProgram.Browse",
        "PlcProgram.Read",
        "PlcProgram.Write",
    ]
    .map(|name| json!({ "name": name }));
    assert_eq!(
        list,
        json!([{ "jsonrpc": "2.0", "id": 1, "result": names }])
    );

    let line = start(cpu(Family::S71500, 42).with_user("User1", "SecurePassword", &RIGHTS)).await;
    let login = r#"[{"jsonrpc":"2.0","method":"Api.Login","params":{"user":"User1","password":"SecurePassword"},"id":999}]"#;
    let answer = post(&line, login).await;
    assert_eq!(answer[0]["id"], 999);
    let token = answer[0]["result"]["token"].as_str().unwrap();
    assert_eq!(token.len(), 28);

    let denied = r#"{"jsonrpc":"2.0","method":"Plc.ReadOperatingMode","id":"j8higif"}"#;
    let error = json!({ "code": 2, "message": "Permission denied" });
    let expected = json!({ "jsonrpc": "2.0", "id": "j8higif", "error": error });
    assert_eq!(post(&line, denied).await, expected);

    let wrong = r#"{"jsonrpc":"2.0","method":"Api.Login","params":{"user":"a","password":"b"},"id":"a36jhe04"}"#;
    let error = json!({ "code": 100, "message": "Login Failed" });
    let expected = json!({ "jsonrpc": "2.0", "id": "a36jhe04", "error": error });
    assert_eq!(post(&line, wrong).await, expected);
}

#[tokio::test]
async fn a_look_sends_exactly_these_bytes() {
    let line = start(cpu(Family::S71500, 42)).await;
    look(&line).await;
    let bodies = line.bodies();
    let expected = [
        r#"[{"jsonrpc":"2.0","method":"Api.Browse","id":1}]"#,
        r#"[{"jsonrpc":"2.0","method":"Api.Login","params":{"user":"izleme","password":"gizli \"parola\" ğ"},"id":2},{"jsonrpc":"2.0","method":"Api.GetAuthenticationMode","id":3}]"#,
        r#"[{"jsonrpc":"2.0","method":"Api.GetPermissions","id":4},{"jsonrpc":"2.0","method":"Plc.ReadOperatingMode","id":5},{"jsonrpc":"2.0","method":"Plc.ReadModeSelectorState","id":6},{"jsonrpc":"2.0","method":"Plc.ReadLoadMemoryInformation","id":7},{"jsonrpc":"2.0","method":"Plc.ReadRuntimeInformation","id":8},{"jsonrpc":"2.0","method":"Project.ReadLanguages","id":9}]"#,
        r#"[{"jsonrpc":"2.0","method":"Modules.ReadStatus","params":{"hwid":49,"language":"en-US"},"id":10},{"jsonrpc":"2.0","method":"Alarms.Browse","params":{"language":"en-US","count":50},"id":11}]"#,
        r#"[{"jsonrpc":"2.0","method":"Api.Logout","id":12}]"#,
    ];
    assert_eq!(bodies, expected);

    let seen = line.seen();
    for (at, request) in seen.iter().enumerate() {
        assert_eq!(request.method, "POST");
        assert_eq!(request.header("content-type"), "application/json");
        let length = request.body.len().to_string();
        assert_eq!(request.header("content-length"), length);
        // The token is known from the third request on.
        let token = if at < 2 { 0 } else { 28 };
        assert_eq!(request.header("x-auth-token").len(), token);
    }
}

#[tokio::test]
async fn the_documented_answers_are_understood() {
    let line = start(cpu(Family::S71500, 42).failsafe()).await;
    line.change(|s| {
        for (method, answer) in [
            ("Api.Login", r#"{"token":"Sy8pe3VNv86rTMldzFBsYzmw12Lg"}"#),
            ("Modules.ReadIdentificationMaintenance", r#"{"data":{"manufacturer_id":42,"order_number":"6ES7 518-3AT10-0AB0 ","serial_number":"10S C-521E1fFj24","hardware_revision":0,"software_revision":{"type":"V","major":4,"minor":1,"patch":0},"revision_counter":0,"profile_id":0,"profile_specific_type":0,"im_version":{"major":1,"minor":1},"im_supported":14}}"#),
            ("Modules.Browse", r#"{"nodes":[{"hwid":32,"name":"PLC_1","type":"device","subtype":"central_device","children":[{"hwid":49,"name":"CPU1518","attributes":["firmware_update","service_data"],"type":"module","subtype":"cpu","has_children":true}]}]}"#),
            ("Project.ReadInformation", r#"{"project_name":"Project1_V18","versions":[{"source":"tia_portal","version":"V18 SP1"}],"checksums":{"plc_program_standard_blocks":"832D8F54E2493502","text_lists":"BCF2E5BD213F876D"}}"#),
            ("Failsafe.ReadParameters", r#"{"type":"f_cpu","safety_mode":"enabled","parameters":{"last_f_program_modification":"2012-04-23T18:25:43.510Z","collective_signature":"C572BC16","remaining_time":"PT5D2H33M5.123S"}}"#),
            ("Plc.ReadCpuType", r#"{"product_name":"CPU 1516-3 PN/DP","order_number":"6ES7 516-3AP03-0AB0"}"#),
            ("Plc.ReadStationName", r#"{"station_name":"S71500/ET200MP station_1"}"#),
            ("Plc.ReadModuleName", r#"{"module_name":"PLC_1"}"#),
        ] {
            s.raw.insert(method.into(), answer.into());
        }
    });
    let id = SiemensWebDriver.identify(&line.ep).await.unwrap();
    assert_eq!(id.order_code.as_deref(), Some("6ES7 518-3AT10-0AB0"));
    assert_eq!(id.serial.as_deref(), Some("10S C-521E1fFj24"));
    assert_eq!(id.firmware.as_deref(), Some("V4.1.0"));
    assert_eq!(id.hardware.as_deref(), Some("0"));
    let parts = SiemensWebDriver.fingerprint(&line.ep).await.unwrap().parts;
    assert_eq!(parts["standard_blocks"], "832D8F54E2493502");
    assert_eq!(parts["text_lists"], "BCF2E5BD213F876D");
    assert_eq!(parts["safety_program"], "C572BC16");
    assert_eq!(parts["safety_changed"], "2012-04-23T18:25:43.510Z");
}

#[tokio::test]
async fn the_documented_states_are_understood() {
    let line = start(cpu(Family::S71500, 42)).await;
    line.change(|s| {
        for (method, answer) in [
            ("Plc.ReadOperatingMode", r#""stop""#),
            ("Project.ReadLanguages", r#"{"languages":[{"language":"en-US","active":true,"user_interface_languages":["de-DE","en-US"]},{"language":"en-US","active":false,"user_interface_languages":[]}]}"#),
            ("Plc.ReadLoadMemoryInformation", "{}"),
            ("Plc.ReadRuntimeInformation", r#"{"load":{"actual":{"current_communication_load_percentage":1}},"cycle_time":{"actual":{"shortest":"PT1.370123S","current":"PT1.420123S","longest":"PT3.370123S"},"configured":{"min":"PT0.001S","max":"PT0.150S"}}}"#),
            ("Modules.ReadStatus", r##"{"status":{"own":"good","subordinate":"error"},"messages":[{"text":"#253, 17"}],"language":"invalid"}"##),
            ("Alarms.Browse", r#"{"entries":[{"id":"121651651651","timestamp":"2012-04-23T18:25:43.511987654Z","status":"incoming","alarm_number":37,"producer":"system_diagnostics","hwid":49,"acknowledgement":{"state":"not_acknowledged"},"alarm_text":"CPU maintenance demanded","info_text":"Short name: CPU general","text_inconsistent":false}],"last_modified":"2012-04-23T18:25:43.511546151Z","count_current":1,"count_max":5000,"language":"en-US"}"#),
            ("DiagnosticBuffer.Browse", r#"{"entries":[{"timestamp":"2012-04-23T18:25:43.511854547Z","status":"outgoing","long_text":"CPU info: Boot up","short_text":"Boot up","event":{"textlist_id":2,"text_id":16385}}],"last_modified":"2023-06-07T18:25:43.514678531Z","count_current":1234,"count_max":3200,"language":"en-US"}"#),
        ] {
            s.raw.insert(method.into(), answer.into());
        }
    });
    let report = look(&line).await;
    assert_eq!(report.mode, RunMode::Stop);
    assert_eq!(
        codes(&report),
        ["status_subordinate", "message", "alarm.37", "2:16385"]
    );
    let cycle = report.metrics.iter().map(|m| m.value);
    assert_eq!(cycle.collect::<Vec<_>>(), [1420.123, 1370.123, 3370.123]);
}
