//! The library for the programs of the boards, as the ZIP that the Arduino IDE takes. It comes
//! with OTCenter, because whoever installed OTCenter has no copy of its source code.

use std::io::{Cursor, Write};

use rust_embed::RustEmbed;
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::error::{ApiError, ApiResult};

/// Everything a program needs, without the tests. A settings file with the passwords of
/// whoever built OTCenter must never be in there.
#[derive(RustEmbed)]
#[folder = "../../boards/otcenter-node/"]
#[include = "library.properties"]
#[include = "README.md"]
#[include = "src/*"]
#[include = "examples/*"]
#[exclude = "*otcenter_config.h"]
struct Files;

const LICENSE: &[u8] = include_bytes!("../../../../LICENSE");

/// The name that `library.properties` gives, and the name of the folder in the ZIP.
const NAME: &str = "OTCenterNode";

/// Name and content of the ZIP.
pub fn library() -> ApiResult<(String, Vec<u8>)> {
    let mut files: Vec<_> = Files::iter()
        .filter_map(|path| Some((Files::get(&path)?.data, path)))
        .collect();
    files.sort_by(|a, b| a.1.cmp(&b.1));
    let version = files.iter().find(|(_, path)| path == "library.properties");
    let version = version
        .and_then(|(data, _)| std::str::from_utf8(data).ok())
        .and_then(|text| text.lines().find_map(|l| l.strip_prefix("version=")))
        .ok_or_else(|| ApiError::internal("the library of the boards is incomplete"))?;
    let name = format!("{NAME}-{}.zip", version.trim());

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let own = [(LICENSE, "LICENSE")];
    let files = files.iter().map(|(data, path)| (&**data, &**path));
    for (data, path) in files.chain(own) {
        zip.start_file(format!("{NAME}/{path}"), SimpleFileOptions::default())
            .map_err(ApiError::internal)?;
        zip.write_all(data)?;
    }
    let zip = zip.finish().map_err(ApiError::internal)?;
    Ok((name, zip.into_inner()))
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use zip::ZipArchive;

    use super::*;

    #[test]
    fn the_library_is_whole_and_holds_no_settings_of_ours() {
        let (name, bytes) = library().unwrap();
        assert!(name.starts_with("OTCenterNode-") && name.ends_with(".zip"));
        assert_eq!(library().unwrap().1, bytes, "the same every time");
        let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let names: Vec<_> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
        for needed in [
            "library.properties",
            "README.md",
            "LICENSE",
            "src/OtcNode.h",
            "src/otcenter_config.example.h",
            "src/otc/loader.cpp",
            "src/esp32/board.cpp",
            "src/esp8266/board.cpp",
            "examples/Basic/Basic.ino",
        ] {
            let path = format!("OTCenterNode/{needed}");
            assert!(names.contains(&path), "{needed} is missing: {names:?}");
        }
        for name in &names {
            assert!(name.starts_with("OTCenterNode/"), "{name}");
            assert!(!name.contains("extras"), "{name}");
            assert!(!name.ends_with("otcenter_config.h"), "{name}");
        }
        assert!(Files::get("src/otcenter_config.h").is_none());

        let mut text = String::new();
        let mut file = zip.by_name("OTCenterNode/library.properties").unwrap();
        file.read_to_string(&mut text).unwrap();
        assert!(text.contains(&format!("name={NAME}")));
    }
}
