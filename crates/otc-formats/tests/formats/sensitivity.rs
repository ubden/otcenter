//! Changes every single value of a file and removes every element, one at a time, and
//! checks that the text changes too. What may change without a trace is listed here with
//! its reason, and nothing else.

use std::collections::BTreeSet;
use std::ops::Range;

use super::*;

/// A value or an element, as `root/…/element@attribute` or `root/…/element`.
type Place = (String, Range<usize>);

/// The values and the elements of a well-formed XML source.
fn places(source: &str) -> (Vec<Place>, Vec<Place>) {
    let (mut values, mut elements) = (Vec::new(), Vec::new());
    let mut open: Vec<(&str, usize)> = Vec::new();
    let name = |open: &[(&str, usize)]| {
        let names: Vec<&str> = open.iter().map(|o| o.0).collect();
        names.join("/")
    };
    let mut at = 0;
    while let Some(start) = source[at..].find('<').map(|i| at + i) {
        if !open.is_empty() && !source[at..start].trim().is_empty() {
            values.push((name(&open), at..start));
        }
        let rest = &source[start..];
        let until = |end: &str| start + rest.find(end).unwrap() + end.len();
        if rest.starts_with("<!--") {
            at = until("-->");
        } else if rest.starts_with("<![CDATA[") {
            at = until("]]>");
            values.push((name(&open), start + 9..at - 3));
        } else if rest.starts_with("<?") {
            at = until("?>");
        } else if rest.starts_with("</") {
            at = until(">");
            elements.push((name(&open), open.pop().unwrap().1..at));
        } else {
            at = until(">");
            let tag = source[start + 1..at - 1].trim_end_matches('/');
            // CODESYS uses one kind of element for everything and puts its meaning into the name.
            let entry = tag
                .strip_prefix("Single")
                .and_then(|t| t.split(" Name=\"").nth(1)?.split('"').next());
            let element = tag.split_whitespace().next().unwrap();
            open.push((entry.unwrap_or(element), start));
            let mut from = start + 1;
            while let Some(equals) = source[from..at].find("=\"").map(|i| from + i) {
                let key = source[from..equals].split_whitespace().last().unwrap();
                let value = equals + 2;
                from = value + source[value..].find('"').unwrap() + 1;
                values.push((format!("{}@{key}", name(&open)), value..from - 1));
            }
            if source[..at].ends_with("/>") {
                elements.push((name(&open), open.pop().unwrap().1..at));
            }
        }
    }
    (values, elements)
}

fn other(value: &str) -> String {
    match (value.trim(), value.trim().parse::<i64>()) {
        ("true", _) => "false".into(),
        ("false", _) => "true".into(),
        (_, Ok(number)) => (number + 1).to_string(),
        _ => format!("{value}Z"),
    }
}

/// `allowed` holds ends of places, such as `@UId`, `Tag/Data` and `Data@Format`.
/// `Tag/*` means everything inside, and `Tag/` means removing the whole element.
#[track_caller]
fn everything_shows_except(path: &str, sources: &[&str], allowed: &[&str]) {
    let mut unused: BTreeSet<&str> = allowed.iter().copied().collect();
    let mut unexpected = BTreeSet::new();
    for source in sources {
        let before = texts(&read(path, source));
        let shows = |place: &Range<usize>, new: &str| {
            let mut changed = (*source).to_owned();
            changed.replace_range(place.clone(), new);
            match otc_formats::read(path, changed.as_bytes()) {
                Some(Ok(after)) => texts(&after) != before,
                _ => true,
            }
        };
        let mut check = |name: &str| {
            let matches = |rule: &&&str| match rule.strip_suffix('*') {
                Some(inside) => name.contains(&format!("/{inside}")),
                None => name.strip_suffix(**rule).is_some_and(|rest| {
                    rest.is_empty() || rest.ends_with('/') || rule.starts_with('@')
                }),
            };
            match allowed.iter().find(matches) {
                Some(rule) => drop(unused.remove(rule)),
                None => drop(unexpected.insert(name.to_owned())),
            }
        };
        let (values, elements) = places(source);
        let mut visible = Vec::new();
        for (name, place) in values {
            let value = &source[place.clone()];
            if shows(&place, &other(value)) {
                if !value.trim().is_empty() {
                    visible.push(place.start);
                }
            } else {
                check(&name);
            }
        }
        for (name, place) in elements {
            // Without a visible value there is nothing to lose.
            if visible.iter().any(|v| place.contains(v)) && !shows(&place, "") {
                check(&format!("{name}/"));
            }
        }
    }
    assert!(unexpected.is_empty(), "lost: {unexpected:#?}");
    assert!(unused.is_empty(), "not needed: {unused:#?}");
}

#[test]
fn l5x() {
    let sources = [
        include_str!("../fixtures/line.L5X"),
        include_str!("../fixtures/mixer.L5X"),
    ];
    everything_shows_except(
        "a.L5X",
        &sources,
        &[
            // About the export.
            "RSLogix5000Content@SchemaRevision",
            "RSLogix5000Content@SoftwareRevision",
            "RSLogix5000Content@TargetName",
            "RSLogix5000Content@ContainsContext",
            "RSLogix5000Content@Owner",
            "RSLogix5000Content@ExportDate",
            "Controller@LastModifiedDate",
            "AddOnInstructionDefinition@SoftwareRevision",
            "@Use",
            // Never shown.
            "@SourceKey",
            "EncodedData",
            // Live values.
            "InputTag/Data/*",
            "InputTag/Data",
            "InputTag/Data@Format",
            // Second form of a value, and the types that the declaration names already.
            "Data@Format",
            "Data@Length",
            "Tag/Data",
            "Tag/Data/",
            "ConfigTag/Data",
            "DefaultData",
            "DefaultData/",
            "DefaultData@Format",
            "DataValue/",
            "DataValue@DataType",
            "DataValue@Radix",
            "DataValueMember@DataType",
            "DataValueMember@Radix",
            "Array@DataType",
            "Array@Dimensions",
            "Array@Radix",
            "ArrayMember@DataType",
            "ArrayMember@Dimensions",
            "ArrayMember@Radix",
            "Structure@DataType",
            // Only the first and the last index of a row of values are named.
            "Element@Index",
            // Ids, numbers and looks of drawings.
            "@ID",
            "@X",
            "@Y",
            "@Width",
            "@HideDesc",
            "@Show",
            "@SheetSize",
            "@SheetOrientation",
            "Rung@Number",
            "Line@Number",
        ],
    );
}

#[test]
fn simatic_ml() {
    let sources = [
        include_str!("../fixtures/motor.xml"),
        include_str!("../fixtures/mixer.xml"),
    ];
    everything_shows_except(
        "a.xml",
        &sources,
        &[
            // About the export.
            "@UId",
            "@ID",
            "@CompositionName",
            "@xmlns",
            "Engineering@version",
            "DocumentInfo/*",
            "CodeModifiedDate",
            "CodeModifiedDate@ReadOnly",
            "@SystemDefined",
            // Facts about an operand or a block that is named.
            "@Informative",
            "Symbol/Address@Area",
            "Symbol/Address@Type",
            "Symbol/Address@BlockNumber",
            "Symbol/Address@BitOffset",
            "CallInfo/IntegerAttribute",
            "CallInfo/IntegerAttribute@Name",
            "CallInfo@BlockType",
            "CallInfo/Parameter@Name",
            "CallInfo/Parameter@Section",
            "CallInfo/Parameter@Type",
            "Component@AccessModifier",
            "Component/BooleanAttribute",
            "Component/BooleanAttribute@Name",
            "ConstantType",
            "Access@Scope",
            "Instance@Scope",
            "Symbol/Token/",
            // The language is shown when there are several.
            "Culture",
            "MultiLanguageText@Lang",
            // The usual value.
            "Member/AttributeList/",
            "Member/AttributeList/BooleanAttribute/",
            // A section without members.
            "Section@Name",
            // The language of a network is the extension of its text.
            "SW.Blocks.CompileUnit/AttributeList/ProgrammingLanguage",
            // The number of pins, and pins that a contact or a branch always has.
            "TemplateValue",
            "TemplateValue/",
            "TemplateValue@Name",
            "TemplateValue@Type",
            "NameCon@Name",
            // An output of a box that is connected to nothing.
            "Wire/",
        ],
    );
}

#[test]
fn smbp() {
    let sources = [
        include_str!("../fixtures/pump.smbp"),
        include_str!("../fixtures/mixer.smbp"),
    ];
    everything_shows_except(
        "a.smbp",
        &sources,
        &[
            // About the file.
            "@xmlns:xsd",
            "FullName",
            "ProjectVersion",
            "CurrentCultureName",
            // Never shown.
            "Password",
            // Part of the address.
            "Index",
            // A rung is shown as a drawing or as an instruction list, not as both.
            "InstructionLine",
            "IsLadderSelected",
            "IsLadderSelected/",
            "LadderEntity/ElementType",
            "LadderEntity/Descriptor",
            "LadderEntity/Row",
            "LadderEntity/Column",
            "LadderEntity/ChosenConnection",
        ],
    );
}

#[test]
fn xef() {
    let sources = [
        include_str!("../fixtures/station.XEF"),
        include_str!("../fixtures/mixer.XEF"),
    ];
    everything_shows_except(
        "a.XEF",
        &sources,
        &[
            // About the export.
            "fileHeader@company",
            "fileHeader@product",
            "fileHeader@content",
            "fileHeader@DTDVersion",
            "@dateTime",
        ],
    );
}

#[test]
fn plcopen() {
    let sources = [
        include_str!("../fixtures/pump.tc6.xml"),
        include_str!("../fixtures/mixer.tc6.xml"),
    ];
    everything_shows_except(
        "a.xml",
        &sources,
        &[
            // About the export.
            "fileHeader@companyName",
            "fileHeader@productName",
            "fileHeader@productVersion",
            "@creationDateTime",
            "@modificationDateTime",
            "@xmlns",
            "@xmlns:xhtml",
            "addData/data@name",
            "addData/data@handleUnknown",
            // Numbers and positions in drawings.
            "@localId",
            "position@x",
            "position@y",
            "scaling@x",
            "scaling@y",
        ],
    );
}

#[test]
fn codesys() {
    let sources = [include_str!("../fixtures/pump.export")];
    everything_shows_except(
        "a.export",
        &sources,
        &[
            // Identifiers of kinds of objects, and the containers around the objects.
            "@Type",
            "@Method",
            "@Guid",
            "@xml:space",
            "List2@Name",
            "Timestamp",
            "Timestamp/",
            // Containers and numbers of program lines.
            "Array@Name",
            "Id",
            "Id@Name",
        ],
    );
}
