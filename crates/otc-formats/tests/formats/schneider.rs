use super::*;
use otc_formats::ladder;

const PUMP: &str = include_str!("../fixtures/pump.smbp");
const STATION: &str = include_str!("../fixtures/station.XEF");

/// One element of the ladder grid of Machine Expert - Basic.
fn cell(kind: &str, row: u32, column: u32, sides: &str, operand: &str) -> String {
    format!(
        "<LadderEntity><ElementType>{kind}</ElementType><Descriptor>{operand}</Descriptor>\
         <Row>{row}</Row><Column>{column}</Column><ChosenConnection>{sides}</ChosenConnection></LadderEntity>"
    )
}

/// The texts of a project with one rung.
fn rung(cells: &[String]) -> Reading {
    let xml = format!(
        "<ProjectDescriptor><SoftwareConfiguration><Pous><ProgramOrganizationUnits><Name>P</Name><Rungs>\
         <RungEntity><LadderElements>{}</LadderElements><InstructionLines><InstructionLineEntity>\
         <InstructionLine>LD %M0</InstructionLine></InstructionLineEntity></InstructionLines></RungEntity>\
         </Rungs></ProgramOrganizationUnits></Pous></SoftwareConfiguration></ProjectDescriptor>",
        cells.concat()
    );
    read("a.smbp", xml)
}

#[test]
fn grid_rungs_become_the_neutral_notation() {
    let reading = read("pump.smbp", PUMP);
    assert_eq!(
        reading.tool.as_deref(),
        Some("Machine Expert - Basic 1.6.0.0")
    );
    let ladder_text = body(&reading, "programs/MAST.ladder");
    assert_eq!(
        ladder_text,
        "// %L1 Start
// Seal-in of the pump
[NO(%I0.0,START),NO(%Q0.0,PUMP)]NC(%I0.1,STOP)COIL(%Q0.0,PUMP);
// Two outputs
NO(%I0.4)[COIL(%Q0.4),Jump(%L1)];
// Copy
Comparison(%MW0 > 10)Operation(%MW1 := %MW0 + 1);
// Timer block
{ shown as an instruction list };
// Written as a list
{ shown as an instruction list };
"
    );
    let rungs = ladder::parse(ladder_text);
    let drawn: Vec<_> = rungs.iter().map(|r| !r.series.is_empty()).collect();
    assert_eq!(drawn, [true, true, true, false, false]);
    assert_eq!(
        body(&reading, "programs/MAST.il"),
        "// Timer block
BLK   %TM0
LD    %I0.5
OR    %I0.6
IN
OUT_BLK
LD    Q
ST    %Q0.5
END_BLK
// Written as a list
LD    %M1
ST    %M2
"
    );
}

#[test]
fn edges_and_branches_over_several_columns_are_converted() {
    let reading = rung(&[
        cell("RisingEdge", 0, 0, "Down, Left, Right", "%I0.0"),
        cell("Line", 1, 0, "Left, Right, Up", ""),
        cell("NormalContact", 0, 1, "Left, Right", "%I0.1"),
        cell("NegatedContact", 1, 1, "Left, Right", "%I0.2"),
        cell("NormalContact", 0, 2, "Down, Left, Right", "%I0.3"),
        cell("FallingEdge", 1, 2, "Up, Left", "%I0.4"),
        cell("Line", 0, 3, "Left, Right", ""),
        cell("Coil", 0, 4, "Left", "%Q0.0"),
    ]);
    // The line in row 1 bridges the first contact, so the drawing holds a short circuit.
    assert!(body(&reading, "programs/P.ladder").contains("instruction list"));

    let reading = rung(&[
        cell("RisingEdge", 0, 0, "Down, Left, Right", "%I0.0"),
        cell("VerticalLine", 1, 0, "Up, Right", ""),
        cell("NormalContact", 0, 1, "Left, Right", "%I0.1"),
        cell("NegatedContact", 1, 1, "Left, Right", "%I0.2"),
        cell("NormalContact", 0, 2, "Down, Left, Right", "%I0.3"),
        cell("FallingEdge", 1, 2, "Up, Left", "%I0.4"),
        cell("Line", 0, 3, "Left, Right", ""),
        cell("Coil", 0, 4, "Left", "%Q0.0"),
    ]);
    assert_eq!(
        body(&reading, "programs/P.ladder"),
        "RisingEdge(%I0.0)[NO(%I0.1)NO(%I0.3),NC(%I0.2)FallingEdge(%I0.4)]COIL(%Q0.0);\n"
    );
}

#[test]
fn a_bridge_and_an_inconsistent_drawing_fall_back_to_the_instruction_list() {
    let bridge = rung(&[
        cell("NormalContact", 0, 0, "Down, Left, Right", "%I0.0"),
        cell("VerticalLine", 1, 0, "Up, Right", ""),
        cell("NormalContact", 2, 0, "Left, Right", "%I0.1"),
        cell("Line", 0, 1, "Left, Right", ""),
        cell("NormalContact", 1, 1, "Down, Left, Right", "%I0.2"),
        cell("Line", 2, 1, "Up, Left", ""),
        cell("NormalContact", 0, 2, "Down, Left, Right", "%I0.3"),
        cell("NormalContact", 1, 2, "Up, Left", "%I0.4"),
        cell("Coil", 0, 3, "Left", "%Q0.0"),
    ]);
    // Connected to a neighbour that is not there, and to one that does not connect back.
    let gap = rung(&[
        cell("NormalContact", 0, 0, "Left, Right", "%I0.0"),
        cell("Coil", 0, 2, "Left", "%Q0.0"),
    ]);
    let one_sided = rung(&[
        cell("NormalContact", 0, 0, "Down, Left, Right", "%I0.0"),
        cell("NormalContact", 1, 0, "Left", "%I0.1"),
        cell("Coil", 0, 1, "Left", "%Q0.0"),
    ]);
    for reading in [bridge, gap, one_sided] {
        assert_eq!(
            body(&reading, "programs/P.ladder"),
            "{ shown as an instruction list };\n"
        );
        assert_eq!(body(&reading, "programs/P.il"), "LD %M0\n");
    }
}

#[test]
fn symbols_and_hardware_are_listed() {
    let reading = read("pump.smbp", PUMP);
    assert_eq!(
        body(&reading, "symbols.data"),
        "START AT %I0.0 : DiscretInput {DIFiltering=DIFilterings4ms}
LIMIT AT %MW2 : MemoryWord
LEVEL AT %MW10 : MemoryWord // Tank level
%TM0 : TimerTM {Preset=10, Base=OneSecond, Type=TON}
"
    );
    let hardware = body(&reading, "hardware.txt");
    assert!(hardware.contains("Reference: TM221CE24R") && hardware.contains("192.168.1.10"));
}

#[test]
fn only_the_changed_rung_differs() {
    let old = read("pump.smbp", PUMP);
    let negated = change(
        PUMP,
        "<ElementType>NegatedContact</ElementType>",
        "<ElementType>NormalContact</ElementType>",
    );
    assert_eq!(
        changed_lines(&old, &read("pump.smbp", negated)),
        [
            "programs/MAST.ladder: [NO(%I0.0,START),NO(%Q0.0,PUMP)]NC(%I0.1,STOP)COIL(%Q0.0,PUMP); -> \
          [NO(%I0.0,START),NO(%Q0.0,PUMP)]NO(%I0.1,STOP)COIL(%Q0.0,PUMP);"
        ]
    );
    // The place on the PC and the version of the tool are not part of the program.
    let moved = change(PUMP, "C:\\Users\\someone\\Pump.smbp", "D:\\Pump.smbp");
    let moved = change(&moved, "1.6.0.0", "1.7.0.0");
    assert_eq!(texts(&old), texts(&read("pump.smbp", moved)));
}

#[test]
fn the_order_of_elements_and_symbols_in_the_file_has_no_meaning() {
    let mut lines: Vec<&str> = PUMP.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.contains("<LadderEntity>"))
        .unwrap();
    lines.swap(first, first + 3);
    let words = lines
        .iter()
        .position(|l| l.contains("<MemoryWord>"))
        .unwrap();
    lines.swap(words, words + 1);
    let shuffled = lines.join("\n");
    assert_eq!(
        texts(&read("a.smbp", PUMP)),
        texts(&read("a.smbp", shuffled))
    );
}

#[test]
fn protection_is_reported_and_passwords_are_not_shown() {
    let open = read("a.smbp", PUMP);
    let locked = read("a.smbp", change(PUMP, "<IsActive>false", "<IsActive>true"));
    assert!(!open.protected && locked.protected);
    for reading in [open, locked] {
        assert!(!reading.texts.iter().any(|t| t.body.contains("topsecret")));
    }
}

#[test]
fn missing_parts_of_a_project_are_tolerated() {
    assert!(read("a.smbp", "<ProjectDescriptor/>").texts.is_empty());
    let bare = "<ProjectDescriptor><SoftwareConfiguration><ProgramOrganizationUnits><Rungs>\
                <RungEntity/><RungEntity><LadderElements><LadderEntity/></LadderElements></RungEntity>\
                </Rungs></ProgramOrganizationUnits></SoftwareConfiguration></ProjectDescriptor>";
    let reading = read("a.smbp", bare);
    assert!(body(&reading, "programs/unnamed.ladder").contains("instruction list"));
    assert!(error("a.smbp", [0u8, 1, 2]).contains("password"));
}

#[test]
fn xef_sections_variables_and_types_become_text() {
    let reading = read("station.XEF", STATION);
    assert_eq!(
        reading.tool.as_deref(),
        Some("Control Expert V15.1 - 210415")
    );
    assert_eq!(
        body(&reading, "programs/Pumps.st"),
        "IF Start THEN\n  Pump := TRUE;\nEND_IF;\n"
    );
    assert_eq!(body(&reading, "blocks/Ramp/Body.st"), "OUT := IN;\n");
    assert_eq!(
        body(&reading, "variables.data"),
        "Level : INT := 42\nStart AT %I0.1.0 : EBOOL // Start button\n"
    );
    assert!(body(&reading, "types/Motor.data").ends_with("Run : BOOL\nSpeed : INT\n"));
    let alarms = body(&reading, "programs/Alarms.txt");
    assert!(alarms.contains("contact contactVariableName=\"Fault\" typeContact=\"openContact\""));
    // The order of the sections is the order in which they run.
    let sections = body(&reading, "sections.txt");
    assert!(sections.find("Pumps") < sections.find("Alarms"));

    let again = change(STATION, "2024-3-4-10:11:12", "2024-6-4-10:11:12");
    let again = change(&again, "2024-3-4-10:10:0", "2024-6-4-10:10:0");
    assert_eq!(texts(&reading), texts(&read("station.XEF", again)));
}

const MIXER: &str = include_str!("../fixtures/mixer.smbp");

#[test]
fn blocks_and_edges_are_drawn_like_in_the_public_sample() {
    let reading = read("mixer.smbp", MIXER);
    assert_eq!(
        body(&reading, "programs/MAST.ladder"),
        "// %L1
[RisingEdge(%I0.2,Comment: edge,GO),FallingEdge(%I0.2)]Operation(%MW0 := %IW0.0);
Comparison(%MW0 > %KW1)Xor(%I0.1)Timer(%TM0);
"
    );
    let settings = body(&reading, "settings.txt");
    for shown in [
        "ManagementLevel: FunctLevelMan7_0\n",
        "  PeriodScan: 100\n",
        "  WatchdogPeriod: 250\n",
    ] {
        assert!(settings.contains(shown), "{settings}");
    }
}

#[test]
fn small_edits_of_a_project_show() {
    let old = read("mixer.smbp", MIXER);
    for (before, after, line) in [
        (
            "<Preset>5</Preset>",
            "<Preset>6</Preset>",
            "symbols.data: %TM0 : TimerTM {Preset=5, Base=OneSecond} -> \
             %TM0 : TimerTM {Preset=6, Base=OneSecond}",
        ),
        (
            "<Value>250</Value>",
            "<Value>300</Value>",
            "symbols.data: LIMIT AT %KW1 : ConstantWord := 250 -> \
             LIMIT AT %KW1 : ConstantWord := 300",
        ),
        (
            "<PeriodScan>100",
            "<PeriodScan>50",
            "settings.txt:   PeriodScan: 100 -> settings.txt:   PeriodScan: 50",
        ),
    ] {
        let new = read("mixer.smbp", change(MIXER, before, after));
        let line = line.replace("-> settings.txt:", "->");
        assert_eq!(changed_lines(&old, &new), [line]);
    }
}

#[test]
fn a_branch_over_three_rows_and_one_inside_another_keep_their_structure() {
    // [a[b,c],d]OUT, with the inner branch between the edges of columns 0 and 1.
    let nested = rung(&[
        cell("NormalContact", 0, 0, "Down, Left, Right", "a"),
        cell("NormalContact", 0, 1, "Down, Left, Right", "b"),
        cell("Coil", 0, 2, "Left", "OUT"),
        cell("VerticalLine", 1, 0, "Up, Right", ""),
        cell("NormalContact", 1, 1, "Up, Down, Left", "c"),
        cell("NormalContact", 2, 0, "Left, Right", "d"),
        cell("Line", 2, 1, "Up, Left", ""),
    ]);
    assert_eq!(
        body(&nested, "programs/P.ladder"),
        "[NO(a)[NO(b),NO(c)],NO(d)]COIL(OUT);\n"
    );
    let row = rung(&[
        cell("NormalContact", 0, 0, "Down, Left, Right", "a"),
        cell("NormalContact", 1, 0, "Up, Down, Left", "b"),
        cell("NormalContact", 2, 0, "Up, Left", "c"),
        cell("NormalContact", 0, 1, "Left, Right", "d"),
        cell("Coil", 0, 2, "Left", "OUT"),
    ]);
    assert_eq!(
        body(&row, "programs/P.ladder"),
        "[NO(a),NO(b),NO(c)]NO(d)COIL(OUT);\n"
    );
}

#[test]
fn only_the_switch_of_the_protection_counts() {
    // A project without protection still allows to be viewed.
    let open = read("a.smbp", MIXER);
    assert!(!open.protected);
    assert!(body(&open, "settings.txt").contains("ProjectProtection {Active=false, CanView=true}"));
    let active = "<ProjectProtection><Active>";
    let locked = change(
        MIXER,
        &format!("{active}false</Active>"),
        &format!("{active}true</Active><Password>topsecret</Password>"),
    );
    let locked = read("a.smbp", locked);
    assert!(locked.protected);
    let settings = body(&locked, "settings.txt");
    assert!(
        settings.contains("Active=true, Password (not shown), CanView=true"),
        "{settings}"
    );
    assert!(!settings.contains("topsecret"));
}

#[test]
fn a_block_without_its_program_shows_when_it_was_changed() {
    let mixer = include_str!("../fixtures/mixer.XEF");
    let old = read("a.XEF", mixer);
    let date = "dateTime=\"dt#2024-1-2-3:4:5\"";
    let changed = |element: &str| {
        let (start, rest) = mixer.split_once(element).unwrap();
        let new = format!(
            "{start}{element}{}",
            rest.replacen(date, "dateTime=\"dt#2025-1-2-3:4:5\"", 1)
        );
        changed_lines(&old, &read("a.XEF", new))
    };
    // The type is written out, so its date says nothing more.
    assert_eq!(changed("<DDTSource"), [""; 0]);
    assert_eq!(changed("<FBSource").len(), 1);
    assert!(body(&old, "sections.txt").contains("sectionActivation variableName=\"Enable\""));
}

#[test]
fn a_setting_that_is_only_called_protection_keeps_its_value() {
    let output = |value: &str| {
        let xml = format!(
            "<ProjectDescriptor><HardwareConfiguration><Output><ShortCircuitProtection>{value}\
             </ShortCircuitProtection></Output></HardwareConfiguration></ProjectDescriptor>"
        );
        read("a.smbp", xml)
    };
    assert!(!output("true").protected);
    assert!(body(&output("true"), "hardware.txt").contains("ShortCircuitProtection: true"));
    assert_ne!(texts(&output("true")), texts(&output("false")));
}
