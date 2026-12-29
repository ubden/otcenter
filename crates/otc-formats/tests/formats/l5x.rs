use super::*;
use otc_formats::ladder;

const LINE: &str = include_str!("../fixtures/line.L5X");
const MIXER: &str = include_str!("../fixtures/mixer.L5X");

/// A project that holds only the given parts of a controller.
fn controller(parts: &str) -> Reading {
    let xml = format!(
        "<RSLogix5000Content><Controller Name=\"C\">{parts}</Controller></RSLogix5000Content>"
    );
    read("a.L5X", xml)
}

fn routine(kind: &str, content: &str) -> Reading {
    controller(&format!(
        "<Programs><Program Name=\"P\"><Routines><Routine Name=\"R\" Type=\"{kind}\">{content}\
         </Routine></Routines></Program></Programs>"
    ))
}

fn rungs(texts: &[&str]) -> Reading {
    let rung = |t: &&str| format!("<Rung Type=\"N\"><Text><![CDATA[{t};]]></Text></Rung>");
    let rungs: String = texts.iter().map(rung).collect();
    routine("RLL", &format!("<RLLContent>{rungs}</RLLContent>"))
}

#[test]
fn every_part_of_the_project_becomes_text() {
    let reading = read("line.L5X", LINE);
    assert_eq!(
        reading.tool.as_deref(),
        Some("Studio 5000 Logix Designer 33.01")
    );
    let paths: Vec<_> = reading.texts.iter().map(|t| t.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "controller/controller.txt",
            "controller/tags.data",
            "instructions/Secret.txt",
            "instructions/Valve/Logic.st",
            "instructions/Valve/instruction.txt",
            "instructions/Valve/local tags.data",
            "instructions/Valve/parameters.data",
            "modules.txt",
            "programs/Main/Rungs.ladder",
            "programs/Main/Sheet.txt",
            "programs/Main/Steps.txt",
            "programs/Main/program.txt",
            "programs/Main/tags.data",
            "tasks.txt",
            "types/Recipe.data",
        ]
    );
    assert_eq!(
        body(&reading, "controller/tags.data"),
        "Count : DINT := 42 // Bottles today
  Count.5 // every 32 bottles
Current : Recipe {Constant=true, ExternalAccess=Read Only}
  Current.Speed : REAL := 1.5
  Current.Steps[0] .. Current.Steps[3] := 1, 2, 3, 4
Read1 : MESSAGE
  MessageParameters MessageType=\"CIP Data Table Read\" RemoteElement=\"N7:0\" RequestedLength=\"1\"
Speeds : REAL[3]
  Speeds[0] .. Speeds[2] := 1.0, 2.5, 3.0
Start : ALIAS OF Local:1:I.Data.0
"
    );
    assert_eq!(
        body(&reading, "types/Recipe.data"),
        "// Values of one product
Speed : REAL
Steps : DINT[4]
ZZZZZZZZZZRecipe2 : SINT {Hidden=true}
Active : BIT {BitNumber=0, Target=ZZZZZZZZZZRecipe2}
"
    );
    assert_eq!(
        body(&reading, "instructions/Valve/Logic.st"),
        "IF Open THEN\n    Out := 1; // <open>\nEND_IF;\n"
    );
    let tasks = body(&reading, "tasks.txt");
    assert!(tasks.contains("Rate=\"100\"") && tasks.contains("ScheduledProgram Name=\"Main\""));
}

#[test]
fn rungs_and_their_comments_can_be_read_as_ladder() {
    let reading = read("line.L5X", LINE);
    let path = "programs/Main/Rungs.ladder";
    assert_eq!(lang(&reading, path), Lang::Ladder);
    let rungs = ladder::parse(body(&reading, path));
    assert_eq!(rungs.len(), 3);
    assert_eq!(rungs[0].comment, "Start and stop\nof the line");
    assert!(rungs.iter().all(|r| !r.series.is_empty()), "{rungs:#?}");
}

#[test]
fn sheets_and_charts_list_elements_and_wires_without_positions() {
    let reading = read("line.L5X", LINE);
    assert_eq!(
        body(&reading, "programs/Main/Sheet.txt"),
        "// Positions on the sheet are not listed.
// Sheet 1
Block Operand=\"ADD_01\" Type=\"ADD\" VisiblePins=\"SourceA SourceB Dest\"
IRef Operand=\"Count\"
ORef Operand=\"Total\"
Wire ADD(ADD_01).Dest -> ORef(Total)
Wire IRef(Count) -> ADD(ADD_01).SourceA
"
    );
    let moved = change(LINE, r#"ID="2" X="300""#, r#"ID="2" X="340""#);
    assert_eq!(texts(&read("a.L5X", moved)), texts(&reading));

    // Other ids for the same drawing.
    let renumbered = change(LINE, r#"<IRef ID="0""#, r#"<IRef ID="7""#);
    let renumbered = change(
        &renumbered,
        r#"FromID="0" ToID="2" ToParam"#,
        r#"FromID="7" ToID="2" ToParam"#,
    );
    assert_eq!(texts(&read("a.L5X", renumbered)), texts(&reading));

    let rewired = change(LINE, r#"ToParam="SourceA""#, r#"ToParam="SourceB""#);
    assert_eq!(changed_lines(&reading, &read("a.L5X", rewired)).len(), 1);
}

#[test]
fn a_new_export_of_the_same_program_gives_the_same_text() {
    let again = change(LINE, "Mon Mar 04 10:11:12 2024", "Tue Jun 11 09:00:00 2024");
    let again = change(&again, "Somebody, Some Company", "Another");
    let again = change(
        &again,
        "Mon Mar 04 10:10:00 2024",
        "Tue Jun 11 08:59:00 2024",
    );
    let again = change(&again, "q83jfSecretPayload0001", "Zx91OtherPayload0002");
    let again = change(&again, "[[0,17]]", "[[0,99]]");
    let old = read("line.L5X", LINE);
    assert_eq!(texts(&old), texts(&read("line.L5X", &again)));

    let upgraded = change(
        &again,
        r#"SchemaRevision="1.0" SoftwareRevision="33.01""#,
        r#"SchemaRevision="1.0" SoftwareRevision="35.00""#,
    );
    let upgraded = read("line.L5X", upgraded);
    assert_eq!(texts(&old), texts(&upgraded));
    assert_eq!(
        upgraded.tool.as_deref(),
        Some("Studio 5000 Logix Designer 35.00")
    );
}

#[test]
fn one_changed_contact_changes_one_rung() {
    let old = read("line.L5X", LINE);
    let new = read("line.L5X", change(LINE, "XIO(Stop)", "XIC(Stop)"));
    assert_eq!(
        changed_lines(&old, &new),
        [
            "programs/Main/Rungs.ladder: [XIC(Start) ,XIC(Run) ]XIO(Stop)OTE(Run); -> \
          [XIC(Start) ,XIC(Run) ]XIC(Stop)OTE(Run);"
        ]
    );
    let path = "programs/Main/Rungs.ladder";
    let (old, new) = (
        ladder::parse(body(&old, path)),
        ladder::parse(body(&new, path)),
    );
    let different = old.iter().zip(&new).filter(|(a, b)| a != b).count();
    assert_eq!(different, 1);
}

/// Small edits, each with the only lines that may differ afterwards.
#[test]
fn every_small_edit_shows_in_its_place() {
    let main = "programs/Main/Rungs.ladder";
    let seal = "[XIC(Start) ,XIC(Run) ]XIO(Stop)OTE(Run);";
    for (edit, old, new, changes) in [
        (
            "operand",
            "XIO(Stop)",
            "XIO(Halt)",
            vec![format!(
                "{main}: {seal} -> [XIC(Start) ,XIC(Run) ]XIO(Halt)OTE(Run);"
            )],
        ),
        (
            "end of a branch",
            "XIC(Run) ]XIO(Stop)",
            "XIC(Run) XIO(Stop)]",
            vec![format!(
                "{main}: {seal} -> [XIC(Start) ,XIC(Run) XIO(Stop)]OTE(Run);"
            )],
        ),
        (
            "always off",
            "[XIC(Start)",
            "AFI()[XIC(Start)",
            vec![format!("{main}: {seal} -> AFI(){seal}")],
        ),
    ] {
        let new = read("a.L5X", change(LINE, old, new));
        assert_eq!(changed_lines(&read("a.L5X", LINE), &new), changes, "{edit}");
    }

    let line = |path: &str, old: &str, new: &str| format!("{path}: {old} -> {new}");
    let tags = "controller/tags.data";
    for (edit, old, new, changed) in [
        (
            "timer preset",
            r#"Value="7000""#,
            r#"Value="9000""#,
            line(
                tags,
                "  Delays[1].PRE : DINT := 7000",
                "  Delays[1].PRE : DINT := 9000",
            ),
        ),
        (
            "text of a tag",
            "<![CDATA['c    d']]>",
            "<![CDATA['c   d']]>",
            line(
                tags,
                "Text : STRING := 'c    d'",
                "Text : STRING := 'c   d'",
            ),
        ),
        (
            "one element of a matrix",
            "3,4]",
            "3,5]",
            line(
                tags,
                "  Matrix values 0 := [1,2, 3,4]",
                "  Matrix values 0 := [1,2, 3,5]",
            ),
        ),
        (
            "configuration of a module",
            r#"DataType="INT" Radix="Decimal" Value="1000""#,
            r#"DataType="INT" Radix="Decimal" Value="2000""#,
            line(
                "modules.txt",
                "      ConfigTag.FilterOffOn : INT := 1000",
                "      ConfigTag.FilterOffOn : INT := 2000",
            ),
        ),
    ] {
        let new = read("a.L5X", change(MIXER, old, new));
        assert_eq!(
            changed_lines(&read("a.L5X", MIXER), &new),
            [changed],
            "{edit}"
        );
    }

    for (source, old, new, path, shown) in [
        (
            LINE,
            r#"Rate="100""#,
            r#"Rate="50""#,
            "tasks.txt",
            r#"Rate="50""#,
        ),
        (
            MIXER,
            r#"RPI="20000""#,
            r#"RPI="5000""#,
            "modules.txt",
            r#"RPI="5000""#,
        ),
        (
            MIXER,
            "Disabled=\"true\"",
            "Disabled=\"false\"",
            "programs/Mixer/program.txt",
            "Disabled: false",
        ),
        (
            MIXER,
            "InhibitTask=\"true\"",
            "InhibitTask=\"false\"",
            "tasks.txt",
            "InhibitTask=\"false\"",
        ),
        (
            MIXER,
            "Type=\"I\"",
            "Type=\"N\"",
            "programs/Mixer/Main.ladder",
            "// [en-US] New",
        ),
    ] {
        let new = read("a.L5X", change(source, old, new));
        let changes = changed_lines_of(&read("a.L5X", source), &new);
        assert_eq!(changes, [path], "{old}");
        assert!(body(&new, path).contains(shown), "{old}");
    }
}

/// Names of the texts that differ.
fn changed_lines_of(old: &Reading, new: &Reading) -> Vec<String> {
    let new = texts(new);
    let different = texts(old).into_iter().filter(|text| !new.contains(text));
    different.map(|(path, _)| path).collect()
}

#[test]
fn the_order_of_rungs_shows() {
    let path = "programs/P/R.ladder";
    let (old, new) = (
        rungs(&["XIC(a)OTE(b)", "XIC(c)OTE(d)"]),
        rungs(&["XIC(c)OTE(d)", "XIC(a)OTE(b)"]),
    );
    assert_eq!(body(&old, path), "XIC(a)OTE(b);\nXIC(c)OTE(d);\n");
    assert_eq!(body(&new, path), "XIC(c)OTE(d);\nXIC(a)OTE(b);\n");
}

#[test]
fn branches_in_a_row_and_inside_each_other_keep_their_structure() {
    let text = "[XIC(a),XIC(b)][XIC(c),[XIC(d),XIO(e)]XIC(f),]TON(T1,?,?)[OTE(g),XIC(h)OTE(i)]";
    let reading = rungs(&[text]);
    let shown = body(&reading, "programs/P/R.ladder");
    assert_eq!(shown, format!("{text};\n"));
    let parsed = ladder::parse(shown);
    assert_eq!((parsed.len(), parsed[0].series.len()), (1, 4));
    let ladder::Element::Parallel { branches } = &parsed[0].series[1] else {
        panic!("{parsed:#?}");
    };
    // An empty branch is a wire around the others.
    assert_eq!(branches.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2, 0]);
}

#[test]
fn texts_of_tags_keep_their_blanks_and_a_wrong_length_shows() {
    let tag = |len: u32, text: &str| {
        let reading = controller(&format!(
            "<Tags><Tag Name=\"S\" DataType=\"STRING\"><Data Format=\"Decorated\">\
             <Structure DataType=\"STRING\"><DataValueMember Name=\"LEN\" Value=\"{len}\"/>\
             <DataValueMember Name=\"DATA\"><![CDATA['{text}']]></DataValueMember></Structure>\
             </Data></Tag></Tags>"
        ));
        body(&reading, "controller/tags.data").to_owned()
    };
    assert_eq!(tag(5, "a   b"), "S : STRING := 'a   b'\n");
    assert_eq!(tag(6, "$'x$0D$l$$ü"), "S : STRING := '$'x$0D$l$$ü'\n");
    assert_eq!(tag(3, "a   b"), "S : STRING := 'a   b' (LEN 3)\n");
}

#[test]
fn parts_that_are_rare_or_unknown_are_not_lost() {
    let reading = read("mixer.L5X", MIXER);
    let shows = |path: &str, text: &str| {
        assert!(body(&reading, path).contains(text), "{path}: {text}");
    };
    shows(
        "controller/controller.txt",
        "exported part: Program Mixer\n",
    );
    shows("controller/controller.txt", "Vendor Name=\"Plant\"");
    shows(
        "modules.txt",
        "InputTag ExternalAccess=\"Read/Write\": live",
    );
    shows("modules.txt", "Comment Operand=\".DATA.3\": Level switch");
    shows("types/STRING_20.data", "// Family=StringFamily\n");
    shows("controller/tags.data", "ForceData Format=\"L5K\": [0,0,1]");
    shows(
        "programs/Mixer/Chart.txt",
        "DirectedLink Branch#1.Leg#1 -> Transition(Tran_0)",
    );
    shows(
        "programs/Mixer/Main.ladder",
        "// (rung type I instead of N)\nXIC(a)OTE(b);",
    );

    let sheets = "<FBDContent><Sheet Number=\"1\"/><Extra Note=\"kept\"/></FBDContent>";
    let reading = routine("FBD", sheets);
    assert!(body(&reading, "programs/P/R.txt").contains("Extra Note=\"kept\""));
    let rung = "<RLLContent><Rung><Text>NOP();</Text><Extra Note=\"kept\"/></Rung></RLLContent>";
    let reading = routine("RLL", rung);
    assert_eq!(
        body(&reading, "programs/P/R.ladder"),
        "// Extra Note=\"kept\"\nNOP();\n"
    );
}

#[test]
fn source_keys_are_reported_and_never_shown() {
    let open = "<Routine Name=\"Main\" Type=\"RLL\">";
    for (key, value) in [
        ("SourceKey", "topsecret"),
        ("EncodedSourceKey", "topsecret"),
    ] {
        let locked = format!("<Routine Name=\"Main\" Type=\"RLL\" {key}=\"{value}\">");
        let reading = read("a.L5X", change(MIXER, open, &locked));
        let shown = body(&reading, "programs/Mixer/program.txt");
        assert!(reading.protected);
        assert!(
            shown.contains(&format!("routine Main : RLL {{{key}=(not shown)}}")),
            "{shown}"
        );
        for text in &reading.texts {
            assert!(!text.body.contains("secret") && !text.body.contains("hidden key"));
        }
    }
    let none = "<AddOnInstructionDefinitions><AddOnInstructionDefinition Name=\"A\" \
                SourceProtectionType=\"None\"/></AddOnInstructionDefinitions>";
    assert!(!controller(none).protected);
}

#[test]
fn names_that_differ_only_in_case_or_look_numbered_keep_their_texts() {
    let routine = |name: &str| {
        format!(
            "<Routine Name=\"{name}\" Type=\"ST\"><STContent><Line>{name}</Line></STContent></Routine>"
        )
    };
    let routines = ["A", "a", "a (2)"].map(routine).concat();
    let reading = controller(&format!(
        "<Programs><Program Name=\"P\"><Routines>{routines}</Routines></Program></Programs>"
    ));
    let codes: Vec<_> = reading
        .texts
        .iter()
        .filter(|t| t.lang == Lang::St)
        .collect();
    let paths: std::collections::BTreeSet<_> =
        codes.iter().map(|t| t.path.to_lowercase()).collect();
    assert_eq!((codes.len(), paths.len()), (3, 3));
}

#[test]
fn the_order_of_tags_and_modules_has_no_meaning() {
    let (start, rest) = LINE.split_once("<Tag Name=\"Speeds\"").unwrap();
    let (speeds, rest) = rest.split_once("</Tag>\n").unwrap();
    let (count, rest) = rest.split_once("</Tag>\n").unwrap();
    let swapped = format!("{start}{count}</Tag>\n<Tag Name=\"Speeds\"{speeds}</Tag>\n{rest}");
    assert_ne!(swapped, LINE);
    assert_eq!(texts(&read("a.L5X", swapped)), texts(&read("a.L5X", LINE)));
}

#[test]
fn members_of_a_type_keep_their_order() {
    let new = LINE.replace(
        r#"Name="Speed" DataType="REAL" Dimension"#,
        r#"Name="Swap" DataType="REAL" Dimension"#,
    );
    let changes = changed_lines(&read("a.L5X", LINE), &read("a.L5X", new));
    assert_eq!(changes, ["types/Recipe.data: Speed : REAL -> Swap : REAL"]);
}

#[test]
fn protected_content_is_named_but_not_shown() {
    let reading = read("line.L5X", LINE);
    assert!(reading.protected);
    let note = body(&reading, "instructions/Secret.txt");
    assert!(
        note.contains("Name=\"Secret\"") && note.contains("source protection"),
        "{note}"
    );
    assert!(note.contains("Locked by its author"));
    assert!(!reading.texts.iter().any(|t| t.body.contains("Payload")));

    let (start, rest) = LINE.split_once("<EncodedData").unwrap();
    let (_, end) = rest.split_once("</EncodedData>").unwrap();
    assert!(!read("a.L5X", format!("{start}{end}")).protected);
}

#[test]
fn a_protected_routine_leaves_a_note_in_its_place() {
    let locked = change(
        LINE,
        "<Routine Name=\"Rungs\" Type=\"RLL\">",
        "<EncodedData EncodedType=\"Routine\" Name=\"Hidden\" Type=\"RLL\" EncryptionConfig=\"8\">\
         <![CDATA[payload]]></EncodedData><Routine Name=\"Rungs\" Type=\"RLL\">",
    );
    let reading = read("a.L5X", locked);
    assert!(body(&reading, "programs/Main/Hidden.txt").contains("source protection"));
    assert!(body(&reading, "programs/Main/program.txt").contains("routine Hidden : RLL"));
}

#[test]
fn damaged_exports_are_errors() {
    assert!(error("a.L5X", &LINE[..LINE.len() / 2]).contains("XML"));
    assert!(error("a.L5X", "<RSLogix5000Content/>").contains("Controller"));
    assert!(!error("a.L5X", [1u8, 2, 3]).is_empty());
}

/// Self-made after the public L5K description.
const L5K: &str = "(*********************************************

  Import-Export
  Version   := RSLogix 5000 v20.01
  Owner     := Somebody
  Exported  := Mon Mar 04 10:11:12 2024

**********************************************)
IE_VER := 2.11;

CONTROLLER Line1 (ProcessorType := \"1756-L63\")
\tPROGRAM Main (MAIN := \"Rungs\")
\t\tROUTINE Rungs
\t\t\tN: XIC(Start)OTE(Run);
\t\tEND_ROUTINE
\t\tENCODED_DATA (EncodedType := ROUTINE, Name := \"Hidden\")
\t\t\tpayload0001
\t\tEND_ENCODED_DATA
\tEND_PROGRAM
END_CONTROLLER
";

#[test]
fn l5k_text_loses_only_its_header_and_encoded_content() {
    let old = read("line.L5K", L5K);
    assert_eq!(old.tool.as_deref(), Some("RSLogix 5000 v20.01"));
    assert!(old.protected);
    let source = body(&old, "source.txt");
    assert!(source.contains("IE_VER := 2.11;") && source.contains("XIC(Start)OTE(Run);"));
    assert!(source.contains("Name := \"Hidden\"") && source.contains("END_PROGRAM"));
    let again = change(L5K, "Mon Mar 04 10:11:12 2024", "Fri Mar 08 10:11:12 2024");
    let again = change(&again, "payload0001", "payload0002");
    assert_eq!(texts(&old), texts(&read("line.L5K", again)));
}

#[test]
fn l5k_attributes_over_several_lines_are_kept_and_source_keys_are_not() {
    let source = "CONTROLLER x
ENCODED_DATA (EncodedType := ROUTINE,
              Name := \"Hidden\",
              Description := \"$\"a) (b\",
              Revision := \"1.0\")
  payload
END_ENCODED_DATA
ROUTINE R (SourceKey := \"topsecret\", Description := \"SourceKey of R\")
  N: NOP();
END_ROUTINE
END_CONTROLLER
";
    let reading = read("a.L5K", source);
    assert!(reading.protected);
    assert_eq!(
        body(&reading, "source.txt"),
        "CONTROLLER x
ENCODED_DATA (EncodedType := ROUTINE,
              Name := \"Hidden\",
              Description := \"$\"a) (b\",
              Revision := \"1.0\")
(* source protection, content left out *)
END_ENCODED_DATA
ROUTINE R (SourceKey := (not shown), Description := \"SourceKey of R\")
  N: NOP();
END_ROUTINE
END_CONTROLLER
"
    );
}
