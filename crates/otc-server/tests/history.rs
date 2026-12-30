//! Backups and versions over real HTTP: a virtual PLC, an upload and a watched folder.

mod common;

use std::{io::Read, time::Duration};

use common::Server;
use otc_store::Db;
use serde_json::{Value, json};
use tokio::{
    io::AsyncWriteExt,
    net::TcpStream,
    time::{sleep, timeout},
};

fn id(v: &Value) -> &str {
    v["id"].as_str().unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_request_does_not_block_the_backups_of_a_device() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    let devices = s.get("/devices").await.body;
    let plc = devices.as_array().unwrap().iter();
    let plc = plc.clone().find(|d| d["name"] == "Dolum PLC").unwrap();
    let list = format!("/devices/{}/versions", id(plc));
    s.wait(&list, |v| v.as_array().is_some_and(|v| v.len() == 1))
        .await;

    let db = Db::open(&s.dir.path().join("otcenter.db")).unwrap();
    let sql = |text: &'static str| db.run_blocking(|c| Ok(c.execute_batch(text)?)).unwrap();
    sql("BEGIN IMMEDIATE");
    let path = format!("/devices/{}/backup", id(plc));
    let request = format!(
        "POST /api/v1{path} HTTP/1.1\r\nHost: {}\r\nX-OTC: 1\r\nCookie: otc_session={}\r\n\
         Content-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}",
        s.addr, s.cookie
    );
    let mut lost = TcpStream::connect(s.addr).await.unwrap();
    lost.write_all(request.as_bytes()).await.unwrap();
    // The server has one connection to its database. It does not answer while a job waits there.
    while timeout(Duration::from_millis(800), s.get("/jobs"))
        .await
        .is_ok()
    {
        sleep(Duration::from_millis(50)).await;
    }
    drop(lost);
    sleep(Duration::from_millis(300)).await;
    sql("ROLLBACK");

    let done = |job: String| {
        move |jobs: &Value| {
            let mut jobs = jobs.as_array().unwrap().iter();
            jobs.any(|j| j["id"] == job.as_str() && !j["finished_at"].is_null())
        }
    };
    let next = s.send("POST", &path, json!({})).await;
    assert_eq!(next.status, 200, "{}", next.body);
    s.wait("/jobs", done(id(&next.body).to_string())).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_program_change_made_elsewhere_becomes_a_version() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    let devices = s.get("/devices").await.body;
    let plc = devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"] == "Dolum PLC")
        .unwrap()
        .clone();
    let (plc_id, host) = (id(&plc), plc["host"].as_str().unwrap());
    let list = format!("/devices/{plc_id}/versions");

    // The first backup needs nobody to ask for it.
    let v = s
        .wait(&list, |v| v.as_array().is_some_and(|v| v.len() == 1))
        .await;
    let first = v[0].clone();
    assert_eq!(
        (&first["reason"], &first["actor"]),
        (&json!("schedule"), &json!(""))
    );
    assert_eq!(first["identity"]["order_code"], "6ES7 315-2EH14-0AB0");

    // The version is there a moment before its job ends, and until then a new request
    // only gets the running job.
    s.wait("/jobs", |v| {
        let mut own = v.as_array().unwrap().iter();
        own.all(|j| j["device_id"] != plc_id || !j["finished_at"].is_null())
    })
    .await;

    // An unchanged program makes no new version.
    let backup = format!("/devices/{plc_id}/backup");
    let job = s.send("POST", &backup, json!({})).await;
    assert_eq!(job.status, 200, "{}", job.body);
    let finished = |jobs: &Value, job: &str| {
        jobs.as_array()
            .unwrap()
            .iter()
            .any(|j| j["id"] == job && !j["finished_at"].is_null())
    };
    let job = id(&job.body).to_string();
    let jobs = s.wait("/jobs", |v| finished(v, &job)).await;
    let done = jobs
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["id"] == job.as_str())
        .unwrap();
    assert_eq!(
        (&done["state"], &done["result"]["unchanged"]),
        (&json!("done"), &json!(true))
    );

    assert_eq!(
        s.send("POST", &format!("/demo/{host}"), json!("edit_program"))
            .await
            .status,
        204
    );
    s.send("POST", &backup, json!({ "note": "Bakım sonrası" }))
        .await;
    let v = s
        .wait(&list, |v| v.as_array().is_some_and(|v| v.len() == 2))
        .await;
    let second = &v[0];
    assert_eq!(
        (&second["number"], &second["note"]),
        (&json!(2), &json!("Bakım sonrası"))
    );
    let changed: Vec<_> = second["changes"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert_eq!(changed, ["blocks.json", "blocks/FC1.mc7"]);
    let events = s.get("/events").await.body;
    assert!(events.to_string().contains("program.changed"), "{events}");

    let r = s
        .get(&format!("/versions/{}/compare/{}", id(second), id(&first)))
        .await;
    assert_eq!(r.body[1]["path"], "blocks/FC1.mc7", "{}", r.body);
    let r = s
        .get(&format!(
            "/versions/{}/file?path=blocks/FC1.mc7",
            id(second)
        ))
        .await;
    assert_eq!((r.status, &r.bytes[..2]), (200, &[0x70, 0x70][..]));
    let r = s.get(&format!("/versions/{}/zip", id(second))).await;
    assert_eq!((r.status, &r.bytes[..4]), (200, &b"PK\x03\x04"[..]));
    assert!(
        r.head.contains("filename*=utf-8''dolum%20plc%20v2.zip"),
        "{}",
        r.head
    );

    // A read protection is reported and left alone.
    s.send("POST", &format!("/demo/{host}"), json!("protect"))
        .await;
    s.send("POST", &backup, json!({})).await;
    let failed = |v: &Value| {
        let mut all = v.as_array().unwrap().iter();
        all.any(|b| b["device_id"] == plc_id && b["error_kind"] == "protected")
    };
    let states = s.wait("/backups", failed).await;
    let state = states
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["device_id"] == plc_id)
        .unwrap();
    assert_eq!(
        (&state["failures"], &state["device_version"]),
        (&json!(1), &json!(2))
    );
    assert!(
        s.get("/events")
            .await
            .body
            .to_string()
            .contains("backup.failed")
    );

    let approve = json!({ "approved": true });
    let r = s
        .send("PATCH", &format!("/versions/{}", id(second)), approve)
        .await;
    assert_eq!(r.body["approved_by"], "admin");
    assert_eq!(s.get("/audit/verify").await.status, 200);
}

/// Reads a gzip answer with the reader of archives, which also checks the sum.
fn unpacked(gzip: &[u8]) -> Vec<u8> {
    let (head, rest) = gzip.split_at(10);
    assert_eq!(head[..4], [0x1f, 0x8b, 8, 0]);
    let (packed, end) = rest.split_at(rest.len() - 8);
    let mut zip = b"PK\x03\x04\x14\0\0\0\x08\0\0\0\0\0".to_vec();
    zip.extend(&end[..4]);
    zip.extend((packed.len() as u32).to_le_bytes());
    zip.extend(&end[4..]);
    zip.extend([0; 4]);
    zip.extend(packed);
    let mut plain = Vec::new();
    let mut zip = zip.as_slice();
    let mut file = zip::read::read_zipfile_from_stream(&mut zip)
        .unwrap()
        .unwrap();
    file.read_to_end(&mut plain).unwrap();
    plain
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_long_history_travels_packed() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let area = s.get("/areas").await.body[0]["id"].clone();
    let new = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "Pres" });
    let device = s.send("POST", "/devices", new).await.body;
    let list = format!("/devices/{}/versions", id(&device));
    let ask = async |ways: &str| {
        let head = format!(
            "GET /api/v1{list} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nCookie: otc_session={}\r\nAccept-Encoding: {ways}\r\n\r\n",
            s.addr, s.cookie
        );
        s.raw(head).await
    };

    let short = ask("gzip").await;
    assert_eq!((short.status, &short.body), (200, &json!([])));
    assert!(!short.head.contains("content-encoding"), "{}", short.head);

    let names: Vec<_> = (0..150)
        .map(|i| format!("{}_{i}.scl", "istasyon".repeat(10)))
        .collect();
    for n in 0..5 {
        let text = format!("A := {n};");
        let files: Vec<_> = names.iter().map(|f| (&**f, text.as_bytes())).collect();
        assert_eq!(s.upload(&list, &files, "").await.status, 200);
    }
    let plain = s.get(&list).await;
    assert_eq!(plain.body.as_array().unwrap().len(), 5);
    assert!(plain.head.contains("vary: accept-encoding"));
    let packed = ask("deflate, gzip;q=0.8, br").await;
    assert!(
        packed.head.contains("content-encoding: gzip"),
        "{}",
        packed.head
    );
    assert!(packed.head.contains("content-type: application/json"));
    assert!(packed.bytes.len() * 5 < plain.bytes.len());
    assert!(unpacked(&packed.bytes) == plain.bytes);
    // Who does not know the way, or refuses it, gets the list as it is.
    for ways in ["br", "gzip;q=0, br"] {
        assert!(ask(ways).await.bytes == plain.bytes, "{ways}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn engineering_files_come_from_uploads_and_folders() {
    let mut s = Server::start().await;
    s.set_up(false).await;
    let area = s.get("/areas").await.body[0]["id"].clone();
    let new = json!({ "area_id": area, "model_id": "generic.plc.compact", "name": "Pres" });
    let device = s.send("POST", "/devices", new).await.body;
    let list = format!("/devices/{}/versions", id(&device));

    let r = s
        .upload(&list, &[("C:\\iş\\hat.scl", b"A := 1;\r\n")], "İlk")
        .await;
    assert_eq!(
        (r.status, &r.body["number"]),
        (200, &json!(1)),
        "{}",
        r.body
    );
    assert_eq!(
        s.upload(&list, &[("hat.scl", b"A := 1;\r\n")], "")
            .await
            .status,
        204
    );
    let r = s
        .upload(
            &list,
            &[("hat.scl", b"A := 2;\r\n"), ("io.csv", b"a;b")],
            "",
        )
        .await;
    let second = r.body.clone();
    assert_eq!(
        (&second["number"], &second["files"]),
        (&json!(2), &json!(2))
    );
    assert_eq!(s.upload(&list, &[("..", b"x")], "").await.status, 422);
    assert_eq!(s.upload(&list, &[], "").await.status, 422);

    let folder = s.dir.path().join("Hat 1");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("line.scl"), "B := 1;").unwrap();
    // Files last touched long ago are taken at the first look.
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let file = std::fs::File::options()
        .write(true)
        .open(folder.join("line.scl"))
        .unwrap();
    file.set_modified(old).unwrap();
    drop(file);
    let watches = format!("/devices/{}/watches", id(&device));
    let r = s
        .send(
            "POST",
            &watches,
            json!({ "path": folder, "pattern": "*.scl" }),
        )
        .await;
    assert_eq!(
        (r.status, &r.body["prefix"]),
        (200, &json!("Hat 1")),
        "{}",
        r.body
    );
    let relative = json!({ "path": "Hat 1", "pattern": "" });
    assert_eq!(s.send("POST", &watches, relative).await.status, 422);

    let v = s
        .wait(&list, |v| v.as_array().is_some_and(|v| v.len() == 3))
        .await;
    assert_eq!(
        (&v[0]["reason"], &v[0]["files"]),
        (&json!("folder"), &json!(3))
    );
    let detail = s.get(&format!("/versions/{}", id(&v[0]))).await.body;
    let paths: Vec<_> = detail["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["Hat 1/line.scl", "hat.scl", "io.csv"]);

    // A stored file that rotted on the disk must never be handed out as the original.
    let sha = detail["files"][1]["sha256"].as_str().unwrap();
    let stored = s.get("/state").await.body["storage"]
        .as_str()
        .map(std::path::PathBuf::from)
        .unwrap()
        .join("objects")
        .join(&sha[..2])
        .join(&sha[2..4])
        .join(sha);
    let mut perms = std::fs::metadata(&stored).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(&stored, perms).unwrap();
    std::fs::write(&stored, "A := 9;\r\n").unwrap();
    let file = format!("/versions/{}/file?path=hat.scl", id(&v[0]));
    let r = s.get(&file).await;
    assert_eq!((r.status, &r.body["code"]), (409, &json!("file_damaged")));
    let r = s.get(&format!("/versions/{}/zip", id(&v[0]))).await;
    assert_eq!((r.status, &r.body["code"]), (409, &json!("file_damaged")));
}

/// The demonstration is useless if "another program" is now and then the same one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_program_change_of_the_demo_plant_is_noticed() {
    let mut s = Server::start().await;
    s.set_up(true).await;
    let devices = s.get("/devices").await.body;
    let demo = s.get("/demo").await.body;
    let drivers = s.get("/drivers").await.body;
    // The others only tell that there is another program; see `seen.rs`.
    let is_read = |device: &&Value| {
        let driver = &device["driver"];
        let mut drivers = drivers.as_array().unwrap().iter();
        let driver = drivers.find(|d| d["id"] == *driver).unwrap();
        let mut can = driver["capabilities"].as_array().unwrap().iter();
        can.any(|c| c["function"] == "program_read" && c["access"] == "automatic")
    };
    let changeable = |device: &&Value| {
        let mut units = demo.as_array().unwrap().iter();
        let unit = units.find(|u| u["host"] == device["host"]);
        unit.is_some_and(|u| u["actions"].to_string().contains("edit_program"))
    };
    let all = devices.as_array().unwrap().iter();
    let all: Vec<&Value> = all.filter(changeable).filter(is_read).collect();
    assert!(all.len() >= 5, "{demo}");
    let watch = async |device: &Value| {
        let host = device["host"].as_str().unwrap();
        let path = |what| format!("/devices/{}/{what}", id(device));
        for count in 1..=3 {
            let v = s
                .wait(&path("versions"), |v| {
                    v.as_array().is_some_and(|v| v.len() >= count)
                })
                .await;
            assert_eq!(v.as_array().unwrap().len(), count, "{}", device["name"]);
            if count == 3 {
                break;
            }
            let edit = s
                .send("POST", &format!("/demo/{host}"), json!("edit_program"))
                .await;
            assert_eq!(edit.status, 204, "{}", edit.body);
            s.wait("/jobs", |v| {
                let mut jobs = v.as_array().unwrap().iter();
                jobs.all(|j| j["device_id"] != device["id"] || !j["finished_at"].is_null())
            })
            .await;
            let backup = s.send("POST", &path("backup"), json!({})).await;
            assert_eq!(backup.status, 200, "{}", backup.body);
        }
    };
    futures_util::future::join_all(all.into_iter().map(watch)).await;
}
