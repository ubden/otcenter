//! The board of the virtual plant takes programs like a real one: two versions lie in its
//! history, and it trusts this server.

use otc_sim::mqtt::{NodeProgram, NodeState, NodeTrust, program_file};
use otc_store::{Reason, StoreError, Stream, devices, last_version, running_program};

use super::{PLANT, Unit};
use crate::{
    App,
    error::{ApiError, ApiResult},
    history::Original,
    load::JobKey,
};

const FILE: &str = "dolum-olcum.bin";

/// The program that the board runs, and the one that can be loaded.
fn programs() -> [(NodeProgram, &'static str); 2] {
    let program = |version: &str, elf: &str| NodeProgram {
        project: "dolum-olcum".into(),
        version: version.into(),
        elf: elf.repeat(32),
    };
    [
        (program("1.4.0", "3f"), "Karttaki program"),
        (program("1.5.0", "4e"), "Basınç daha sık ölçülüyor"),
    ]
}

/// Fills the history of the board, and lets it run what it ran at the last start. The plant
/// is worth having without that, too.
pub async fn prepare(app: &App) {
    if let Err(e) = fill(app).await {
        tracing::warn!("cannot prepare the virtual board: {} {}", e.code, e.detail);
    }
}

async fn fill(app: &App) -> ApiResult<()> {
    let hosts = PLANT.iter().filter(|s| s.kind == "otc-node");
    for host in hosts.map(|s| s.host) {
        let known = app
            .db
            .run(move |c| {
                let Some(d) = devices(c)?.into_iter().find(|d| d.host == host) else {
                    return Ok(None);
                };
                let empty = last_version(c, &d.id, Stream::Project)?.is_none();
                Ok(Some((empty, running_program(c, &d.id)?, d.id)))
            })
            .await?;
        // Somebody may have removed the board.
        let Some((empty, runs, device_id)) = known else {
            continue;
        };
        if empty {
            store(app, &device_id).await?;
        }
        let runs = runs.and_then(|r| r.elf);
        let last = programs().into_iter().map(|(p, _)| p);
        if let Some(p) = last.into_iter().find(|p| Some(&p.elf) == runs.as_ref()) {
            change(app, |s| {
                (s.project, s.version, s.elf) =
                    (p.project.clone(), p.version.clone(), p.elf.clone());
            });
        }
    }
    Ok(())
}

async fn store(app: &App, device_id: &str) -> ApiResult<()> {
    let archive = app.archive().await?;
    for (program, note) in programs() {
        let archive = archive.clone();
        let kept = tokio::task::spawn_blocking(move || {
            let bytes = program_file("esp32", (0, 399), &program, 48 * 1024);
            Ok::<_, StoreError>((archive.blobs.put(&bytes)?, bytes.len() as u64))
        });
        let (sha256, size) = kept.await.map_err(ApiError::internal)??;
        let file = Original {
            path: FILE.into(),
            class: None,
            sha256,
            size,
        };
        let (reason, actor) = (Reason::Import, "demo".to_owned());
        app.record_project(device_id, None, vec![file], reason, actor, note.into())
            .await?;
    }
    Ok(())
}

/// Tells the board the key and the certificate of this server, as a person does with a real
/// one, and again whenever the network access was switched on.
pub async fn introduce(app: App) {
    let mut network = app.network.state.subscribe();
    loop {
        let certificate = network.borrow_and_update().fingerprint.clone();
        match (JobKey::of(&app).await, certificate) {
            (Ok(key), Some(certificate)) => {
                let key = key.public().to_vec();
                let trust = NodeTrust { key, certificate };
                change(&app, |s| s.trust = Some(trust.clone()));
            }
            (Err(e), _) => tracing::warn!("the virtual board has no key: {}", e.code),
            _ => {}
        }
        if network.changed().await.is_err() {
            return;
        }
    }
}

fn change(app: &App, f: impl Fn(&mut NodeState)) {
    for unit in app.demo.0.lock().unwrap().values() {
        if let Unit::Node(node, _) = unit {
            node.set(&f);
        }
    }
}
