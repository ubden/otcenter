//! A controller that shows its state over one protocol and hands out its program over another.

mod common;

use common::Server;
use otc_core::sha256_hex;
use otc_sim::{
    Sim,
    ftp::{FtpDevice, FtpSim},
    modbus_maps::MapDevice,
};
use rcgen::{CertifiedKey, generate_simple_self_signed};
use serde_json::{Value, json};

const PASSWORD: &str = "Gizli parola 1";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_state_and_the_program_come_over_two_protocols() {
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(["127.0.0.1".to_owned()]).unwrap();
    let files = FtpDevice::m241(&cert.pem(), &signing_key.serialize_pem()).unwrap();
    let files = FtpSim::start(([127, 0, 0, 1], 0), files).await.unwrap();
    let map = Sim::tcp(([127, 0, 0, 1], 0), MapDevice::m241())
        .await
        .unwrap();

    let mut s = Server::start().await;
    s.set_up(false).await;
    let areas = s.get("/areas").await.body;
    let input = json!({
        "area_id": areas[0]["id"], "name": "Kolileme", "model_id": "schneider.m241.tm241ce24t",
        "driver": "schneider-m2x1", "host": "127.0.0.1", "port": map.addr.port(), "poll_seconds": 5,
        "program": {
            "driver": "schneider-ftp", "port": files.addr.port(), "username": "otc-oku",
            "options": { "tls_sha256": sha256_hex(cert.der()) },
        },
    });
    let device = s.send("POST", "/devices", input.clone()).await;
    assert!(device.status < 300, "{}", device.body);
    assert_eq!(device.body["program"]["has_password"], false);
    let id = device.body["id"].as_str().unwrap();
    let path = format!("/devices/{id}");

    // The password goes to the way it was entered for, and nobody gets it back.
    let password = json!({ "password": PASSWORD, "program": true });
    let r = s.send("PUT", &format!("{path}/password"), password).await;
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(
        (&r.body["program"]["has_password"], &r.body["has_password"]),
        (&json!(true), &json!(false))
    );
    assert!(!r.body.to_string().contains("secret") && !r.body.to_string().contains(PASSWORD));

    // Without a typed password the test takes the stored one, but only for its own address.
    let test = |port: u16| {
        json!({ "driver": "schneider-ftp", "host": "127.0.0.1", "port": port, "username": "otc-oku",
                "options": input["program"]["options"], "device_id": id, "program": true })
    };
    let r = s
        .send("POST", "/devices/test", test(files.addr.port()))
        .await;
    assert_eq!(r.status, 200, "{}", r.body);
    let other = FtpSim::start(
        ([127, 0, 0, 1], 0),
        FtpDevice::m241(&cert.pem(), &signing_key.serialize_pem()).unwrap(),
    )
    .await
    .unwrap();
    let r = s
        .send("POST", "/devices/test", test(other.addr.port()))
        .await;
    assert!(r.status >= 400, "{}", r.body);
    assert_eq!(other.device.state().sign_ins, 0);

    // The state comes from the registers, which FTP does not have.
    let r = s.send("POST", &format!("{path}/check"), Value::Null).await;
    assert_eq!(r.body["mode"], "run", "{}", r.body);

    // Nobody asks for the first backup, and it holds the files.
    let list = format!("{path}/versions");
    let one = |v: &Value| v.as_array().is_some_and(|v| v.len() == 1);
    let versions = s.wait(&list, one).await;
    assert_eq!(versions[0]["reason"], "schedule");
    let version = versions[0]["id"].as_str().unwrap();
    let shown = s.get(&format!("/versions/{version}")).await.body;
    assert!(shown.to_string().contains("Application.app"), "{shown}");

    // A program that was loaded from outside becomes the next version.
    files
        .device
        .edit_file("/usr/App/Application.app", b"another program");
    let r = s.send("POST", &format!("{path}/backup"), json!({})).await;
    assert_eq!(r.status, 200, "{}", r.body);
    s.wait(&list, |v| v.as_array().is_some_and(|v| v.len() == 2))
        .await;
    assert_eq!(files.device.state().harm, Vec::<String>::new());

    // Without the second way its password is gone, and there is no program to read.
    let mut plain = input.clone();
    plain["program"] = Value::Null;
    let r = s.send("PUT", &path, plain).await;
    assert_eq!((r.status, &r.body["program"]), (200, &Value::Null));
    let r = s.send("PUT", &path, input.clone()).await;
    assert_eq!(r.body["program"]["has_password"], false, "{}", r.body);
    let password = json!({ "password": PASSWORD });
    let r = s.send("PUT", &format!("{path}/password"), password).await;
    assert_eq!(
        (&r.body["program"]["has_password"], &r.body["has_password"]),
        (&json!(false), &json!(true))
    );

    // Whoever watches nothing cannot know that the device is there.
    let mut unwatched = input;
    unwatched["driver"] = Value::Null;
    let r = s.send("PUT", &path, unwatched).await;
    assert_eq!(r.status, 422, "{}", r.body);
}
