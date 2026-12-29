//! Reads what `pinctrl get` and `gpioinfo` print. Both forms are taken from the source
//! of the programs (raspberrypi/utils, libgpiod); any other form is an error, because a
//! guess could show the level of a wrong pin.
//!
//! ```text
//! 17: op dh pn | hi // GPIO17 = output
//!  2: a3    pu | hi // GPIO2 = SDA1
//! ```

use std::collections::{BTreeMap, BTreeSet};

use otc_core::{Direction, DriverError, DriverResult, IoPoint, IoRange};

use super::text::clean;

const MAX_LINES: usize = 1000;
/// The program numbers the pins of each further chip from the next hundred on.
const PER_CHIP: u16 = 100;
/// Pins 0 to 27 lead to the header on every board.
const HEADER_PINS: u16 = 28;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    number: u16,
    setting: String,
    level: Option<bool>,
    /// Name in the device tree, when it differs from the one of the chip.
    label: String,
    name: String,
    function: String,
}

fn unknown(line: &str) -> DriverError {
    DriverError::protocol(format!(
        "pinctrl answers in an unknown form: '{}'",
        clean(line, 80)
    ))
}

fn parse_line(line: &str) -> Option<Line> {
    let (left, right) = line.trim_end().split_once(" // ")?;
    let (number, rest) = left.split_once(": ")?;
    let (setting, level) = rest.split_once(" | ")?;
    let number = number.trim_start();
    if number.is_empty() || number.len() > 3 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let words: Vec<&str> = setting.split_whitespace().collect();
    let (setting, pull) = match words[..] {
        ["op", "dl" | "dh" | "--", pull] => ("op", pull),
        [setting @ ("ip" | "no" | "gp"), pull] => (setting, pull),
        [setting, pull]
            if setting.len() == 2
                && setting.starts_with('a')
                && setting.ends_with(|c: char| c.is_ascii_digit()) =>
        {
            (setting, pull)
        }
        _ => return None,
    };
    if !matches!(pull, "pn" | "pd" | "pu" | "--") {
        return None;
    }
    let level = match level {
        "hi" => Some(true),
        "lo" => Some(false),
        "--" => None,
        _ => return None,
    };
    let (names, function) = right.split_once(" = ")?;
    let (label, name) = names.rsplit_once('/').unwrap_or(("", names));
    if name.is_empty() || function.trim().is_empty() || function.contains(" = ") {
        return None;
    }
    Some(Line {
        number: number.parse().ok()?,
        setting: setting.into(),
        level,
        label: clean(label, 60),
        name: name.into(),
        function: clean(function, 60),
    })
}

/// The pins of the header chip, in order. Other chips of a Pi 5 have pins called
/// `GPIO17` as well, so the right one has to prove itself.
pub fn parse(answer: &str) -> DriverResult<Vec<IoPoint>> {
    let mut chips: BTreeMap<u16, Vec<Line>> = BTreeMap::new();
    let mut last = None;
    for text in answer.lines().filter(|l| !l.trim().is_empty()) {
        let line = parse_line(text).ok_or_else(|| unknown(text))?;
        if last.is_some_and(|n| line.number <= n) || line.number as usize >= MAX_LINES {
            return Err(unknown(text));
        }
        last = Some(line.number);
        chips.entry(line.number / PER_CHIP).or_default().push(line);
    }
    let header = match chips.len() {
        0 => return Err(DriverError::protocol("pinctrl named no pins")),
        // Alone as well it has to look like the header: a Pi 5 whose second chip did not
        // start names only the pins of its processor.
        1 => chips.pop_first().filter(|(_, lines)| may_be_header(lines)),
        _ => {
            chips.retain(|_, lines| is_header(lines));
            match chips.len() {
                1 => chips.pop_first(),
                _ => None,
            }
        }
    };
    let (chip, lines) = header
        .ok_or_else(|| DriverError::protocol("no chip that pinctrl names is clearly the header"))?;
    let mut points = Vec::new();
    for line in lines {
        let pin = line.number - chip * PER_CHIP;
        if line.name != format!("GPIO{pin}") {
            return Err(DriverError::protocol(format!(
                "pinctrl calls pin {pin} '{}'",
                clean(&line.name, 40)
            )));
        }
        points.push(point(line));
    }
    let complete = (0..HEADER_PINS).all(|n| {
        let address = format!("GPIO{n}");
        points.iter().any(|p| p.address == address)
    });
    match complete {
        true => Ok(points),
        false => Err(DriverError::protocol(
            "pinctrl does not name all pins of the header",
        )),
    }
}

/// The first two pins of the header read the memory of an add-on board and are called
/// `ID_SD` and `ID_SC` in the device tree of every board that has more than one chip.
fn is_header(lines: &[Line]) -> bool {
    lines.len() >= 2
        && lines[0].number.is_multiple_of(PER_CHIP)
        && lines[1].number % PER_CHIP == 1
        && lines[0].label.starts_with("ID_SD")
        && lines[1].label.starts_with("ID_SC")
}

/// The same for the older boards with one chip, which may have no names or older ones.
fn may_be_header(lines: &[Line]) -> bool {
    let fits = |line: &Line, names: [&str; 2]| {
        line.label.is_empty() || names.iter().any(|n| line.label.starts_with(n))
    };
    lines.len() >= 2 && fits(&lines[0], ["ID_SD", "SDA0"]) && fits(&lines[1], ["ID_SC", "SCL0"])
}

fn point(line: Line) -> IoPoint {
    let direction = match line.setting.as_str() {
        "ip" => Direction::Input,
        "op" => Direction::Output,
        _ => Direction::Other,
    };
    let mut point = match (direction, line.level) {
        (Direction::Input | Direction::Output, Some(on)) => {
            IoPoint::digital(line.name, direction, on)
        }
        // Older versions print "lo" for a pin whose input stage is off, so a level next
        // to any other function means nothing.
        _ => IoPoint::silent(line.name, direction, &line.function),
    };
    point.label = line.label;
    point
}

/// Program or driver that holds each header pin, by its number. Empty when the answer
/// is unclear: the levels do not depend on it.
pub fn holders(answer: &str) -> BTreeMap<u16, String> {
    let mut chips: Vec<BTreeMap<u16, (String, Option<String>)>> = Vec::new();
    for line in answer.lines().take(MAX_LINES) {
        if line.starts_with("gpiochip") {
            chips.push(BTreeMap::new());
            continue;
        }
        if let (Some(chip), Some((number, name, holder))) = (chips.last_mut(), info_line(line)) {
            chip.insert(number, (name, holder));
        }
    }
    let named = |chip: &BTreeMap<u16, (String, Option<String>)>, n: u16, start: &[&str]| {
        chip.get(&n)
            .is_some_and(|(name, _)| start.iter().any(|s| name.starts_with(s)))
    };
    // The number of the chip differs between kernels, the names of its lines do not.
    chips.retain(|c| {
        named(c, 0, &["ID_SD", "SDA0", "GPIO0"])
            && named(c, 1, &["ID_SC", "SCL0", "GPIO1"])
            && (2..HEADER_PINS).all(|n| c.contains_key(&n))
    });
    if chips.len() > 1 {
        chips.retain(|c| named(c, 0, &["ID_SD"]));
    }
    match <[_; 1]>::try_from(chips) {
        Ok([chip]) => chip
            .into_iter()
            .filter_map(|(n, (_, holder))| Some((n, holder?)))
            .collect(),
        Err(_) => BTreeMap::new(),
    }
}

/// `line   7:  "GPIO7"  "spi0 CS1"  output  active-low [used]` in version 1 and
/// `line   7:  "GPIO7"  output active-low consumer="spi0 CS1"` in version 2.
fn info_line(line: &str) -> Option<(u16, String, Option<String>)> {
    let (number, rest) = line.trim_start().strip_prefix("line")?.split_once(':')?;
    let number = number.trim().parse().ok()?;
    let (name, rest) = word(rest)?;
    let holder = match rest.find(" consumer=") {
        Some(at) => Some(word(&rest[at + " consumer=".len()..])?.0),
        None => match word(rest)?.0.as_str() {
            "unused" | "input" | "output" => None,
            holder => Some(holder.to_owned()),
        },
    };
    Some((number, name, holder.map(|h| clean(&h, 60))))
}

/// The next word, which may stand in quotes, and what follows it.
fn word(text: &str) -> Option<(String, &str)> {
    let text = text.trim_start();
    let (word, rest) = match text.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"')?,
        None => text.split_at(text.find(char::is_whitespace).unwrap_or(text.len())),
    };
    (!word.is_empty()).then(|| (word.to_owned(), rest))
}

/// Keeps what was asked for; without ranges that is everything.
pub fn choose(points: Vec<IoPoint>, ranges: &[IoRange]) -> DriverResult<Vec<IoPoint>> {
    if ranges.is_empty() {
        return Ok(points);
    }
    IoRange::check(ranges)?;
    let mut wanted = BTreeSet::new();
    for range in ranges {
        let (letters, number) = range.split()?;
        let start: u16 = number.trim().parse().map_err(|_| range.invalid())?;
        let end = start
            .checked_add(range.count)
            .ok_or_else(|| range.invalid())?;
        if letters != "GPIO" {
            return Err(range.invalid());
        }
        wanted.extend((start..end).map(|n| format!("GPIO{n}")));
    }
    let chosen: Vec<IoPoint> = points
        .into_iter()
        .filter(|p| wanted.contains(&p.address))
        .collect();
    match chosen.len() == wanted.len() {
        true => Ok(chosen),
        false => Err(DriverError::Unsupported(
            "a pin that this computer does not have".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All header pins as inputs, with some lines replaced.
    fn answer(base: u16, changed: &[(u16, &str)]) -> String {
        let line = |n: u16| {
            let own = changed.iter().find(|(c, _)| *c == n);
            let rest = own.map_or(format!("ip    pd | lo // GPIO{n} = input"), |(_, t)| {
                t.to_string()
            });
            format!("{:2}: {rest}\n", base + n)
        };
        (0..28).map(line).collect()
    }

    fn at<'a>(points: &'a [IoPoint], address: &str) -> &'a IoPoint {
        points.iter().find(|p| p.address == address).unwrap()
    }

    #[test]
    fn forms_of_all_generations() {
        let text = answer(
            0,
            &[
                (0, "ip    pu | hi // ID_SDA/GPIO0 = input"),
                (2, "a3    pu | hi // GPIO2 = SDA1"),
                (4, "op dh pn | hi // GPIO4 = output"),
                (5, "op -- pd | lo // GPIO5 = output"),
                (6, "op -- -- | hi // GPIO6 = output"),
                (7, "no    pu | -- // GPIO7 = none"),
                (8, "ip    -- | -- // GPIO8 = input"),
                (14, "a4    pn | lo // GPIO14 = TXD0"),
            ],
        );
        let points = parse(&text).unwrap();
        assert_eq!(points.len(), 28);
        assert_eq!(at(&points, "GPIO0").label, "ID_SDA");
        assert_eq!(at(&points, "GPIO0").value, Some(1.0));
        for (address, value) in [("GPIO4", 1.0), ("GPIO5", 0.0), ("GPIO6", 1.0)] {
            assert_eq!(at(&points, address).value, Some(value));
            assert_eq!(at(&points, address).direction, Direction::Output);
        }
        for (address, function) in [("GPIO2", "SDA1"), ("GPIO7", "none"), ("GPIO14", "TXD0")] {
            let point = at(&points, address);
            assert_eq!((point.value, point.direction), (None, Direction::Other));
            assert_eq!(point.function, function);
        }
        assert_eq!(at(&points, "GPIO8").value, None);
        assert_eq!(at(&points, "GPIO8").direction, Direction::Input);
    }

    #[test]
    fn other_forms_are_errors_and_never_a_pin() {
        let good = answer(0, &[]);
        assert!(parse(&good).is_ok());
        for bad in [
            "",
            "Must be root\n",
            "GPIO 17: level=1 func=OUTPUT pull=NONE\n",
            &good[..good.len() / 2],
            &good.replace(" 5: ip", " 4: ip"),
            &good.replace(" 5: ip", " 5: zz"),
            &good.replace("GPIO5 =", "GPIO6 ="),
            &good.replace("GPIO5 = input", "(null) = input"),
            &good.replacen("lo //", "l //", 1),
            &good.replacen("ip    pd", "ip dh pd", 1),
            &good.replacen("ip    pd", "op    pd", 1),
            &good.replacen("pd |", "p? |", 1),
            &good.replacen(" 5: ", " 5 : ", 1),
        ] {
            assert!(parse(bad).is_err(), "{}", &bad[..bad.len().min(60)]);
        }
    }

    #[test]
    fn the_header_is_found_among_other_chips() {
        let id = [
            (0, "ip    pu | hi // ID_SDA/GPIO0 = input"),
            (1, "ip    pu | hi // ID_SCL/GPIO1 = input"),
        ];
        let header = answer(0, &id);
        let other = answer(100, &[(17, "op -- pd | hi // GPIO17 = output")]);
        let points = parse(&format!("{header}{other}")).unwrap();
        assert_eq!(points.len(), 28);
        assert_eq!(at(&points, "GPIO17").value, Some(0.0));
        // Alone, only the chip of the header counts.
        assert!(parse(&header).is_ok());
        let old = [
            (0, "ip    pu | hi // SDA0/GPIO0 = input"),
            (1, "ip    pu | hi // SCL0/GPIO1 = input"),
        ];
        assert!(parse(&answer(0, &old)).is_ok());
        let processor = [(1, "ip    pn | hi // 2712_BOOT_CS_N/GPIO1 = input")];
        assert!(parse(&answer(0, &processor)).is_err());
        // None or two that could be it: no guess.
        assert!(parse(&format!("{}{other}", answer(0, &[]))).is_err());
        assert!(parse(&format!("{header}{}", answer(100, &id))).is_err());
    }

    #[test]
    fn holders_come_from_the_header_chip() {
        let chip = |line: &dyn Fn(u16) -> String| -> String { (0..28).map(line).collect() };
        let first = |n: u16| match n {
            0 => "\tline   0:     \"ID_SDA\"       unused   input  active-high \n".into(),
            1 => "\tline   1:     \"ID_SCL\"       unused   input  active-high \n".into(),
            7 => "\tline   7:      \"GPIO7\"   \"spi0 CS1\"  output   active-low [used]\n".into(),
            8 => "\tline   8:      \"GPIO8\"       kernel   input  active-high [used]\n".into(),
            n => format!("\tline {n:3}:     \"GPIO{n}\"       unused   input  active-high \n"),
        };
        let second = |n: u16| match n {
            0 => "\tline   0:\t\"ID_SDA\"        \tinput\n".into(),
            1 => "\tline   1:\t\"ID_SCL\"        \tinput\n".into(),
            7 => {
                "\tline   7:\t\"GPIO7\"         \toutput active-low consumer=\"spi0 CS1\"\n".into()
            }
            8 => "\tline   8:\t\"GPIO8\"         \tinput consumer=\"kernel\"\n".into(),
            n => format!("\tline {n:3}:\t\"GPIO{n}\"         \tinput\n"),
        };
        let other =
            "gpiochip1 - 4 lines:\n\tline   0:\tunnamed           \toutput consumer=\"fan\"\n";
        let expected = BTreeMap::from([(7, "spi0 CS1".to_string()), (8, "kernel".to_string())]);
        let v1 = format!("{other}gpiochip4 - 54 lines:\n{}", chip(&first));
        let v2 = format!("gpiochip0 - 54 lines:\n{}{other}", chip(&second));
        assert_eq!(holders(&v1), expected);
        assert_eq!(holders(&v2), expected);
        assert!(holders(&format!("{v1}{v2}")).is_empty());
        assert!(holders("nonsense\n\tline x: \"\n").is_empty());
    }

    #[test]
    fn ranges_name_pins_as_the_library_does() {
        let points = || parse(&answer(0, &[])).unwrap();
        let of = |start: &str, count| choose(points(), &[IoRange::new(start, count)]);
        let names = |r: DriverResult<Vec<IoPoint>>| -> Vec<String> {
            r.unwrap().into_iter().map(|p| p.address).collect()
        };
        assert_eq!(names(of("GPIO17", 2)), ["GPIO17", "GPIO18"]);
        assert_eq!(choose(points(), &[]).unwrap().len(), 28);
        assert!(matches!(of("I0", 1), Err(DriverError::Precondition(_))));
        assert!(matches!(
            of("GPIO1.1", 1),
            Err(DriverError::Precondition(_))
        ));
        assert!(matches!(
            of("GPIO65535", 9),
            Err(DriverError::Precondition(_))
        ));
        assert!(matches!(of("GPIO27", 2), Err(DriverError::Unsupported(_))));
    }
}
