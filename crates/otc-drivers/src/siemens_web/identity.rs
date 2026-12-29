//! Who the CPU is, and what tells that its program has changed.

use otc_core::{Confidence, DriverError, DriverResult, Fingerprint, Identity, sha256_hex};
use serde_json::{Value, json};

use super::{
    answer::{Checksums, CpuType, ModuleName, Node, Nodes, Plate, Project, Safety, StationName},
    permit::Call,
    session::Cpu,
};
use crate::boards::text::cleaned;

const TYPE: &str = "Plc.ReadCpuType";
const STATION: &str = "Plc.ReadStationName";
const MODULE: &str = "Plc.ReadModuleName";
const PLATE: &str = "Modules.ReadIdentificationMaintenance";
const NODES: &str = "Modules.Browse";
const PROJECT: &str = "Project.ReadInformation";
const SAFETY: &str = "Failsafe.ReadParameters";

/// The newest method that is present, with the S7-1500 version that brought it.
const SINCE: [(&str, &str); 5] = [
    ("Modules.UpdateFirmware", "V4.2"),
    (TYPE, "V4.0"),
    ("Alarms.Browse", "V3.1"),
    ("Plc.CreateBackup", "V3.0"),
    ("Api.BrowseTickets", "V2.9"),
];

/// Type and names need no account, the name plate does. Up to V3.1 there is nothing to read.
pub async fn read(cpu: &mut Cpu) -> DriverResult<Identity> {
    if cpu.has(PLATE) && cpu.has_account() {
        cpu.enter().await?;
    }
    let mut calls = vec![Call::plain(TYPE), Call::plain(STATION)];
    // Without a session nobody knows which CPU of an R/H system this is.
    if cpu.is_signed_in() || !cpu.has("Redundancy.ReadSystemInformation") {
        calls.push(Call::sided(MODULE, cpu.side));
    }
    if cpu.is_signed_in() {
        calls.push(Call::plain(PROJECT));
        if let Some(hwid) = plate_of(cpu).await? {
            let params = vec![
                ("hwid", json!(hwid)),
                ("number", json!(0)),
                ("type", json!("actual")),
            ];
            calls.push(Call::with(PLATE, params));
        }
    }
    let mut answers = cpu.ask(calls).await?;

    let mut id = Identity {
        vendor: Some("Siemens".into()),
        ..Identity::default()
    };
    let shown = |text: String| cleaned(&Some(text), 100);
    if let Some(kind) = answers.spare::<CpuType>(TYPE) {
        id.model = shown(kind.product_name);
        id.order_code = shown(kind.order_number);
    }
    if let Some(Plate { data }) = answers.spare(PLATE) {
        let v = data.software_revision;
        id.order_code = shown(data.order_number).or(id.order_code);
        id.serial = shown(data.serial_number);
        id.hardware = data.hardware_revision.map(|n| n.to_string());
        id.firmware = shown(format!("{}{}.{}.{}", v.kind, v.major, v.minor, v.patch));
    }
    let station: Option<StationName> = answers.spare(STATION);
    id.name = station.and_then(|s| shown(s.station_name));
    let module: Option<ModuleName> = answers.spare(MODULE);
    let mut extra = vec![("module_name", module.map(|m| m.module_name))];
    if let Some(project) = answers.spare::<Project>(PROJECT) {
        extra.push(("project", project.project_name));
        for v in project.versions {
            match v.source.as_str() {
                "tia_portal" => extra.push(("tia_portal", Some(v.version))),
                "step_7_safety" => extra.push(("step_7_safety", Some(v.version))),
                _ => {}
            }
        }
    }
    if id.firmware.is_none() {
        // Says what the methods are like and not which version runs: a first S7-1200 G2
        // offers the same as an S7-1500 V3.1.
        let since = SINCE.iter().find(|(method, _)| cpu.has(method));
        let version = since.map_or("V2.8", |(_, version)| version);
        extra.push(("web_api_like", Some(format!("S7-1500 {version}+"))));
    }
    for (key, value) in extra {
        if let Some(value) = value.and_then(shown) {
            id.extra.insert(key.into(), value);
        }
    }
    Ok(id)
}

/// The identifier of the CPU after the hardware configuration has confirmed it, so that no
/// other module's plate passes for that of the CPU. The two of an R/H system are fixed.
async fn plate_of(cpu: &mut Cpu) -> DriverResult<Option<u16>> {
    let hwid = cpu.hwid();
    if cpu.side.is_some() || !cpu.has(PLATE) || !cpu.has(NODES) {
        return Ok(Some(hwid));
    }
    let roots: Option<Nodes> = cpu.ask(vec![Call::plain(NODES)]).await?.spare(NODES);
    let mut roots = roots.into_iter().flat_map(|r| r.nodes);
    let Some(rack) = roots.find(|n| n.subtype.as_deref() == Some("central_device")) else {
        return Ok(None);
    };
    let params = vec![("hwid", json!(rack.hwid)), ("mode", json!("children"))];
    let mut answers = cpu.ask(vec![Call::with(NODES, params)]).await?;
    let below: Option<Nodes> = answers.spare(NODES);
    let modules = below.into_iter().flat_map(|b| b.nodes);
    let is_cpu = |n: Node| n.hwid == hwid && n.subtype.as_deref() == Some("cpu");
    Ok(modules.flat_map(|n| n.children).any(is_cpu).then_some(hwid))
}

/// Checksums that TIA Portal calculated and also shows. The hardware configuration is not
/// part of them.
pub async fn fingerprint(cpu: &mut Cpu) -> DriverResult<Fingerprint> {
    let none = |why: &str| Err(DriverError::Unsupported(why.into()));
    if !cpu.has(PROJECT) && !cpu.has(SAFETY) {
        return none("this CPU has no checksum of its program; it needs firmware V4.2");
    }
    cpu.enter().await?;
    let hwid = vec![("hwid", json!(cpu.hwid()))];
    let calls = vec![Call::plain(PROJECT), Call::with(SAFETY, hwid)];
    let mut answers = cpu.ask(calls).await?;
    let project: Option<Project> = answers.take(PROJECT)?;
    // 1100: the CPU has no safety program.
    let safety: Option<Safety> = match answers.code(SAFETY) {
        Some(1100) => None,
        _ => answers.take(SAFETY)?,
    };

    let mut parts = std::collections::BTreeMap::new();
    if let Some(sums) = project.and_then(|p| p.checksums) {
        let Checksums {
            plc_program_standard_blocks: blocks,
            text_lists,
        } = sums;
        for (name, sum) in [("standard_blocks", blocks), ("text_lists", text_lists)] {
            if !(1..=64).contains(&sum.len()) || !sum.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(DriverError::protocol("the CPU gave no usable checksum"));
            }
            parts.insert(name.to_owned(), sum);
        }
    }
    let has_blocks = !parts.is_empty();
    let is_failsafe = safety.is_some();
    // Missing while the safety mode is off.
    let program = safety.and_then(|s| s.parameters);
    let has_safety = program.is_some();
    if let Some(program) = program {
        let signature = match program.collective_signature {
            Value::String(text) => text,
            Value::Null => String::new(),
            other => other.to_string(),
        };
        for (name, value) in [
            ("safety_program", signature),
            ("safety_changed", program.last_f_program_modification),
        ] {
            if !(1..=64).contains(&value.len()) {
                return Err(DriverError::protocol("the CPU gave no usable F signature"));
            }
            parts.insert(name.to_owned(), value);
        }
    }
    let method = match (has_blocks, has_safety) {
        (true, true) => "TIA Portal checksums of blocks and text lists, F signature",
        (true, false) if is_failsafe => {
            "TIA Portal checksums of blocks and text lists; the safety mode is off and the \
             safety program not covered"
        }
        (true, false) => "TIA Portal checksums of blocks and text lists",
        (false, true) => "F signature; standard blocks are not covered",
        (false, false) => {
            return none(
                "the CPU gives no checksum: before V4.2 only an active safety program has one",
            );
        }
    };
    let joined: String = parts.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    Ok(Fingerprint {
        method: method.into(),
        value: sha256_hex(joined.as_bytes()),
        confidence: Confidence::Exact,
        parts,
    })
}
