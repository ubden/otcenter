//! What a stored file says about itself, and whether it suits a board.

use otc_core::sha256_hex;
use otc_drivers::mqtt::load::Running;
use otc_formats::esp;
use otc_store::{Version, VersionFile};
use serde::Serialize;
use ts_rs::TS;

use crate::error::{ApiError, ApiResult};

/// Id of the format in the history.
pub const FORMAT: &str = "espprogram";
/// The largest file that is loaded. The flash memory of nearly all boards is smaller.
const LARGEST: u64 = 16 << 20;
const ESP8266: &str = "esp8266";
/// The generation whose old header field holds the minor and not the major revision.
const ESP32C3: &str = "esp32c3";

/// A program that can be loaded into a board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LoadProgram {
    /// Path inside the version.
    pub file: String,
    pub size: u64,
    pub sha256: String,
    pub chip: String,
    /// Chip revisions that it was built for, as major * 100 + minor. Without a limit upwards
    /// the highest is `null`.
    pub lowest: u16,
    pub highest: Option<u16>,
    pub project: String,
    pub version: String,
    /// What the board calls this program once it runs.
    pub elf: String,
}

fn doubt(code: &str, detail: impl Into<String>) -> ApiError {
    ApiError::new(axum::http::StatusCode::CONFLICT, code, detail)
}

/// The one program of a version.
pub fn choose(files: Vec<VersionFile>) -> ApiResult<VersionFile> {
    let mut programs: Vec<_> = files.into_iter().filter(|f| f.format == FORMAT).collect();
    if programs.len() > 1 {
        let names: Vec<_> = programs.into_iter().map(|f| f.path).collect();
        return Err(doubt("load_several_programs", names.join(", ")));
    }
    let program = programs.pop().ok_or_else(|| doubt("load_no_program", ""))?;
    if program.size > LARGEST {
        return Err(doubt("load_too_large", program.path));
    }
    Ok(program)
}

/// Reads a program whose bytes were just compared with their hash.
pub fn examine(bytes: &[u8], of: &Version, file: VersionFile) -> ApiResult<LoadProgram> {
    let found = esp::program(bytes).map_err(|e| doubt("load_damaged", e))?;
    let (project, version, elf) = if found.chip == ESP8266 {
        // Such a file carries no names, and the board reports the hash of the whole file.
        let name = file.path.rsplit('/').next().unwrap_or_default();
        let name = name.strip_suffix(".bin").unwrap_or(name);
        (name.into(), format!("v{}", of.number), file.sha256.clone())
    } else {
        let named = found.description.filter(|d| !d.elf_sha256.is_empty());
        let d = named.ok_or_else(|| doubt("load_unnamed", &file.path))?;
        (d.project, d.version, d.elf_sha256)
    };
    let (lowest, highest) = revisions(&found.chip, bytes);
    Ok(LoadProgram {
        file: file.path,
        size: file.size,
        sha256: file.sha256,
        chip: found.chip,
        lowest,
        highest,
        project,
        version,
        elf,
    })
}

/// What a board reports while it runs this file.
pub fn mark(bytes: &[u8]) -> Option<String> {
    let found = esp::program(bytes).ok()?;
    if found.chip == ESP8266 {
        return Some(sha256_hex(bytes));
    }
    let elf = found.description?.elf_sha256;
    (!elf.is_empty()).then_some(elf)
}

/// `min_chip_rev_full` and `max_chip_rev_full` of `esp_image_header_t`. Programs from before
/// these fields only have `min_chip_rev`.
fn revisions(chip: &str, bytes: &[u8]) -> (u16, Option<u16>) {
    let Some(header) = bytes.get(..0x13).filter(|_| chip != ESP8266) else {
        return (0, None);
    };
    let number = |at: usize| u16::from_le_bytes([header[at], header[at + 1]]);
    let old = u16::from(header[0x0E]) * if chip == ESP32C3 { 1 } else { 100 };
    let lowest = Some(number(0x0F)).filter(|n| *n > 0).unwrap_or(old);
    (
        lowest,
        Some(number(0x11)).filter(|n| !matches!(n, 0 | 0xFFFF)),
    )
}

fn named(revision: u16) -> String {
    format!("v{}.{}", revision / 100, revision % 100)
}

/// Every reason why this program must not go into this board now.
pub fn compare(p: &LoadProgram, board: &Running) -> Vec<ApiError> {
    let mut doubts = vec![];
    if p.chip != board.chip {
        doubts.push(doubt("load_chip", format!("{} / {}", p.chip, board.chip)));
    } else if let Some(own) = board.revision
        && (own < p.lowest || p.highest.is_some_and(|h| own > h))
    {
        let highest = p.highest.map(named).unwrap_or_default();
        let range = format!("{}–{highest} / {}", named(p.lowest), named(own));
        doubts.push(doubt("load_revision", range));
    }
    if p.elf == board.elf {
        doubts.push(doubt("load_same_program", ""));
    }
    if !board.confirmed {
        doubts.push(doubt("load_on_trial", ""));
    }
    doubts
}

#[cfg(test)]
mod tests {
    use otc_sim::mqtt::{NodeProgram, program_file};

    use super::*;

    fn file(path: &str, format: &str, bytes: &[u8]) -> VersionFile {
        VersionFile {
            path: path.into(),
            class: otc_core::ArtifactClass::Firmware,
            format: format.into(),
            size: bytes.len() as u64,
            sha256: sha256_hex(bytes),
            text_hash: None,
            protected: false,
        }
    }

    fn built(chip: &str, revisions: (u16, u16)) -> Vec<u8> {
        let program = NodeProgram {
            project: "dolum-olcum".into(),
            version: "1.5.0".into(),
            elf: "4e".repeat(32),
        };
        program_file(chip, revisions, &program, 4000)
    }

    fn version() -> Version {
        serde_json::from_value(serde_json::json!({
            "id": "v", "device_id": "d", "number": 7, "stream": "project", "reason": "import", "at": 0,
            "actor": "", "note": "", "commit_id": "", "content_hash": "", "identity": null, "missing": [],
            "restorable": false, "protected": false, "changes": { "files": [], "total": 0 }, "files": 1,
            "size": 1, "approved_by": null, "approved_at": null
        }))
        .unwrap()
    }

    fn read(bytes: &[u8]) -> ApiResult<LoadProgram> {
        examine(bytes, &version(), file("a/dolum.bin", FORMAT, bytes))
    }

    fn board(chip: &str, revision: Option<u16>) -> Running {
        Running {
            chip: chip.into(),
            revision,
            mac: "34:85:18:00:11:22".into(),
            elf: "3f".repeat(32),
            confirmed: true,
        }
    }

    fn codes(doubts: &[ApiError]) -> Vec<&str> {
        doubts.iter().map(|d| d.code.as_str()).collect()
    }

    #[test]
    fn a_version_has_to_hold_exactly_one_program() {
        let code = |files| choose(files).map(|f| f.path).map_err(|e| e.code);
        let program = |name| file(name, FORMAT, b"x");
        assert_eq!(code(vec![]), Err("load_no_program".into()));
        let table = file("partitions.bin", "esppartitions", b"y");
        assert_eq!(code(vec![table.clone()]), Err("load_no_program".into()));
        assert_eq!(code(vec![table, program("a.bin")]), Ok("a.bin".into()));
        let two = choose(vec![program("a.bin"), program("b.bin")]).unwrap_err();
        assert_eq!(
            (&*two.code, &*two.detail),
            ("load_several_programs", "a.bin, b.bin")
        );
        let huge = VersionFile {
            size: LARGEST + 1,
            ..program("a.bin")
        };
        assert_eq!(code(vec![huge]), Err("load_too_large".into()));
    }

    #[test]
    fn a_program_tells_what_it_is() {
        let bytes = built("esp32s3", (2, 199));
        let p = read(&bytes).unwrap();
        assert_eq!((&*p.chip, p.lowest, p.highest), ("esp32s3", 2, Some(199)));
        assert_eq!((&*p.project, &*p.version), ("dolum-olcum", "1.5.0"));
        assert_eq!(
            (p.size, &p.sha256),
            (bytes.len() as u64, &sha256_hex(&bytes))
        );
        assert_eq!(p.elf, "4e".repeat(32));
        assert_eq!(mark(&bytes), Some(p.elf));

        let small = built("esp8266", (0, 0));
        let p = read(&small).unwrap();
        assert_eq!((&*p.project, &*p.version), ("dolum", "v7"));
        assert_eq!((&p.elf, p.highest), (&sha256_hex(&small), None));
        assert_eq!(mark(&small), Some(p.elf));

        let mut broken = bytes;
        broken[900] ^= 1;
        assert_eq!(read(&broken).unwrap_err().code, "load_damaged");
        assert_eq!(mark(&broken), None);
    }

    #[test]
    fn a_program_without_a_fingerprint_is_not_loaded() {
        let program = NodeProgram {
            project: "x".into(),
            version: "1".into(),
            elf: "00".repeat(32),
        };
        let bytes = program_file("esp32", (0, 0), &program, 4000);
        assert_eq!(read(&bytes).unwrap_err().code, "load_unnamed");
    }

    #[test]
    fn revisions_come_from_the_new_fields_or_the_old_one() {
        let mut header = [0; 0x18];
        assert_eq!(revisions("esp32", &header), (0, None));
        header[0x0E] = 3;
        assert_eq!(revisions("esp32", &header), (300, None));
        assert_eq!(revisions("esp32c3", &header), (3, None));
        assert_eq!(revisions("esp8266", &header), (0, None));
        header[0x0F..0x13].copy_from_slice(&[0x2D, 0x01, 0xFF, 0xFF]);
        assert_eq!(revisions("esp32", &header), (301, None));
        header[0x11..0x13].copy_from_slice(&[0x8F, 0x01]);
        assert_eq!(revisions("esp32", &header), (301, Some(399)));
    }

    #[test]
    fn whatever_does_not_fit_is_said() {
        let p = read(&built("esp32s3", (2, 199))).unwrap();
        for (revision, fits) in [
            (None, true),
            (Some(2), true),
            (Some(199), true),
            (Some(1), false),
            (Some(200), false),
        ] {
            let doubts = compare(&p, &board("esp32s3", revision));
            assert_eq!(doubts.is_empty(), fits, "{revision:?}");
        }
        let old = compare(&p, &board("esp32s3", Some(200)));
        assert_eq!(
            (&*old[0].code, &*old[0].detail),
            ("load_revision", "v0.2–v1.99 / v2.0")
        );

        let other = compare(&p, &board("esp32", Some(301)));
        assert_eq!(codes(&other), ["load_chip"]);
        assert_eq!(other[0].detail, "esp32s3 / esp32");
        let trial = Running {
            elf: p.elf.clone(),
            confirmed: false,
            ..board("esp32s3", None)
        };
        assert_eq!(
            codes(&compare(&p, &trial)),
            ["load_same_program", "load_on_trial"]
        );
    }
}
