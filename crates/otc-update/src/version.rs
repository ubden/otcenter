use std::{fmt, str::FromStr};

use crate::Refused;

/// Three numbers. The version of a release has nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version([u32; 3]);

impl Version {
    /// `v1.2.3` or `1.2.3`.
    pub fn of_tag(tag: &str) -> Option<Self> {
        tag.strip_prefix('v').unwrap_or(tag).parse().ok()
    }

    /// Name of the setup in a release.
    pub fn setup(&self) -> String {
        format!("OTCenter-{self}-setup.exe")
    }

    pub fn manifest(&self) -> String {
        format!("OTCenter-{self}.json")
    }

    pub fn signature(&self) -> String {
        format!("OTCenter-{self}.json.sig")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

impl FromStr for Version {
    type Err = Refused;

    fn from_str(text: &str) -> Result<Self, Refused> {
        // One version has one way to write it, because names of files are made of it.
        let number = |part: &str| {
            let is_plain =
                part.bytes().all(|b| b.is_ascii_digit()) && (part == "0" || !part.starts_with('0'));
            part.parse().ok().filter(|_| is_plain)
        };
        let parts: Option<Vec<u32>> = text.split('.').map(number).collect();
        let three = parts.and_then(|p| p.try_into().ok());
        three
            .map(Self)
            .ok_or_else(|| Refused::Content("the version is not three numbers".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_number() {
        let of = |text: &str| text.parse::<Version>().unwrap();
        assert!(of("0.10.0") > of("0.9.9"));
        assert!(of("1.0.0") > of("0.99.99"));
        assert!(of("0.1.1") > of("0.1.0"));
        assert_eq!(of("1.2.3").to_string(), "1.2.3");
    }

    #[test]
    fn a_version_has_one_way_to_write_it() {
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "v1.2.3",
            "1.2.03",
            "1.2.-3",
            "1.2.+3",
            "1.2.3-beta",
            " 1.2.3",
            "1.2.4294967296",
            "1..3",
            "１.2.3",
        ] {
            assert!(bad.parse::<Version>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_tag_may_begin_with_v() {
        let wanted = "1.2.3".parse().ok();
        assert_eq!(Version::of_tag("v1.2.3"), wanted);
        assert_eq!(Version::of_tag("1.2.3"), wanted);
        assert_eq!(Version::of_tag("vv1.2.3"), None);
        assert_eq!(Version::of_tag("latest"), None);
    }
}
