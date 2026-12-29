//! The driver only asks.

use otc_core::{Driver, DriverError, Evidence, Function};
use otc_drivers::shelly::{METHODS, PAGES, Request, ShellyDriver, send};
use otc_sim::shelly::*;
use serde_json::{Value, json};

use super::plant::*;
use crate::raw::get;

#[tokio::test]
async fn every_other_page_is_blocked_before_it_is_asked() {
    for (sim, ep) in [lamp().await, fan().await] {
        for path in [
            "",
            "/",
            "/relay/0",
            "/relay/0?turn=on",
            "/roller/0?go=open",
            "/light/0?turn=off",
            "/settings/",
            "/settings?reset=1",
            "/settings?name=x",
            "/settings/login?enabled=0",
            "/settings/relay/0",
            "/settings/ap",
            "/settings/actions",
            "/Settings",
            "/status?x=1",
            "/status/",
            "/shelly?x=1",
            "/reboot",
            "/ota",
            "/ota?update=1",
            "/ota/check",
            "/update",
            "/wifiscan",
            "/debug/log",
            "/cit/d",
            "/rpc",
            "/rpc/Switch.Set?id=0&on=true",
            "/rpc/Shelly.GetStatus",
            "/rpc/Shelly.Reboot",
            "/shelly#x",
            "/shelly\r\nX: y",
            "http://10.0.0.1/shelly",
        ] {
            let sent = send(&ep, Request::Page(path)).await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{path}");
        }
        assert_eq!(sim.requests(), 0);
    }
}

#[tokio::test]
async fn every_other_method_is_blocked_before_it_is_called() {
    let (sim, ep) = fan().await;
    for method in [
        "",
        "Shelly.SetAuth",
        "Shelly.Reboot",
        "Shelly.Update",
        "Shelly.FactoryReset",
        "Shelly.ResetWiFiConfig",
        "Shelly.SetProfile",
        "Shelly.DetectLocation",
        "Shelly.CheckForUpdate",
        "Shelly.PutUserCA",
        "Shelly.PutTLSClientKey",
        "Shelly.GetDeviceInfo",
        "Shelly.ListMethods",
        "Shelly.GetStatus ",
        "shelly.getstatus",
        "Switch.Set",
        "Switch.Toggle",
        "Switch.ResetCounters",
        "Switch.SetConfig",
        "Switch.GetStatus",
        "Light.Set",
        "Cover.Open",
        "Cover.Calibrate",
        "Cover.GoToPosition",
        "Input.Trigger",
        "Script.Create",
        "Script.PutCode",
        "Script.SetConfig",
        "Script.Start",
        "Script.Stop",
        "Script.Eval",
        "Script.Delete",
        "Schedule.Create",
        "Schedule.Update",
        "Schedule.Delete",
        "Schedule.DeleteAll",
        "Sys.SetConfig",
        "Sys.SetTime",
        "Sys.CreateBackup",
        "Sys.DownloadBackup",
        "Sys.RestoreBackup",
        "Wifi.SetConfig",
        "Wifi.Scan",
        "Mqtt.SetConfig",
        "Cloud.SetConfig",
        "KVS.Set",
        "KVS.Delete",
        "KVS.Get",
        "Webhook.Create",
        "Webhook.DeleteAll",
        "HTTP.GET",
        "HTTP.Request",
        "OTA.Start",
        "Modbus.SetConfig",
        "BLE.CloudRelay.List",
    ] {
        for params in [Value::Null, json!({"id": 0, "on": true})] {
            let sent = send(&ep, Request::Call(method, params)).await;
            assert!(matches!(sent, Err(DriverError::Blocked(_))), "{method}");
        }
    }
    // Allowed methods with something they are not meant to carry.
    for method in METHODS {
        for params in [
            json!({}),
            json!([]),
            json!("x"),
            json!({"id": 1}),
            json!({"id": 1, "offset": 0}),
            json!({"id": 1, "offset": 0, "len": -1}),
            json!({"id": "1", "offset": 0, "len": 9}),
            json!({"id": 1, "offset": 0, "len": 9, "code": "x"}),
            json!({"id": 1, "offset": 0, "length": 9}),
        ] {
            let sent = send(&ep, Request::Call(method, params.clone())).await;
            assert!(
                matches!(sent, Err(DriverError::Blocked(_))),
                "{method} {params}"
            );
        }
    }
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn a_full_run_sends_only_questions() {
    for device in [Device::fan_relay, Device::old_lamp] {
        for password in [None, Some(PASSWORD)] {
            let (sim, ep) = start(device(password)).await;
            assert!(ShellyDriver.identify(&ep).await.is_ok());
            assert_eq!(run_all(&ep).await, [None, None, None, None]);
            for s in sim.device.seen() {
                assert!(s.query.is_empty(), "{s:?}");
                if s.method == "GET" {
                    assert!(
                        PAGES.contains(&s.path.as_str()) && s.body.is_empty(),
                        "{s:?}"
                    );
                } else {
                    assert_eq!((s.method.as_str(), s.path.as_str()), ("POST", "/rpc"));
                    let frame: Value = serde_json::from_slice(&s.body).unwrap();
                    assert!(
                        METHODS.contains(&frame["method"].as_str().unwrap()),
                        "{frame}"
                    );
                }
            }
            let obeyed = sim.device.with(|d| d.obeyed.clone());
            assert!(obeyed.is_empty(), "{obeyed:?}");
        }
    }
}

#[tokio::test]
async fn the_virtual_device_notices_orders() {
    let (sim, _) = start(Device::old_lamp(None)).await;
    get(sim.addr.port(), "/relay/0?turn=on").await;
    assert_eq!(sim.device.with(|d| d.obeyed.clone()), ["/relay/0"]);
}

#[test]
fn nothing_is_claimed_beyond_the_simulator() {
    let info = ShellyDriver.info();
    assert_eq!((info.id.as_str(), info.default_port), ("shelly", 80));
    let functions: Vec<_> = info.capabilities.iter().map(|c| c.function).collect();
    use Function::*;
    assert_eq!(functions, [Identify, Health, Fingerprint, ProgramRead, Io]);
    for c in info.capabilities {
        assert_eq!(c.evidence, Evidence::Simulated);
        assert!(!c.note.tr.is_empty() && !c.note.en.is_empty());
    }
}
