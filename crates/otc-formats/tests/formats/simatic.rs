use super::*;
use otc_formats::ladder;

const MOTOR: &str = include_str!("../fixtures/motor.xml");

/// A block with one network.
fn network(source: &str) -> String {
    format!(
        "<Document><Engineering version=\"V18\"/><SW.Blocks.FC ID=\"0\"><AttributeList>\
         <Name>Test</Name></AttributeList>\
         <ObjectList><SW.Blocks.CompileUnit ID=\"1\"><AttributeList><NetworkSource>{source}\
         </NetworkSource></AttributeList></SW.Blocks.CompileUnit></ObjectList></SW.Blocks.FC></Document>"
    )
}

fn local(id: u32, name: &str) -> String {
    format!(
        "<Access Scope=\"LocalVariable\" UId=\"{id}\"><Symbol><Component Name=\"{name}\"/></Symbol></Access>"
    )
}

/// `7.in1` is a pin, `7` an operand, `|` the power rail.
fn wire(ends: &[&str]) -> String {
    let ends: String = ends
        .iter()
        .map(|end| match end.split_once('.') {
            _ if *end == "|" => "<Powerrail/>".to_owned(),
            Some((id, pin)) => format!("<NameCon UId=\"{id}\" Name=\"{pin}\"/>"),
            None => format!("<IdentCon UId=\"{end}\"/>"),
        })
        .collect();
    format!("<Wire>{ends}</Wire>")
}

/// The ladder text of an FBD or LAD network.
fn drawn(parts: &[String], wires: &[String]) -> String {
    let net = format!(
        "<FlgNet><Parts>{}</Parts><Wires>{}</Wires></FlgNet>",
        parts.concat(),
        wires.concat()
    );
    let reading = read("a.xml", network(&net));
    body(&reading, "Test/networks.ladder").to_owned()
}

fn part(id: u32, name: &str) -> String {
    format!("<Part Name=\"{name}\" UId=\"{id}\"/>")
}

#[test]
fn ladder_networks_become_the_neutral_notation() {
    let reading = read("motor.xml", MOTOR);
    assert_eq!(reading.tool.as_deref(), Some("TIA Portal V17"));
    assert!(!reading.protected);
    let text = body(&reading, "Motor/networks.ladder");
    assert_eq!(
        text,
        "// Seal-in
[NO(#Start),NO(#Run)]NC(#Stop)COIL(#Run);
NO(#Run)TON(#Delay,Version=1.0,time_type=Time,PT := T#5s,IN <- rung,Q -> rung)SET(\"Panel\".Lamp[2]);
{ see networks.st };
"
    );
    let rungs = ladder::parse(text);
    assert_eq!(rungs.len(), 3);
    assert!(!rungs[1].series.is_empty());
    assert_eq!(
        body(&reading, "Motor/networks.st"),
        "IF #Start THEN\n    \"Panel\".Count := 1; // one more\nEND_IF;\n"
    );
}

#[test]
fn the_interface_becomes_declarations() {
    let reading = read("motor.xml", MOTOR);
    assert_eq!(
        body(&reading, "Motor/interface.data"),
        "// Input
Start : Bool // Start button
Stop : Bool {ExternalAccessible=false}
// Output
Run : Bool
// Static
Delay : TON_TIME {Version=1.0}
Delay.PT : Time
Data : Struct
Data.Speed : Int := 50
List : Array[0..1] of Int
List[0] := 7
"
    );
    assert!(body(&reading, "Motor/properties.txt").contains("// One motor"));
}

#[test]
fn a_new_export_with_other_ids_gives_the_same_text() {
    let old = read("motor.xml", MOTOR);
    let again = change(
        MOTOR,
        "2024-03-04T09:11:12.1234567Z",
        "2024-06-04T09:11:12.1234567Z",
    );
    let again = change(&again, "2024-03-04T09:00:00Z", "2024-06-04T09:00:00Z");
    let again = again
        .replace("UId=\"", "UId=\"9")
        .replace(" ID=\"", " ID=\"A");
    assert_eq!(texts(&old), texts(&read("motor.xml", again)));
    // Usual values of a member may be written out or not.
    let usual = "<BooleanAttribute Name=\"ExternalAccessible\" SystemDefined=\"true\">true</BooleanAttribute>";
    let short = change(MOTOR, usual, "");
    let short = change(
        &short,
        " Remanence=\"NonRetain\" Accessibility=\"Public\"",
        "",
    );
    assert_eq!(texts(&old), texts(&read("motor.xml", short)));
}

#[test]
fn one_changed_contact_changes_one_line() {
    let new = change(MOTOR, "<Negated Name=\"operand\" />", "");
    assert_eq!(
        changed_lines(&read("a.xml", MOTOR), &read("a.xml", new)),
        [
            "Motor/networks.ladder: [NO(#Start),NO(#Run)]NC(#Stop)COIL(#Run); -> \
          [NO(#Start),NO(#Run)]NO(#Stop)COIL(#Run);"
        ]
    );
}

#[test]
fn function_block_trees_become_series_and_branches() {
    // Out := (a AND NOT b) OR c
    let and = "<Part Name=\"A\" UId=\"10\"><TemplateValue Name=\"Card\" Type=\"Cardinality\">2\
               </TemplateValue><Negated Name=\"in2\"/></Part>";
    let parts = [
        local(1, "a"),
        local(2, "b"),
        local(3, "c"),
        local(4, "Out"),
        and.to_owned(),
        part(11, "O"),
        part(12, "Coil"),
    ];
    let wires = [
        wire(&["1", "10.in1"]),
        wire(&["2", "10.in2"]),
        wire(&["10.out", "11.in1"]),
        wire(&["3", "11.in2"]),
        wire(&["11.out", "12.in"]),
        wire(&["4", "12.operand"]),
    ];
    assert_eq!(drawn(&parts, &wires), "[NO(#a)NC(#b),NO(#c)]COIL(#Out);\n");
}

#[test]
fn a_negated_or_shared_result_is_listed_instead_of_drawn() {
    let or = "<Part Name=\"O\" UId=\"11\"><Negated Name=\"in1\"/></Part>".to_owned();
    let parts = [
        local(1, "a"),
        local(2, "b"),
        local(3, "c"),
        local(4, "Out"),
        part(10, "A"),
        or,
        part(12, "Coil"),
    ];
    let wires = [
        wire(&["1", "10.in1"]),
        wire(&["2", "10.in2"]),
        wire(&["10.out", "11.in1"]),
        wire(&["3", "11.in2"]),
        wire(&["11.out", "12.in"]),
        wire(&["4", "12.operand"]),
    ];
    let negated = drawn(&parts, &wires);
    assert_eq!(
        negated,
        "{
  A#1 in1 := #a, in2 := #b
  O#1 in2 := #c, in1 <- NOT A#1.out
  Coil#1 operand := #Out, in <- O#1.out
};
"
    );
    let rungs = ladder::parse(&negated);
    assert!(rungs.len() == 1 && rungs[0].series.is_empty());
}

#[test]
fn a_bridge_in_a_ladder_network_is_listed() {
    let names = ["a", "b", "c", "d", "e"];
    let mut parts: Vec<String> = (1..).zip(names).map(|(id, n)| local(id, n)).collect();
    parts.extend((11..16).map(|id| part(id, "Contact")));
    parts.extend([part(16, "Coil"), local(6, "Out")]);
    let mut wires = vec![
        wire(&["|", "11.in", "12.in"]),
        wire(&["11.out", "13.in", "14.in"]),
        wire(&["12.out", "13.out", "15.in"]),
        wire(&["14.out", "15.out", "16.in"]),
        wire(&["6", "16.operand"]),
    ];
    wires.extend((1..6).map(|id| wire(&[&id.to_string(), &format!("{}.operand", id + 10)])));
    let text = drawn(&parts, &wires);
    assert!(text.starts_with("{\n") && text.ends_with("};\n"), "{text}");
    for name in names {
        assert!(text.contains(&format!("operand := #{name}")), "{text}");
    }
}

#[test]
fn a_part_that_is_not_connected_is_never_lost() {
    let parts = [
        local(1, "a"),
        local(2, "Out"),
        part(10, "Contact"),
        part(11, "Coil"),
        part(12, "Move"),
    ];
    let wires = [
        wire(&["|", "10.in"]),
        wire(&["1", "10.operand"]),
        wire(&["10.out", "11.in"]),
        wire(&["2", "11.operand"]),
    ];
    assert!(drawn(&parts, &wires).contains("Move#1"));
    // A wire to a part that does not exist.
    let wires = [&wires[..], &[wire(&["10.out", "99.in"])]].concat();
    assert!(drawn(&parts[..4], &wires).contains("wire not understood"));
    let parts = [&parts[..4], &[local(3, "forgotten")]].concat();
    assert!(drawn(&parts, &wires[..4]).contains("operand without a wire: #forgotten"));
}

#[test]
fn statement_lists_become_text() {
    let list = "<StatementList><StlStatement UId=\"21\"><StlToken Text=\"A\"/>\
        <Access Scope=\"GlobalVariable\"><Symbol><Component Name=\"Start\"/></Symbol></Access></StlStatement>\
        <StlStatement><StlToken Text=\"Assign\"/><Access Scope=\"Address\">\
        <Address Area=\"Output\" Type=\"Bool\" BitOffset=\"9\"/></Access>\
        <LineComment><Text>lamp</Text></LineComment></StlStatement></StatementList>";
    let reading = read("a.xml", network(list));
    assert_eq!(
        body(&reading, "Test/networks.il"),
        "A \"Start\"\nAssign %Q1.1 // lamp\n"
    );
}

#[test]
fn a_protected_block_shows_what_the_export_shows() {
    let xml = "<Document><Engineering version=\"V17\"/><SW.Blocks.FC ID=\"0\"><AttributeList>\
        <Interface><Sections><Section Name=\"Input\"><Member Name=\"x\" Datatype=\"Int\"/></Section></Sections>\
        </Interface><IsKnowHowProtected>true</IsKnowHowProtected><Name>Locked</Name></AttributeList>\
        </SW.Blocks.FC></Document>";
    let reading = read("a.xml", xml);
    assert!(reading.protected);
    assert_eq!(
        body(&reading, "Locked/interface.data"),
        "// Input\nx : Int\n"
    );
    assert!(body(&reading, "Locked/properties.txt").contains("know-how protected"));
    assert!(!read("a.xml", xml.replace("true", "false")).protected);
}

#[test]
fn tag_tables_are_sorted_and_types_are_declared() {
    let tag = |name: &str, address: &str| {
        format!(
            "<SW.Tags.PlcTag ID=\"1\"><AttributeList><DataTypeName>Bool</DataTypeName>\
             <ExternalAccessible>true</ExternalAccessible><LogicalAddress>{address}</LogicalAddress>\
             <Name>{name}</Name></AttributeList></SW.Tags.PlcTag>"
        )
    };
    let table = |tags: [String; 2]| {
        format!(
            "<Document><Engineering version=\"V17\"/><SW.Tags.PlcTagTable ID=\"0\"><AttributeList>\
             <Name>Panel</Name></AttributeList><ObjectList>{}</ObjectList></SW.Tags.PlcTagTable></Document>",
            tags.concat()
        )
    };
    let (start, lamp) = (tag("Start", "%I0.0"), tag("Lamp", "%Q0.0"));
    let one = read("a.xml", table([start.clone(), lamp.clone()]));
    let other = read("a.xml", table([lamp, start]));
    assert_eq!(
        body(&one, "tags/Panel.data"),
        "Lamp AT %Q0.0 : Bool\nStart AT %I0.0 : Bool\n"
    );
    assert_eq!(texts(&one), texts(&other));

    let kind = "<Document><Engineering version=\"V17\"/><SW.Types.PlcStruct ID=\"0\"><AttributeList>\
        <Interface><Sections><Section Name=\"None\"><Member Name=\"Speed\" Datatype=\"Real\"/></Section>\
        </Sections></Interface><Name>Recipe</Name></AttributeList></SW.Types.PlcStruct></Document>";
    assert_eq!(
        body(&read("a.xml", kind), "Recipe/interface.data"),
        "Speed : Real\n"
    );
}

#[test]
fn damaged_exports_are_errors() {
    assert!(error("a.xml", &MOTOR[..MOTOR.len() / 2]).contains("XML"));
    assert!(
        error(
            "a.xml",
            "<Document><Engineering version=\"V17\"/></Document>"
        )
        .contains("no object")
    );
}

const MIXER: &str = include_str!("../fixtures/mixer.xml");

#[test]
fn calls_boxes_and_operands_of_every_kind_are_named() {
    let reading = read("Mixer.xml", MIXER);
    let main = "[NO(\"Panel DB\".Start)Eq(SrcType=Int,in1 := 5,in2 := \"LIMIT\"),\
                PContact(bit := %M1.4,operand := #Word.%X3)]\
                [Move(DisabledENO=true,in := 5,out1 := #Sum),\
                Call(\"Valve\",\"Valve_DB\",Open := \"Lamp\":P)];\n";
    // The networks in other languages leave a note, so that the order stays visible.
    let notes = "{ see networks.il };\n{ see networks.st };\n";
    assert_eq!(
        body(&reading, "Mixer/networks.ladder"),
        format!("{main}{notes}")
    );
    assert_eq!(
        body(&reading, "Mixer/networks.il"),
        "next: CALL \"Valve\", \"Valve_DB\" (Open := #Go)\nJU next\n"
    );
    assert_eq!(
        body(&reading, "Mixer/networks.st"),
        "\"Calc\"(A := #List[3]);\n\nABS(#x);\n"
    );
    assert_eq!(
        body(&reading, "Data/interface.data"),
        "// Static\nSpeed : Real {Remanence=Retain, SetPoint=true} := 1.5\n"
    );
}

#[test]
fn small_edits_of_a_network_show() {
    let old = read("Mixer.xml", MIXER);
    for (edit, before, after, shown) in [
        (
            "compared value",
            "<ConstantValue>5<",
            "<ConstantValue>6<",
            "in1 := 6",
        ),
        ("operator", "Name=\"Eq\"", "Name=\"Ne\"", "Ne(SrcType=Int"),
        (
            "instance",
            "<Component Name=\"Valve_DB\" />",
            "<Component Name=\"Valve_2\" />",
            "\"Valve_2\"",
        ),
        ("bit", "BitOffset=\"12\"", "BitOffset=\"13\"", "%M1.5"),
        (
            "end of a branch",
            "<NameCon UId=\"31\" Name=\"out\" /><NameCon UId=\"33\" Name=\"in1\" />",
            "<NameCon UId=\"31\" Name=\"out\" /><NameCon UId=\"35\" Name=\"en\" />",
            "{\n",
        ),
    ] {
        let new = read("Mixer.xml", change(MIXER, before, after));
        let shows = |reading: &Reading| body(reading, "Mixer/networks.ladder").contains(shown);
        assert!(!shows(&old) && shows(&new), "{edit}");
    }
}

#[test]
fn branches_in_a_row_and_inside_each_other_keep_their_structure() {
    // [a[b,c]d , e][f,g]OUT
    let names = ["a", "b", "c", "d", "e", "f", "g"];
    let mut parts: Vec<String> = (1..).zip(names).map(|(id, n)| local(id, n)).collect();
    parts.extend((11..18).map(|id| part(id, "Contact")));
    parts.extend([
        local(8, "OUT"),
        part(18, "Coil"),
        part(20, "O"),
        part(21, "O"),
        part(22, "O"),
    ]);
    let mut wires = vec![
        wire(&["|", "11.in", "15.in"]),
        wire(&["11.out", "12.in", "13.in"]),
        wire(&["12.out", "20.in1"]),
        wire(&["13.out", "20.in2"]),
        wire(&["20.out", "14.in"]),
        wire(&["14.out", "21.in1"]),
        wire(&["15.out", "21.in2"]),
        wire(&["21.out", "16.in", "17.in"]),
        wire(&["16.out", "22.in1"]),
        wire(&["17.out", "22.in2"]),
        wire(&["22.out", "18.in"]),
        wire(&["8", "18.operand"]),
    ];
    wires.extend((1..8).map(|id| wire(&[&id.to_string(), &format!("{}.operand", id + 10)])));
    assert_eq!(
        drawn(&parts, &wires),
        "[NO(#a)[NO(#b),NO(#c)]NO(#d),NO(#e)][NO(#f),NO(#g)]COIL(#OUT);\n"
    );
}

#[test]
fn a_negated_output_is_not_lost() {
    let and = "<Part Name=\"A\" UId=\"10\"><Negated Name=\"out\"/></Part>".to_owned();
    let parts = [
        local(1, "a"),
        local(2, "b"),
        local(3, "Out"),
        and,
        part(11, "Coil"),
    ];
    let wires = [
        wire(&["1", "10.in1"]),
        wire(&["2", "10.in2"]),
        wire(&["10.out", "11.in"]),
        wire(&["3", "11.operand"]),
    ];
    let text = drawn(&parts, &wires);
    assert!(text.contains("A#1 in1 := #a, in2 := #b, NOT out"), "{text}");
}

#[test]
fn a_ladder_without_its_rail_is_not_shown_as_connected() {
    let parts = [
        local(1, "a"),
        local(2, "Out"),
        part(10, "Contact"),
        part(11, "Coil"),
    ];
    let wires = [
        wire(&["1", "10.operand"]),
        wire(&["10.out", "11.in"]),
        wire(&["2", "11.operand"]),
    ];
    assert!(drawn(&parts, &wires).starts_with("{\n"));
}

#[test]
fn references_and_unknown_access_are_visible() {
    let access = |attribute: &str| {
        let operand = format!(
            "<Access Scope=\"LocalVariable\" UId=\"1\"><Symbol><Component Name=\"p\" {attribute}/>\
             </Symbol></Access>"
        );
        let parts = [operand, part(10, "Coil")];
        drawn(&parts, &[wire(&["|", "10.in"]), wire(&["1", "10.operand"])])
    };
    assert_eq!(access("AccessModifier=\"None\""), "COIL(#p);\n");
    assert_eq!(access("AccessModifier=\"Reference\""), "COIL(#p^);\n");
    assert_eq!(
        access("SimpleAccessModifier=\"Periphery\""),
        "COIL(#p:P);\n"
    );
    assert_eq!(
        access("SimpleAccessModifier=\"Other\""),
        "COIL(#p:Other);\n"
    );
}

#[test]
fn a_new_schema_version_is_not_a_change() {
    let schema = "http://www.siemens.com/automation/Openness/SW/NetworkSource/FlgNet/v4";
    let newer = change(MIXER, schema, &schema.replace("v4", "v5"));
    let interface = "http://www.siemens.com/automation/Openness/SW/Interface/v5";
    let newer = newer.replace(interface, &interface.replace("v5", "v6"));
    assert_eq!(texts(&read("a.xml", MIXER)), texts(&read("a.xml", newer)));
}
