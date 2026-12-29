//! Which computer this is and what runs on it.

use std::collections::BTreeMap;

use otc_core::Identity;

use super::text::clean;

const MAX_LINES: usize = 20_000;

/// Lines of several files as `grep -H` prints them: `path:line`.
pub struct Files<'a>(BTreeMap<&'a str, Vec<&'a str>>);

impl<'a> Files<'a> {
    pub fn of(answer: &'a str) -> Self {
        let mut files: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for line in answer.lines().take(MAX_LINES) {
            if let Some((path, text)) = line.split_once(':')
                && path.starts_with('/')
            {
                files.entry(path).or_default().push(text);
            }
        }
        Self(files)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn lines(&self, path: &str) -> &[&'a str] {
        self.0.get(path).map_or(&[], Vec::as_slice)
    }

    /// The first line. Values of the device tree end with a NUL.
    pub fn first(&self, path: &str) -> Option<&'a str> {
        let line = self.lines(path).first()?;
        let line = line.trim_matches(|c: char| c == '\0' || c.is_whitespace());
        (!line.is_empty()).then_some(line)
    }

    fn shown(&self, path: &str) -> Option<String> {
        Some(clean(self.first(path)?, 80)).filter(|t| !t.is_empty())
    }
}

/// Model from the device tree when this is a board of the Raspberry Pi family.
pub fn pi_model<'a>(files: &Files<'a>) -> Option<&'a str> {
    files
        .first("/proc/device-tree/model")
        .filter(|m| m.starts_with("Raspberry Pi"))
}

/// Boards whose supply is measured by their power chip.
pub fn measures_supply(model: &str) -> bool {
    model.strip_prefix("Raspberry Pi ").is_some_and(|kind| {
        ["5 ", "500", "Compute Module 5"]
            .iter()
            .any(|m| kind.starts_with(m))
    })
}

pub fn identity(files: &Files, limited: bool) -> Identity {
    let mut id = Identity::default();
    match files.shown("/proc/device-tree/model") {
        Some(model) => {
            // "Raspberry Pi 4 Model B Rev 1.4"
            let (model, revision) = match model.rsplit_once(" Rev ") {
                Some((model, revision)) => (model.to_owned(), Some(format!("Rev {revision}"))),
                None => (model, None),
            };
            id.vendor = pi_model(files).map(|_| "Raspberry Pi".into());
            id.model = Some(model);
            id.hardware = revision;
        }
        None => {
            let dmi = |name: &str| {
                files
                    .shown(&format!("/sys/class/dmi/id/{name}"))
                    .filter(|t| !is_filler(t))
            };
            id.vendor = dmi("sys_vendor");
            id.model = dmi("product_name");
            id.hardware = dmi("product_version");
        }
    }
    id.serial = files.shown("/proc/device-tree/serial-number");
    id.name = files.shown("/etc/hostname");
    id.firmware = release(files, "PRETTY_NAME");
    let mut extra = |key: &str, value: Option<String>| {
        id.extra.extend(value.map(|v| (key.to_owned(), v)));
    };
    extra("kernel", files.shown("/proc/sys/kernel/osrelease"));
    extra("image", files.shown("/etc/rpi-issue"));
    extra("access", limited.then(|| "otcenter-read 1".into()));
    id
}

/// A value of `/etc/os-release`, which has the form of shell variables.
fn release(files: &Files, key: &str) -> Option<String> {
    files.lines("/etc/os-release").iter().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix('=')?;
        let value = clean(value.trim().trim_matches(['"', '\'']), 80);
        (!value.is_empty()).then_some(value)
    })
}

/// What makers of main boards leave in the fields that nobody filled in.
fn is_filler(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    [
        "to be filled",
        "default string",
        "system manufacturer",
        "system product name",
        "system version",
        "not specified",
        "not applicable",
        "o.e.m",
        "none",
    ]
    .iter()
    .any(|filler| text.contains(filler))
        || text.chars().all(|c| !c.is_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pi_and_a_pc() {
        let pi = "/etc/os-release:PRETTY_NAME=\"Debian GNU/Linux 12 (bookworm)\"\n\
            /etc/hostname:press-3\n\
            /proc/device-tree/model:Raspberry Pi 4 Model B Rev 1.4\0\n\
            /proc/device-tree/serial-number:10000000a1b2c3d4\0\n\
            /proc/sys/kernel/osrelease:6.6.51+rpt-rpi-v8\n";
        let id = identity(&Files::of(pi), false);
        assert_eq!(id.vendor.as_deref(), Some("Raspberry Pi"));
        assert_eq!(id.model.as_deref(), Some("Raspberry Pi 4 Model B"));
        assert_eq!(id.hardware.as_deref(), Some("Rev 1.4"));
        assert_eq!(id.serial.as_deref(), Some("10000000a1b2c3d4"));
        assert_eq!(id.name.as_deref(), Some("press-3"));
        assert_eq!(
            id.firmware.as_deref(),
            Some("Debian GNU/Linux 12 (bookworm)")
        );
        assert_eq!(id.extra["kernel"], "6.6.51+rpt-rpi-v8");
        assert!(!id.extra.contains_key("access"));

        let pc = "/sys/class/dmi/id/sys_vendor:Example Inc.\n\
            /sys/class/dmi/id/product_name:Box 7\n\
            /sys/class/dmi/id/product_version:To Be Filled By O.E.M.\n";
        let id = identity(&Files::of(pc), true);
        assert_eq!(id.vendor.as_deref(), Some("Example Inc."));
        assert_eq!(id.model.as_deref(), Some("Box 7"));
        assert_eq!((id.hardware, id.serial, id.name), (None, None, None));
        assert_eq!(id.extra["access"], "otcenter-read 1");
    }

    #[test]
    fn only_the_newer_boards_measure_their_supply() {
        for (model, expected) in [
            ("Raspberry Pi 5 Model B Rev 1.0", true),
            ("Raspberry Pi 500 Rev 1.0", true),
            ("Raspberry Pi Compute Module 5 Rev 1.0", true),
            ("Raspberry Pi 4 Model B Rev 1.5", false),
            ("Raspberry Pi", false),
        ] {
            assert_eq!(measures_supply(model), expected, "{model}");
        }
    }
}
