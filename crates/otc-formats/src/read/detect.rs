//! Recognises files by content first and by extension second.
//!
//! Signatures that only file statistics sites report are not used: a file is then
//! recognised by its extension alone, which is what the user sees as well.

use otc_core::ArtifactClass::{self, *};
use quick_xml::events::Event;
use quick_xml::reader::Reader as XmlReader;

use super::{mc7, text};
use crate::{Format, Lang, esp, node_red, zigbee};

/// Which reader derives text from a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    /// An undocumented format. Its parts can still be listed when the file turns out to
    /// be a ZIP or CFB container.
    Opaque,
    L5x,
    L5k,
    Smbp,
    Simatic,
    Xef,
    Plcopen,
    Codesys,
    Xml,
    Text(Lang),
    Mc7,
    Esp,
    NodeRed(node_red::Kind),
    /// Holds passwords, so nothing of it is read.
    Secret,
    Zip,
    Cfb,
}

struct Known {
    id: &'static str,
    name: &'static str,
    /// Empty when the format belongs to no single vendor.
    vendor: &'static str,
    class: ArtifactClass,
    reader: Reader,
    /// Lower case; `#` at the end stands for a version number such as in `zap17`.
    extensions: &'static [&'static str],
    /// The extension is also used outside automation, so the content has to fit too.
    common: bool,
}

const fn known(
    id: &'static str,
    name: &'static str,
    vendor: &'static str,
    class: ArtifactClass,
    reader: Reader,
    extensions: &'static [&'static str],
) -> Known {
    Known {
        id,
        name,
        vendor,
        class,
        reader,
        extensions,
        common: false,
    }
}

const fn common(mut k: Known) -> Known {
    k.common = true;
    k
}

use Reader::{Opaque, Text};

const L5X: Known = known(
    "l5x",
    "Logix Designer L5X",
    "rockwell",
    SourceExport,
    Reader::L5x,
    &["l5x"],
);
const SMBP: Known = known(
    "smbp",
    "Machine Expert - Basic project",
    "schneider",
    EditableSource,
    Reader::Smbp,
    &["smbp"],
);
const SIMATIC: Known = known(
    "simaticml",
    "TIA Portal Openness export",
    "siemens",
    SourceExport,
    Reader::Simatic,
    &[],
);
const XEF: Known = known(
    "xef",
    "Control Expert XEF export",
    "schneider",
    SourceExport,
    Reader::Xef,
    &["xef"],
);
const PLCOPEN: Known = known(
    "plcopen",
    "PLCopen / IEC 61131-10 XML",
    "",
    SourceExport,
    Reader::Plcopen,
    &[],
);
const CODESYS: Known = common(known(
    "codesysexport",
    "CODESYS export",
    "",
    SourceExport,
    Reader::Codesys,
    &["export"],
));
const MC7: Known = known(
    "mc7",
    "S7-300/400 compiled block",
    "siemens",
    CompiledApplication,
    Reader::Mc7,
    &["mc7"],
);

/// Recognised by content only: `.bin` says nothing.
const ESP: [Known; 3] = [
    known("espprogram", "ESP program", "", Firmware, Reader::Esp, &[]),
    known(
        "esppartitions",
        "ESP partition table",
        "",
        Configuration,
        Reader::Esp,
        &[],
    ),
    known(
        "espflash",
        "ESP flash copy",
        "",
        DeviceImage,
        Reader::Esp,
        &[],
    ),
];

/// Recognised by content, because every one of them is called `.json` or `.js`.
const NODE_RED: Known = known(
    "nodered",
    "Node-RED flows",
    "",
    EditableSource,
    Reader::NodeRed(node_red::Kind::Flows),
    &[],
);
const NODE_RED_MODULES: Known = known(
    "noderedmodules",
    "Node-RED modules",
    "",
    Configuration,
    Reader::NodeRed(node_red::Kind::Modules),
    &[],
);
const NODE_RED_SECRETS: Known = known(
    "noderedsecrets",
    "Node-RED passwords or settings",
    "",
    SecurityMetadata,
    Reader::NodeRed(node_red::Kind::Secrets),
    &[],
);
const ZIGBEE2MQTT: Known = known(
    "zigbee2mqtt",
    "Zigbee2MQTT backup or settings",
    "",
    SecurityMetadata,
    Reader::Secret,
    &[],
);

/// Formats known by their extension. The ones without a reader of their own are not documented.
#[rustfmt::skip]
const KNOWN: &[Known] = &[
    L5X,
    SMBP,
    XEF,
    CODESYS,
    MC7,
    // Siemens
    known("tiaarchive", "TIA Portal project archive", "siemens", EditableSource, Opaque, &["zap#"]),
    known("tiaproject", "TIA Portal project entry file", "siemens", EditableSource, Opaque, &["ap#"]),
    known("microwin", "STEP 7-Micro/WIN project", "siemens", EditableSource, Opaque, &["mwp"]),
    known("step7", "STEP 7 project entry file", "siemens", EditableSource, Opaque, &["s7p", "s7l"]),
    known("prosave", "ProSave panel backup", "siemens", DeviceImage, Opaque, &["psb"]),
    known("scl", "SCL source", "siemens", SourceExport, Text(Lang::St), &["scl"]),
    known("awl", "STL source", "siemens", SourceExport, Text(Lang::Il), &["awl"]),
    common(known("db", "Data block source", "siemens", SourceExport, Text(Lang::Data), &["db"])),
    known("udt", "PLC data type source", "siemens", SourceExport, Text(Lang::Data), &["udt"]),
    known("simaticsd", "SIMATIC SD source", "siemens", SourceExport, Text(Lang::St), &["s7dcl"]),
    known("simaticsdtext", "SIMATIC SD texts", "siemens", SourceExport, Text(Lang::Plain), &["s7res"]),
    // Rockwell
    known("l5k", "Logix Designer L5K", "rockwell", SourceExport, Reader::L5k, &["l5k"]),
    known("acd", "Logix Designer project", "rockwell", EditableSource, Opaque, &["acd"]),
    known("rss", "RSLogix 500 project", "rockwell", EditableSource, Opaque, &["rss"]),
    known("rsp", "RSLogix 5 project", "rockwell", EditableSource, Opaque, &["rsp"]),
    known("apa", "FactoryTalk View ME archive", "rockwell", EditableSource, Opaque, &["apa"]),
    known("mer", "FactoryTalk View ME runtime", "rockwell", HmiRuntime, Opaque, &["mer"]),
    known("med", "FactoryTalk View ME application", "rockwell", EditableSource, Opaque, &["med"]),
    // Schneider
    known("zef", "Control Expert ZEF export", "schneider", SourceExport, Opaque, &["zef"]),
    known("stu", "Control Expert project", "schneider", EditableSource, Opaque, &["stu"]),
    known("sta", "Control Expert archive", "schneider", EditableSource, Opaque, &["sta"]),
    known("vijeo", "Vijeo Designer project", "schneider", EditableSource, Opaque, &["vdz"]),
    // Omron
    known("cxp", "CX-Programmer project", "omron", EditableSource, Opaque, &["cxp"]),
    known("cxt", "CX-Programmer text file", "omron", EditableSource, Text(Lang::Plain), &["cxt"]),
    known("sysmac", "Sysmac Studio project", "omron", EditableSource, Opaque, &["smc2", "csm2", "smc", "csm"]),
    // Mitsubishi
    known("gxworks2", "GX Works2 project", "mitsubishi", EditableSource, Opaque, &["gxw"]),
    known("gxworks3", "GX Works3 project", "mitsubishi", EditableSource, Opaque, &["gx3"]),
    known("gtdesigner", "GT Designer3 project", "mitsubishi", EditableSource, Opaque, &["gtx"]),
    // Delta
    known("wplsoft", "WPLSoft project", "delta", EditableSource, Opaque, &["dvp"]),
    known("ispsoft", "ISPSoft project", "delta", EditableSource, Opaque, &["isp"]),
    known("deltadup", "Delta AS system copy", "delta", DeviceImage, Opaque, &["dup"]),
    known("dopsoft", "DOPSoft project", "delta", EditableSource, Opaque, &["dpa", "dps"]),
    known("screeneditor", "Screen Editor project", "delta", EditableSource, Opaque, &["dop", "dpb"]),
    // FATEK
    known("winproladder", "WinProladder project", "fatek", EditableSource, Opaque, &["pdw", "fld"]),
    known("fvdesigner", "FvDesigner project", "fatek", EditableSource, Opaque, &["fpj"]),
    known("fatekhmi", "FvDesigner running package", "fatek", HmiRuntime, Opaque, &["cfrp"]),
    // LS Electric
    known("xg5000", "XG5000 project", "ls", EditableSource, Opaque, &["xgp", "xgwx"]),
    known("xpbuilder", "XP-Builder project", "ls", EditableSource, Opaque, &["xpd"]),
    // Weintek
    known("easybuilder", "EasyBuilder Pro project", "weintek", EditableSource, Opaque, &["emtp", "cmtp", "ecmp", "ccmp"]),
    known("weintekhmi", "Weintek compiled project", "weintek", HmiRuntime, Opaque, &["exob", "cxob"]),
    // ABB
    known("panelbuilder", "Panel Builder 600 project", "abb", EditableSource, Opaque, &["jpr"]),
    common(known("absave", "Automation Builder save copy", "abb", EditableSource, Opaque, &["bak", "asd"])),
    // Several vendors build on CODESYS: ABB, Schneider Machine Expert, Weintek, Delta
    known("codesysarchive", "CODESYS project archive", "", EditableSource, Opaque, &["projectarchive"]),
    common(known("codesys", "CODESYS project", "", EditableSource, Opaque, &["project"])),
    // Text files of any vendor
    known("st", "Structured text", "", SourceExport, Text(Lang::St), &["st"]),
    known("il", "Instruction list", "", SourceExport, Text(Lang::Il), &["il"]),
    common(known("gsd", "PROFIBUS device description", "", Configuration, Text(Lang::Plain), &["gsd", "gse", "gsg"])),
    common(known("eds", "EDS device description", "", Configuration, Text(Lang::Plain), &["eds"])),
    common(known("csv", "Table (CSV)", "", SourceExport, Text(Lang::Plain), &["csv"])),
    common(known("ini", "Settings file", "", Configuration, Text(Lang::Plain), &["ini", "cfg", "conf"])),
    common(known("json", "JSON file", "", SourceExport, Text(Lang::Plain), &["json"])),
];

/// What the bytes alone say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Content {
    Zip,
    Cfb,
    Gzip,
    SevenZip,
    Sqlite,
    Xml,
    Mc7,
    Esp(esp::Kind),
    Text,
    /// Nothing recognised, or nothing there.
    Other,
}

pub fn detect(path: &str, bytes: &[u8]) -> Format {
    find(path, bytes).0
}

pub fn find(path: &str, bytes: &[u8]) -> (Format, Reader) {
    let head = &bytes[..bytes.len().min(text::HEAD)];
    let root = xml_root(head);
    let content = content_of(bytes, head, root.is_some());
    let known = match content {
        Content::Mc7 => Some(&MC7),
        Content::Esp(esp::Kind::Program) => Some(&ESP[0]),
        Content::Esp(esp::Kind::Table) => Some(&ESP[1]),
        Content::Esp(esp::Kind::Flash) => Some(&ESP[2]),
        Content::Xml => root.and_then(by_root),
        Content::Zip if zigbee::is_backup(bytes) => Some(&ZIGBEE2MQTT),
        Content::Text
            if zigbee::is_secret(path, &text::decode(head), || text::decode(bytes).into()) =>
        {
            Some(&ZIGBEE2MQTT)
        }
        Content::Text => node_red::kind(path, &text::decode(head)).map(|kind| match kind {
            node_red::Kind::Flows => &NODE_RED,
            node_red::Kind::Modules => &NODE_RED_MODULES,
            node_red::Kind::Secrets => &NODE_RED_SECRETS,
        }),
        _ => None,
    };
    match known.or_else(|| by_extension(path, content)) {
        Some(k) => {
            let reader = match (k.reader, generic(content).1) {
                (Opaque, by_content) => by_content,
                (own, _) => own,
            };
            (format(k.id, k.name, k.vendor, k.class, reader), reader)
        }
        None => {
            let ((id, name, class), reader) = generic(content);
            (format(id, name, "", class, reader), reader)
        }
    }
}

fn format(
    id: &'static str,
    name: &'static str,
    vendor: &'static str,
    class: ArtifactClass,
    reader: Reader,
) -> Format {
    Format {
        id,
        name,
        vendor: (!vendor.is_empty()).then_some(vendor),
        class,
        readable: reader != Opaque,
    }
}

/// The format when only the kind of content is known. The class is then a neutral guess.
fn generic(content: Content) -> ((&'static str, &'static str, ArtifactClass), Reader) {
    match content {
        Content::Zip => (("zip", "ZIP archive", Configuration), Reader::Zip),
        Content::Cfb => (("cfb", "OLE compound file", Configuration), Reader::Cfb),
        Content::Gzip => (("gzip", "gzip archive", Configuration), Opaque),
        Content::SevenZip => (("sevenzip", "7z archive", Configuration), Opaque),
        Content::Sqlite => (("sqlite", "SQLite database", Configuration), Opaque),
        Content::Xml => (("xml", "XML document", Configuration), Reader::Xml),
        Content::Text => (("text", "Text file", Configuration), Text(Lang::Plain)),
        Content::Mc7 | Content::Esp(_) | Content::Other => {
            (("unknown", "Unknown format", Configuration), Opaque)
        }
    }
}

fn content_of(bytes: &[u8], head: &[u8], xml: bool) -> Content {
    const SIGNATURES: [(&[u8], Content); 7] = [
        (b"PK\x03\x04", Content::Zip),
        (b"PK\x05\x06", Content::Zip), // without entries
        (b"PK\x07\x08", Content::Zip), // written in parts
        (b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1", Content::Cfb),
        (b"\x1F\x8B", Content::Gzip),
        (b"7z\xBC\xAF\x27\x1C", Content::SevenZip),
        (b"SQLite format 3\0", Content::Sqlite),
    ];
    if let Some((_, content)) = SIGNATURES.iter().find(|(s, _)| bytes.starts_with(s)) {
        *content
    } else if mc7::is_block(bytes) {
        Content::Mc7
    } else if let Some(kind) = esp::kind(bytes) {
        Content::Esp(kind)
    } else if xml {
        Content::Xml
    } else if !bytes.is_empty() && text::looks_like_text(head) {
        Content::Text
    } else {
        Content::Other
    }
}

struct Root {
    name: String,
    namespace: String,
    /// The document continues like a TIA Portal export.
    simatic: bool,
}

/// The root element, read from the start of the file only.
fn xml_root(head: &[u8]) -> Option<Root> {
    let text = text::decode(head);
    if !text.trim_start().starts_with('<') {
        return None;
    }
    let mut reader = XmlReader::from_str(&text);
    loop {
        match reader.read_event().ok()? {
            Event::Start(tag) | Event::Empty(tag) => {
                let name = tag.local_name().as_ref().to_owned();
                let prefix = tag
                    .name()
                    .as_ref()
                    .strip_suffix(&name)?
                    .trim_end_matches(':')
                    .to_owned();
                let key = if prefix.is_empty() {
                    "xmlns".to_owned()
                } else {
                    format!("xmlns:{prefix}")
                };
                let namespace = tag.try_get_attribute(&key).ok().flatten();
                return Some(Root {
                    namespace: namespace.map(|a| a.value.into_owned()).unwrap_or_default(),
                    simatic: text.contains("<Engineering") || text.contains("<SW."),
                    name,
                });
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn by_root(root: Root) -> Option<&'static Known> {
    Some(match root.name.as_str() {
        "RSLogix5000Content" => &L5X,
        "ProjectDescriptor" => &SMBP,
        "Document" if root.simatic => &SIMATIC,
        "ExportFile" => &CODESYS,
        "project" if root.namespace.contains("plcopen.org/xml/tc6") => &PLCOPEN,
        "Project" if root.namespace.contains("TC65SC65BWG7TF10") => &PLCOPEN,
        name if name.ends_with("ExchangeFile") => &XEF,
        _ => return None,
    })
}

pub fn names() -> impl Iterator<Item = (&'static str, &'static str)> {
    KNOWN
        .iter()
        .chain([&SIMATIC, &PLCOPEN])
        .chain([
            &NODE_RED,
            &NODE_RED_MODULES,
            &NODE_RED_SECRETS,
            &ZIGBEE2MQTT,
        ])
        .chain(&ESP)
        .map(|k| (k.id, k.name))
}

fn by_extension(path: &str, content: Content) -> Option<&'static Known> {
    let file = path.rsplit(['/', '\\']).next()?;
    let extension = file.rsplit_once('.')?.1.to_ascii_lowercase();
    KNOWN
        .iter()
        .filter(|k| {
            k.extensions
                .iter()
                .any(|e| matches_extension(e, &extension))
        })
        .find(|k| fits(k, content))
}

fn matches_extension(pattern: &str, extension: &str) -> bool {
    match pattern.strip_suffix('#') {
        None => pattern == extension,
        Some(stem) => extension.strip_prefix(stem).is_some_and(|version| {
            version.starts_with(|c: char| c.is_ascii_digit())
                && version.chars().all(|c| c.is_ascii_digit() || c == '_')
        }),
    }
}

/// Whether the content contradicts the extension.
fn fits(k: &Known, content: Content) -> bool {
    match (k.reader, content) {
        (Opaque, Content::Xml | Content::Text) => !k.common,
        (Opaque, _) => true,
        (Text(_), Content::Other) => !k.common,
        (Text(_), Content::Text) => true,
        // Cut or damaged files keep their format, so that the user sees an error for it.
        (_, Content::Text | Content::Other) => !k.common || content == Content::Text,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(path: &str, bytes: &[u8]) -> (&'static str, bool) {
        let f = detect(path, bytes);
        (f.id, f.readable)
    }

    const ZIP: &[u8] = b"PK\x03\x04rest";
    const CFB: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1rest";
    const BINARY: &[u8] = &[0x57, 1, 1, 0, 0, 0, 0, 0];

    #[test]
    fn content_decides_before_the_extension() {
        assert_eq!(
            id("a.xml", b"<RSLogix5000Content SchemaRevision=\"1.0\">"),
            ("l5x", true)
        );
        assert_eq!(
            id(
                "a",
                b"\xEF\xBB\xBF<?xml version=\"1.0\"?><ProjectDescriptor/>"
            ),
            ("smbp", true)
        );
        assert_eq!(
            id(
                "a.xml",
                b"<Document><Engineering version=\"V17\"/></Document>"
            ),
            ("simaticml", true)
        );
        assert_eq!(id("a.xml", b"<Document><p/></Document>"), ("xml", true));
        assert_eq!(id("a.l5x", ZIP), ("zip", true));
        assert_eq!(id("a.l5x", b"<html/>"), ("xml", true));
        assert_eq!(
            id(
                "a",
                b"<p:project xmlns:p=\"http://www.plcopen.org/xml/tc6_0201\"/>"
            ),
            ("plcopen", true)
        );
        assert_eq!(id("a", b"<project xmlns=\"http://maven\"/>"), ("xml", true));
        assert_eq!(id("a.xml", b"<FBExchangeFile/>"), ("xef", true));
        assert_eq!(id("data.db", b"SQLite format 3\0..."), ("sqlite", false));
        assert_eq!(id("a", b"\x1F\x8B\x08"), ("gzip", false));
        assert_eq!(id("a", b"7z\xBC\xAF\x27\x1C"), ("sevenzip", false));
        assert_eq!(id("notes", b"hello\r\n"), ("text", true));
        assert_eq!(id("notes", BINARY), ("unknown", false));
        assert_eq!(id("notes", b""), ("unknown", false));
    }

    #[test]
    fn every_extension_of_the_catalogue_is_known() {
        for (extension, vendor) in [
            ("mwp", "siemens"),
            ("ap17", "siemens"),
            ("zap18", "siemens"),
            ("zap15_1", "siemens"),
            ("psb", "siemens"),
            ("dvp", "delta"),
            ("isp", "delta"),
            ("dup", "delta"),
            ("dop", "delta"),
            ("dpb", "delta"),
            ("dps", "delta"),
            ("dpa", "delta"),
            ("gxw", "mitsubishi"),
            ("gx3", "mitsubishi"),
            ("cxp", "omron"),
            ("smc2", "omron"),
            ("csm2", "omron"),
            ("smc", "omron"),
            ("csm", "omron"),
            ("stu", "schneider"),
            ("sta", "schneider"),
            ("zef", "schneider"),
            ("vdz", "schneider"),
            ("acd", "rockwell"),
            ("rss", "rockwell"),
            ("rsp", "rockwell"),
            ("apa", "rockwell"),
            ("mer", "rockwell"),
            ("med", "rockwell"),
            ("pdw", "fatek"),
            ("fld", "fatek"),
            ("fpj", "fatek"),
            ("cfrp", "fatek"),
            ("xgp", "ls"),
            ("xpd", "ls"),
            ("emtp", "weintek"),
            ("cmtp", "weintek"),
            ("exob", "weintek"),
            ("cxob", "weintek"),
            ("jpr", "abb"),
            ("bak", "abb"),
            ("asd", "abb"),
            ("project", ""),
            ("projectarchive", ""),
        ] {
            let f = detect(
                &format!("Backup/Line 1.{}", extension.to_uppercase()),
                BINARY,
            );
            assert_eq!(f.vendor.unwrap_or_default(), vendor, "{extension}");
            assert!(f.id != "unknown" && !f.readable, "{extension}: {f:?}");
        }
        for (extension, vendor) in [
            ("smbp", "schneider"),
            ("xef", "schneider"),
            ("l5x", "rockwell"),
        ] {
            let f = detect(&format!("a.{extension}"), BINARY);
            assert_eq!((f.vendor, f.readable), (Some(vendor), true));
        }
        assert_eq!(id("a.l5k", b"CONTROLLER x"), ("l5k", true));
    }

    #[test]
    fn containers_of_undocumented_formats_can_be_listed() {
        assert_eq!(id("a.zap17", ZIP), ("tiaarchive", true));
        assert_eq!(id("a.mer", CFB), ("mer", true));
        assert_eq!(id("a.ap17", b"<TiaProject/>"), ("tiaproject", true));
        assert_eq!(id("a.zapfen", ZIP), ("zip", true));
    }

    #[test]
    fn everyday_extensions_need_fitting_content() {
        assert_eq!(id(".project", b"<projectDescription/>"), ("xml", true));
        assert_eq!(id("a.project", ZIP), ("codesys", true));
        assert_eq!(id("notes.bak", b"plain text"), ("text", true));
        assert_eq!(id("Thumbs.db", CFB), ("cfb", true));
        assert_eq!(id("Motor.db", BINARY), ("unknown", false));
        assert_eq!(id("Motor.db", b"DATA_BLOCK \"Motor\""), ("db", true));
    }

    #[test]
    fn ids_are_unique_short_words() {
        let mut ids: Vec<_> = names().map(|(id, _)| id).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count);
        assert!(ids.iter().all(|i| {
            i.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        }));
    }
}
