//! Describes firmware files. The machine code itself is never shown, and the settings
//! area of a board, which holds its passwords, is only named.

use super::out::{Lines, Output};
use crate::Lang;
use crate::esp::{self, EspProgram, Kind, Partition};

/// Factory, sixteen for loading and test. More only cost time.
const MAX_APPS: usize = 18;

pub fn read(bytes: &[u8], out: &mut Output) -> Result<(), String> {
    match esp::kind(bytes) {
        Some(Kind::Program) => {
            let program = esp::program(bytes)?;
            add_program("program", &program, out);
        }
        Some(Kind::Table) => add_table(&esp::partitions(bytes)?, out),
        Some(Kind::Flash) => {
            let partitions = esp::flash_partitions(bytes)?;
            add_table(&partitions, out);
            for p in partitions.iter().filter(|p| p.is_app()).take(MAX_APPS) {
                match bytes.get(p.offset..) {
                    // An erased partition is not worth a word.
                    Some([0xFF, ..]) | Some([]) | None => {}
                    Some(rest) => {
                        let area = &rest[..rest.len().min(p.size)];
                        match esp::program(area) {
                            Ok(program) => add_program(&p.name, &program, out),
                            Err(reason) => add_reason(&p.name, &reason, out),
                        }
                    }
                }
            }
        }
        None => return Err("not a firmware file of an Espressif chip, or damaged".into()),
    }
    Ok(())
}

fn add_table(partitions: &[Partition], out: &mut Output) {
    let mut lines = Lines::default();
    for p in partitions {
        let mut line = format!(
            "{}: {}, start 0x{:x}, {} KB",
            p.name,
            p.type_name(),
            p.offset,
            p.size / 1024
        );
        for (set, word) in [(p.encrypted, "encrypted"), (p.read_only, "read-only")] {
            if set {
                line.push_str(", ");
                line.push_str(word);
            }
        }
        if p.may_hold_secrets() {
            line.push_str(" // may hold passwords, content not shown");
        }
        lines.line(0, &line);
    }
    out.add(&["partitions"], Lang::Data, lines);
}

fn add_program(name: &str, program: &EspProgram, out: &mut Output) {
    let mut lines = Lines::default();
    let mut put = |key: &str, value: &str| {
        if !value.is_empty() {
            lines.line(0, &format!("{key}: {value}"));
        }
    };
    put("chip", &program.chip);
    if let Some(d) = &program.description {
        put("project", &d.project);
        put("version", &d.version);
        put("built", &d.built);
        put("ESP-IDF", &d.idf);
        put("ELF SHA-256", &d.elf_sha256);
        if d.secure_version > 0 {
            put("secure version", &d.secure_version.to_string());
        }
    }
    put("size", &format!("{} bytes", program.size));
    put("SHA-256", &program.sha256);
    out.add(&["firmware", name], Lang::Data, lines);
}

fn add_reason(name: &str, reason: &str, out: &mut Output) {
    let mut lines = Lines::default();
    lines.line(0, &format!("not readable: {reason}"));
    out.add(&["firmware", name], Lang::Data, lines);
}
