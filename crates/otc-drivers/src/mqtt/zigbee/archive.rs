//! Looks into a backup, in memory only: is it whole, and does it hold the network of the
//! stick that is in use?

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

const MAX_ENTRIES: usize = 10_000;
/// All files together, unpacked.
const MAX_UNPACKED: u64 = 256 << 20;
/// Without these the installation does not come back.
const NEEDED: [&str; 2] = ["configuration.yaml", "database.db"];
const COORDINATOR: &str = "coordinator_backup.json";
const COORDINATOR_FORMAT: &str = "zigpy/open-coordinator-backup";
const FRESH: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// Reads every file to its end, which compares its checksum. Says whether the archive holds
/// a fresh copy of the coordinator with this IEEE address.
pub fn check(zip: &[u8], coordinator: Option<&str>) -> Result<bool, String> {
    check_within(MAX_UNPACKED, zip, coordinator)
}

fn check_within(limit: u64, zip: &[u8], coordinator: Option<&str>) -> Result<bool, String> {
    let mut archive = ZipArchive::new(Cursor::new(zip)).map_err(|_| "it is no whole ZIP file")?;
    if archive.len() > MAX_ENTRIES || archive.has_duplicate_names() {
        return Err("its list of files is not usable".into());
    }
    let mut left = limit;
    let mut missing = NEEDED.to_vec();
    let mut has_coordinator = false;
    for index in 0..archive.len() {
        let damaged = |_| "a file in it is damaged or locked";
        let mut entry = archive.by_index(index).map_err(damaged)?;
        // A person will unpack it.
        if entry.enclosed_name().is_none() || entry.is_symlink() {
            return Err("a file in it leads out of the folder".into());
        }
        let name = entry.name().map_err(damaged)?.into_owned();
        missing.retain(|needed| *needed != name);
        let mut limited = entry.by_ref().take(left + 1);
        let read = if name == COORDINATOR {
            let mut content = Vec::new();
            let read = limited.read_to_end(&mut content);
            has_coordinator = is_copy_of(&content, coordinator);
            read.map(|n| n as u64)
        } else {
            std::io::copy(&mut limited, &mut std::io::sink())
        };
        let read = read.map_err(|_| "a file in it is damaged")?;
        left = left
            .checked_sub(read)
            .ok_or("it unpacks to more than OTCenter takes")?;
    }
    match missing.first() {
        Some(name) => Err(format!("{name} is missing in it")),
        None => Ok(has_coordinator),
    }
}

/// The file may be left over from an older stick, and nobody but us notices.
fn is_copy_of(content: &[u8], coordinator: Option<&str>) -> bool {
    let Ok(copy) = serde_json::from_slice::<Value>(content) else {
        return false;
    };
    let text = |path: &str| copy.pointer(path).and_then(Value::as_str);
    let date = text("/metadata/internal/date").and_then(|d| d.parse::<jiff::Timestamp>().ok());
    let now = jiff::Timestamp::now();
    text("/metadata/format") == Some(COORDINATOR_FORMAT)
        && date.is_some_and(|d| now.duration_since(d).abs() <= FRESH)
        && text("/coordinator_ieee")
            .zip(coordinator)
            .is_some_and(|(copy, known)| is_same_address(copy, known))
}

/// Sticks of the kind zStack write the address as it is read, EmberZNet the other way round.
fn is_same_address(copy: &str, known: &str) -> bool {
    let bytes = |text: &str| -> Option<Vec<u8>> {
        let digits = text.trim_start_matches("0x");
        let pairs = (0..digits.len()).step_by(2).map(|i| digits.get(i..i + 2));
        let bytes = pairs.map(|pair| u8::from_str_radix(pair?, 16).ok());
        bytes.collect::<Option<Vec<u8>>>().filter(|b| b.len() == 8)
    };
    let (Some(mut copy), Some(known)) = (bytes(copy), bytes(known)) else {
        return false;
    };
    copy == known || {
        copy.reverse();
        copy == known
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use serde_json::json;
    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    const STICK: &str = "0x00124b0001020304";

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn with(more: &[(&str, &[u8])]) -> Vec<u8> {
        let mut files: Vec<(&str, &[u8])> = vec![
            ("configuration.yaml", b"mqtt:\n"),
            ("database.db", b"{\"id\":1}\n"),
        ];
        files.extend(more);
        zip_of(&files)
    }

    fn copy(ieee: &str, age_hours: i64) -> Vec<u8> {
        let date = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(age_hours);
        let copy = json!({
            "metadata": { "format": COORDINATOR_FORMAT, "internal": { "date": date.to_string() } },
            "coordinator_ieee": ieee,
        });
        copy.to_string().into_bytes()
    }

    #[test]
    fn only_a_fresh_copy_of_the_same_stick_counts() {
        let of = |file: &[u8], known| check(&with(&[(COORDINATOR, file)]), known);
        assert_eq!(of(&copy("00124b0001020304", 0), Some(STICK)), Ok(true));
        assert_eq!(of(&copy("0403020100_4b1200", 0), Some(STICK)), Ok(false));
        assert_eq!(of(&copy("04030201004b1200", 0), Some(STICK)), Ok(true));
        assert_eq!(of(&copy("00124b0001020304", 30), Some(STICK)), Ok(false));
        assert_eq!(of(&copy("00124b0001020304", -30), Some(STICK)), Ok(false));
        assert_eq!(of(&copy("00124b0099999999", 0), Some(STICK)), Ok(false));
        assert_eq!(of(&copy("00124b0001020304", 0), None), Ok(false));
        assert_eq!(of(b"{}", Some(STICK)), Ok(false));
        assert_eq!(of("ş0ş0ş0ş0".as_bytes(), Some(STICK)), Ok(false));
        assert_eq!(check(&with(&[]), Some(STICK)), Ok(false));
    }

    #[test]
    fn a_damaged_or_incomplete_archive_is_refused() {
        let whole = with(&[("state.json", b"a rather unusual content")]);
        assert!(check(&whole, None).is_ok());
        for cut in [0, 30, whole.len() / 2, whole.len() - 1] {
            assert!(check(&whole[..cut], None).is_err(), "{cut}");
        }
        let mut changed = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for name in NEEDED {
            changed.start_file(name, stored).unwrap();
            changed.write_all(b"unusual content").unwrap();
        }
        let mut changed = changed.finish().unwrap().into_inner();
        assert!(check(&changed, None).is_ok());
        let at = changed.windows(7).position(|w| w == b"unusual").unwrap();
        changed[at] ^= 1;
        assert_eq!(check(&changed, None), Err("a file in it is damaged".into()));
        assert_eq!(
            check(&zip_of(&[("configuration.yaml", b"")]), None),
            Err("database.db is missing in it".into())
        );
        assert!(check(&with(&[("../run.sh", b"x")]), None).is_err());
    }

    #[test]
    fn an_archive_that_grows_without_end_is_refused() {
        let zeros = [0; 6000];
        let big = with(&[("a", &zeros), ("b", &zeros)]);
        assert!(big.len() < 1000);
        assert_eq!(check_within(20_000, &big, None), Ok(false));
        let e = check_within(10_000, &big, None).unwrap_err();
        assert!(e.contains("unpacks to more"), "{e}");
    }
}
