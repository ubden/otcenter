//! PLCopen, CODESYS, plain text and any other XML.

use super::*;

const TC6: &str = include_str!("../fixtures/pump.tc6.xml");
const EXPORT: &str = include_str!("../fixtures/pump.export");

#[test]
fn plcopen_units_become_text() {
    let reading = read("pump.xml", TC6);
    assert_eq!(reading.tool.as_deref(), Some("CODESYS V3.5 SP18"));
    assert_eq!(
        body(&reading, "units/Main/body.st"),
        "IF Run THEN\n  Count := Count + 1;\nEND_IF;\n"
    );
    assert_eq!(
        body(&reading, "units/Main/interface.data"),
        "// localVars\nRun : BOOL // Pump runs\nDelay AT %MW4 : TON\n"
    );
    assert_eq!(
        body(&reading, "types/Recipe.data"),
        "Speed : REAL := 1.5\nSteps : ARRAY[1..4] OF DINT\n"
    );
    assert!(body(&reading, "instances.txt").contains("interval=\"PT0.02S\""));
}

#[test]
fn plcopen_drawings_ignore_positions_and_dates() {
    let old = read("pump.xml", TC6);
    let moved = change(
        TC6,
        "<position x=\"10\" y=\"20\" />",
        "<position x=\"12\" y=\"20\" />",
    );
    let moved = change(&moved, "2024-03-04T10:11:12.0", "2024-06-04T10:11:12.0");
    let moved = change(&moved, "2024-03-04T10:10:00.0", "2024-06-04T10:10:00.0");
    assert_eq!(texts(&old), texts(&read("pump.xml", moved)));
    let negated = change(
        TC6,
        "<contact localId=\"1\" negated=\"false\">",
        "<contact localId=\"1\" negated=\"true\">",
    );
    assert_eq!(changed_lines(&old, &read("pump.xml", negated)).len(), 1);
}

#[test]
fn the_successor_of_plcopen_is_read_too() {
    let xml = "<Project xmlns=\"www.iec.ch/public/TC65SC65BWG7TF10\" xmlns:xsi=\"i\">\
        <FileHeader companyName=\"\" productName=\"Tool\" productVersion=\"2\"/><Types><GlobalNamespace>\
        <Program name=\"Main\"><Vars><Variable name=\"Run\"><Type><TypeName>BOOL</TypeName></Type>\
        </Variable></Vars><MainBody><BodyContent xsi:type=\"ST\"><ST>Run := TRUE;</ST></BodyContent>\
        </MainBody></Program></GlobalNamespace></Types></Project>";
    let reading = read("a.xml", xml);
    assert_eq!(reading.tool.as_deref(), Some("Tool 2"));
    assert_eq!(body(&reading, "units/Main/body.st"), "Run := TRUE;\n");
    assert_eq!(
        body(&reading, "units/Main/interface.data"),
        "// Vars\nRun : BOOL\n"
    );
}

#[test]
fn codesys_objects_become_text_in_their_folders() {
    let reading = read("pump.export", EXPORT);
    assert_eq!(
        body(&reading, "objects/Application/Main.st"),
        "PROGRAM Main\nVAR Run : BOOL; END_VAR\n\nRun := TRUE;\nCount := Count + 1;\n"
    );
    let again = change(EXPORT, "638451234567890456", "638999999999999999");
    assert_eq!(texts(&reading), texts(&read("pump.export", again)));
}

#[test]
fn codesys_objects_that_are_their_own_parent_do_not_hang() {
    let circle = change(
        EXPORT,
        "ParentGuid\" Type=\"System.Guid\">00",
        "ParentGuid\" Type=\"System.Guid\">b2",
    );
    let reading = read("pump.export", circle);
    assert!(reading.texts.iter().any(|t| t.path.ends_with("Main.st")));
}

#[test]
fn a_codesys_text_in_an_unknown_form_is_still_shown() {
    let other = change(
        EXPORT,
        "Name=\"TextBlobForSerialisation\"",
        "Name=\"Blob2\"",
    );
    assert!(
        body(&read("a.export", other), "objects/Application/Main.txt")
            .contains("Count := Count + 1;")
    );
}

#[test]
fn text_sources_are_the_same_in_every_encoding() {
    let source = "FUNCTION \"Başlat\" : Void\r\n  // ığş   \r\nEND_FUNCTION\r\n\r\n";
    let expected = "FUNCTION \"Başlat\" : Void\n  // ığş\nEND_FUNCTION\n";
    let utf16: Vec<u8> = source.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let windows: Vec<u8> = source
        .chars()
        .map(|c| match c {
            'ı' => 0xFD,
            'ğ' => 0xF0,
            'ş' => 0xFE,
            ascii => ascii as u8,
        })
        .collect();
    for bytes in [
        source.as_bytes().to_vec(),
        [b"\xEF\xBB\xBF", source.as_bytes()].concat(),
        [b"\xFF\xFE", &utf16[..]].concat(),
        windows,
    ] {
        let reading = read("Start.scl", bytes);
        assert_eq!(body(&reading, "source.st"), expected);
        assert_eq!(lang(&reading, "source.st"), Lang::St);
    }
}

#[test]
fn every_text_source_has_its_language() {
    for (file, path) in [
        ("a.scl", "source.st"),
        ("a.st", "source.st"),
        ("a.s7dcl", "source.st"),
        ("a.awl", "source.il"),
        ("a.db", "source.data"),
        ("a.udt", "source.data"),
        ("a.s7res", "source.txt"),
        ("a.cxt", "source.txt"),
        ("a.gsd", "source.txt"),
        ("a.csv", "source.txt"),
        ("a.ini", "source.txt"),
        ("README", "source.txt"),
    ] {
        assert_eq!(
            body(&read(file, "x := 1;\r\n"), path),
            "x := 1;\n",
            "{file}"
        );
    }
    assert!(error("a.scl", [0u8, 1, 2, 3, 4]).contains("not text"));
}

#[test]
fn any_xml_gets_one_canonical_form() {
    let one = read(
        "a.xml",
        "<?xml version=\"1.0\"?><plant b=\"2\" a=\"1\"><unit>x</unit></plant>",
    );
    let other = read(
        "a.xml",
        "<plant a=\"1\" b=\"2\">\r\n\t<unit>x</unit>\r\n</plant>",
    );
    assert_eq!(texts(&one), texts(&other));
    assert_eq!(
        body(&one, "document.txt"),
        "plant a=\"1\" b=\"2\"\n  unit: x\n"
    );
}

const MIXER: &str = include_str!("../fixtures/mixer.tc6.xml");

#[test]
fn a_chart_is_shown_whole_and_not_only_its_first_condition() {
    let reading = read("mixer.xml", MIXER);
    let path = "units/Sequence/body.txt";
    let chart = body(&reading, path);
    for shown in [
        "step name=\"Init\" initialStep=\"true\"",
        "xhtml:p: Start",
        "from=\"step(Init)\"",
        "step name=\"Fill\"",
    ] {
        assert!(chart.contains(shown), "{chart}");
    }
    let renamed = change(
        MIXER,
        "<step localId=\"3\" name=\"Fill\">",
        "<step localId=\"3\" name=\"Mix\">",
    );
    assert!(body(&read("mixer.xml", renamed), path).contains("step(Mix)"));
    // Every line of a list is a paragraph.
    assert_eq!(
        body(&reading, "units/Sequence/Fill/body.il"),
        "LD a\nST b\n"
    );
}

#[test]
fn new_numbers_for_the_same_drawing_are_not_a_change() {
    let mut renumbered = MIXER.to_owned();
    for id in (1..=4).rev() {
        renumbered = renumbered.replace(
            &format!("ocalId=\"{id}\""),
            &format!("ocalId=\"{}\"", id + 10),
        );
    }
    assert_ne!(renumbered, MIXER);
    let old = read("mixer.xml", MIXER);
    assert_eq!(texts(&old), texts(&read("mixer.xml", renumbered)));

    let rewired = change(
        MIXER,
        "formalParameter=\"PT\"><connectionPointIn><connection refLocalId=\"1\"",
        "formalParameter=\"PT\"><connectionPointIn><connection refLocalId=\"2\"",
    );
    assert_eq!(
        changed_lines(&old, &read("mixer.xml", rewired)),
        [
            "units/Blocks/body.txt:           connection from=\"inVariable(T#5s)\" -> \
             units/Blocks/body.txt:           connection from=\"inVariable(In)\""
                .replace("-> units/Blocks/body.txt:", "->")
        ]
    );
}

#[test]
fn a_number_used_twice_keeps_the_numbers() {
    let xml = "<project xmlns=\"http://www.plcopen.org/xml/tc6_0200\"><types><pous>\
        <pou name=\"P\" pouType=\"program\"><body><SFC><step localId=\"1\" name=\"A\"/>\
        <step localId=\"1\" name=\"B\"/><jumpStep localId=\"2\" targetName=\"A\"/></SFC></body></pou>\
        </pous></types></project>";
    let reading = read("a.xml", xml);
    let chart = body(&reading, "units/P/body.txt");
    assert_eq!(chart.matches("localId=\"1\"").count(), 2, "{chart}");
}

#[test]
fn every_worksheet_of_a_body_is_read() {
    let sheet = |code: &str| format!("<BodyContent><ST>{code}</ST></BodyContent>");
    let xml = format!(
        "<Project xmlns=\"www.iec.ch/public/TC65SC65BWG7TF10\"><Types><GlobalNamespace>\
         <Program name=\"Main\"><MainBody>{}{}</MainBody></Program></GlobalNamespace></Types></Project>",
        sheet("a := 1;"),
        sheet("b := 2;")
    );
    assert_eq!(
        body(&read("a.xml", xml), "units/Main/body.st"),
        "a := 1;\nb := 2;\n"
    );
}

#[test]
fn variable_lists_and_resources_keep_their_names() {
    let reading = read("mixer.xml", MIXER);
    assert_eq!(
        body(&reading, "globalVars/Panel.data"),
        "// globalVars name=\"Panel\" persistent=\"true\"\nLamp AT %QX0.1 : BOOL\n"
    );
    assert_eq!(
        body(&reading, "resource/App.txt"),
        "resource name=\"App\"\n"
    );
    assert!(body(&reading, "task/Fast.txt").contains("interval=\"PT0.01S\""));
}

#[test]
fn codesys_parts_next_to_the_objects_are_shown() {
    let more = change(
        EXPORT,
        "<List2 Name=\"EntryList\">",
        "<Single Name=\"ProfileName\" Type=\"string\">Runtime 3.5</Single><List2 Name=\"EntryList\">",
    );
    let reading = read("pump.export", more);
    assert!(body(&reading, "document.txt").contains("Runtime 3.5"));
    assert!(
        !read("pump.export", EXPORT)
            .texts
            .iter()
            .any(|t| t.path == "document.txt")
    );
}
