//! Damaged and malicious input: any answer is fine except a panic, a hang or a flood.

use super::*;
use containers::{cfb_of, mc7_block, zip_of};
use otc_formats::ladder;

fn samples() -> Vec<(&'static str, Vec<u8>)> {
    let station = include_bytes!("../fixtures/station.XEF");
    let l5k = "(*\n Exported := now\n*)\nCONTROLLER x\nENCODED_DATA (x)\nabc\nEND_ENCODED_DATA\n";
    vec![
        ("program.bin", firmware::program("1")),
        ("board.bin", firmware::flash()),
        (
            "pump.json",
            include_bytes!("../fixtures/pump.flows.json").to_vec(),
        ),
        ("line.L5X", include_bytes!("../fixtures/line.L5X").to_vec()),
        ("line.L5K", l5k.into()),
        (
            "pump.smbp",
            include_bytes!("../fixtures/pump.smbp").to_vec(),
        ),
        (
            "motor.xml",
            include_bytes!("../fixtures/motor.xml").to_vec(),
        ),
        ("station.XEF", station.to_vec()),
        (
            "pump.xml",
            include_bytes!("../fixtures/pump.tc6.xml").to_vec(),
        ),
        (
            "pump.export",
            include_bytes!("../fixtures/pump.export").to_vec(),
        ),
        (
            "station.zef",
            zip_of(&[("unitpro.xef", station), ("a.bin", b"123")]),
        ),
        (
            "panel.mer",
            cfb_of(&[("/VERSION_INFORMATION", &[1, 12, 0]), ("/a/b", &[7; 5000])]),
        ),
        ("FC1.mc7", mc7_block(&[1, 2, 3], false)),
        (
            "mixer.L5X",
            include_bytes!("../fixtures/mixer.L5X").to_vec(),
        ),
        (
            "mixer.smbp",
            include_bytes!("../fixtures/mixer.smbp").to_vec(),
        ),
        (
            "mixer.xml",
            include_bytes!("../fixtures/mixer.xml").to_vec(),
        ),
        (
            "mixer.XEF",
            include_bytes!("../fixtures/mixer.XEF").to_vec(),
        ),
        (
            "mixer.tc6.xml",
            include_bytes!("../fixtures/mixer.tc6.xml").to_vec(),
        ),
        (
            "Başlat.scl",
            "// ığş\r\nx := 1;"
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect(),
        ),
    ]
}

/// Reads the bytes and checks the promises of the interface.
fn try_read(path: &str, bytes: &[u8]) {
    otc_formats::detect(path, bytes);
    let Some(Ok(reading)) = otc_formats::read(path, bytes) else {
        return;
    };
    for text in reading.texts {
        assert!(
            text.body.ends_with('\n') && !text.body.contains('\r'),
            "{}",
            text.path
        );
        if text.lang == Lang::Ladder {
            ladder::parse(&text.body);
        }
    }
}

/// Small and repeatable; the quality of the numbers does not matter.
struct Random(u64);

impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 33).unwrap()
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next().to_le_bytes()[0]).collect()
    }
}

#[test]
fn truncated_files_do_not_panic() {
    for (path, bytes) in samples() {
        assert!(
            matches!(otc_formats::read(path, &bytes), Some(Ok(_))),
            "{path}"
        );
        let step = (bytes.len() / 400).max(1);
        for end in (0..bytes.len()).step_by(step) {
            try_read(path, &bytes[..end]);
        }
    }
}

#[test]
fn files_with_changed_bytes_do_not_panic() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for (path, bytes) in samples() {
        for _ in 0..400 {
            let mut damaged = bytes.clone();
            for _ in 0..=random.next() % 8 {
                let at = random.next() % damaged.len();
                damaged[at] = random.bytes(1)[0];
            }
            try_read(path, &damaged);
        }
    }
}

#[test]
fn random_bytes_do_not_panic() {
    let mut random = Random(42);
    let starts: [&[u8]; 6] = [
        b"",
        b"PK\x03\x04",
        b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1",
        b"pp",
        b"<",
        b"\xFF\xFE",
    ];
    for (path, _) in samples() {
        for start in starts {
            for _ in 0..30 {
                let len = random.next() % 3000;
                try_read(path, &[start, &random.bytes(len)].concat());
            }
        }
    }
}

#[test]
fn deeply_nested_xml_is_an_error_and_not_a_crash() {
    let nested = |depth: usize| format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
    for (path, open, close) in [
        ("a.xml", "<x>", "</x>"),
        (
            "a.L5X",
            "<RSLogix5000Content><Controller>",
            "</Controller></RSLogix5000Content>",
        ),
        (
            "a.smbp",
            "<ProjectDescriptor><SoftwareConfiguration>",
            "</SoftwareConfiguration></ProjectDescriptor>",
        ),
        ("a.xml", "<Document><Engineering/>", "</Document>"),
        ("a.xef", "<FEFExchangeFile>", "</FEFExchangeFile>"),
        ("a.export", "<ExportFile>", "</ExportFile>"),
    ] {
        let message = error(path, format!("{open}{}{close}", nested(100_000)));
        assert!(message.contains("nested"), "{path}: {message}");
        read(path, format!("{open}{}{close}", nested(100)));
    }
}

#[test]
fn deeply_nested_rungs_keep_their_text() {
    let deep = format!(
        "XIC(a){}{}OTE(b);",
        "[".repeat(200_000),
        "]".repeat(200_000)
    );
    let rungs = ladder::parse(&deep);
    assert!(rungs.len() == 1 && rungs[0].series.is_empty() && rungs[0].text == deep);
    for text in ["[", "]", "XIC(", "XIC(\"", "[,", ";;;", "//", "{", ")"] {
        ladder::parse(&text.repeat(50_000));
    }
}

#[test]
fn entities_are_never_expanded() {
    let bomb = "<!DOCTYPE x [<!ENTITY a \"aaaaaaaaaa\"><!ENTITY b \"&a;&a;&a;&a;\">\
        <!ENTITY f SYSTEM \"file:///c:/windows/win.ini\">]><x>&b;&f;</x>";
    let reading = read("a.xml", bomb);
    let shown = body(&reading, "document.txt");
    assert!(shown.ends_with("| &b;&f;\n"), "{shown}");
    // Only in the definition, which is shown as it stands.
    assert_eq!(shown.matches("aaaaaaaaaa").count(), 1);
}

/// Repeats the middle of a file until the whole has about 50 MB.
fn enlarge(source: &str, from: &str, to: &str) -> Vec<u8> {
    let start = source.find(from).unwrap();
    let end = start + source[start..].find(to).unwrap() + to.len();
    let part = &source[start..end];
    let count = (50 << 20) / part.len();
    [&source[..start], &part.repeat(count), &source[end..]]
        .concat()
        .into_bytes()
}

/// Storages inside storages: every stream repeats the names of all levels above it.
fn nested_storages(depth: usize) -> Vec<u8> {
    let mut file = cfb::CompoundFile::create(std::io::Cursor::new(Vec::new())).unwrap();
    let mut path = String::new();
    for _ in 0..depth {
        // The longest name that the format allows.
        path.push_str(&format!("/{}", "n".repeat(31)));
        file.create_storage(&path).unwrap();
        file.create_stream(format!("{path}/s")).unwrap();
    }
    file.flush().unwrap();
    file.into_inner().into_inner()
}

/// A project of the given size in which every program, rung and tag is different.
fn large_project(size: usize) -> String {
    use std::fmt::Write;

    let mut xml = String::from(
        "<RSLogix5000Content SoftwareRevision=\"33.01\"><Controller Name=\"Large\"><Tags>",
    );
    let mut count = 0;
    while xml.len() < size / 3 {
        count += 1;
        write!(
            xml,
            "<Tag Name=\"Motor_{count}\" TagType=\"Base\" DataType=\"Motor\" ExternalAccess=\"Read/Write\">\
             <Description><![CDATA[Motor {count}]]></Description><Data Format=\"L5K\"><![CDATA[[{count},0]]]>\
             </Data><Data Format=\"Decorated\"><Structure DataType=\"Motor\"><DataValueMember Name=\"Speed\" \
             DataType=\"DINT\" Radix=\"Decimal\" Value=\"{count}\"/><StructureMember Name=\"Delay\" \
             DataType=\"TIMER\"><DataValueMember Name=\"PRE\" DataType=\"DINT\" Radix=\"Decimal\" \
             Value=\"{count}\"/></StructureMember></Structure></Data></Tag>"
        )
        .unwrap();
    }
    xml.push_str("</Tags><Programs>");
    while xml.len() < size {
        count += 1;
        write!(xml, "<Program Name=\"P{count}\"><Routines>").unwrap();
        for routine in 0..5 {
            write!(
                xml,
                "<Routine Name=\"R{routine}\" Type=\"RLL\"><RLLContent>"
            )
            .unwrap();
            for rung in 0..100 {
                write!(
                    xml,
                    "<Rung Number=\"{rung}\" Type=\"N\"><Comment><![CDATA[Step {rung}]]></Comment><Text>\
                     <![CDATA[[XIC(Motor_{count}.Run),XIC(Start_{rung})[XIO(a),XIC(b)]]XIO(Stop)\
                     TON(T{rung},?,?)[OTE(x{rung}),OTL(y)];]]></Text></Rung>"
                )
                .unwrap();
            }
            xml.push_str("</RLLContent></Routine>");
        }
        xml.push_str("</Routines></Program>");
    }
    xml.push_str("</Programs></Controller></RSLogix5000Content>");
    xml
}

/// Run in release mode: `cargo test --release -p otc-formats -- --ignored --nocapture`.
#[test]
#[ignore = "takes long without optimisation"]
fn a_project_of_30_mb_is_read_in_seconds() {
    let old = large_project(30 << 20);
    let changed = old.rfind("XIO(Stop)").unwrap();
    let mut new = old.clone();
    new.replace_range(changed..changed + 3, "XIC");
    let start = std::time::Instant::now();
    let old = read("a.L5X", old);
    let time = start.elapsed();
    let size: usize = old.texts.iter().map(|t| t.body.len()).sum();
    println!(
        "30 MB: {time:.1?}, {} texts, {} MB",
        old.texts.len(),
        size >> 20
    );
    assert!(time.as_secs() < 10);
    assert_eq!(changed_lines(&old, &read("a.L5X", new)).len(), 1);
}

/// Run in release mode: `cargo test --release -p otc-formats -- --ignored --nocapture`.
#[test]
#[ignore = "takes long without optimisation"]
fn files_of_50_mb_are_read_in_seconds() {
    let l5x = include_str!("../fixtures/line.L5X");
    let smbp = include_str!("../fixtures/pump.smbp");
    let motor = include_str!("../fixtures/motor.xml");
    let many_files: Vec<_> = (0..60_000)
        .map(|i| format!("folder/file {i}.scl"))
        .collect();
    let many_files: Vec<_> = many_files
        .iter()
        .map(|n| (n.as_str(), &b"x := 1;"[..]))
        .collect();
    let noise = Random(7).bytes(50 << 20);
    let one = "<LadderEntity><ElementType>NormalContact</ElementType>";
    for (name, path, bytes) in [
        (
            "rungs",
            "a.L5X",
            enlarge(l5x, "<Rung Number=\"0\"", "</Rung>"),
        ),
        ("one long rung", "a.L5X", enlarge(l5x, "XIO(Stop)", ")")),
        (
            "tags",
            "a.L5X",
            enlarge(l5x, "<Tag Name=\"Speeds\"", "</Tag>"),
        ),
        ("function blocks", "a.L5X", enlarge(l5x, "<IRef ID", "/>")),
        (
            "grid rungs",
            "a.smbp",
            enlarge(smbp, "<RungEntity>", "</RungEntity>"),
        ),
        ("one grid", "a.smbp", enlarge(smbp, one, "</LadderEntity>")),
        (
            "networks",
            "a.xml",
            enlarge(
                motor,
                "<SW.Blocks.CompileUnit ID=\"3\"",
                "</SW.Blocks.CompileUnit>",
            ),
        ),
        (
            "one network",
            "a.xml",
            enlarge(motor, "<Part Name=\"Contact\" UId=\"25\" />", "/>"),
        ),
        (
            "one wire",
            "a.xml",
            enlarge(motor, "<NameCon UId=\"26\" Name=\"in\" />", "/>"),
        ),
        (
            "any xml",
            "b.xml",
            enlarge(
                "<a>\n  <unit name=\"x\">some text</unit></a>",
                "\n",
                "</unit>",
            ),
        ),
        (
            "text",
            "a.scl",
            b"IF a THEN b := 1; END_IF;  \r\n".repeat((50 << 20) / 29),
        ),
        ("binary text", "a.scl", noise.clone()),
        ("many entries", "a.zip", zip_of(&many_files)),
        ("large entry", "a.zap17", zip_of(&[("PEData.plf", &noise)])),
        ("compound file", "a.mer", cfb_of(&[("/big", &noise)])),
        ("nested storages", "a.mer", nested_storages(2000)),
    ] {
        let start = std::time::Instant::now();
        let result = match otc_formats::read(path, &bytes) {
            Some(Ok(reading)) => format!("{} texts", reading.texts.len()),
            Some(Err(e)) => e,
            None => "not readable".into(),
        };
        let time = start.elapsed();
        println!("{name}: {} MB, {time:.1?}, {result}", bytes.len() >> 20);
        assert!(time.as_secs() < 20, "{name}");
    }
}
