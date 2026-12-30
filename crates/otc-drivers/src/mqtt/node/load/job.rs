//! What the board is told to load: the text of the job and its signature.

use base64::{Engine, prelude::BASE64_STANDARD};
use otc_core::{DriverError, DriverResult};
use serde::{Deserialize, Serialize};

use super::super::super::{permit::is_node_name, text::is_visible};

/// One program for one board. Its fields are written in the order of the contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    /// Name of the board.
    pub device: String,
    /// As the board writes it in `status`. A spare board may have the same name.
    pub mac: String,
    pub chip: String,
    pub project: String,
    pub version: String,
    /// What the board reports as its program once this one runs: the SHA-256 of the ELF
    /// file, or of the program file on an ESP8266.
    pub elf: String,
    /// Of the file behind `url`, like `sha256`.
    pub size: u64,
    pub sha256: String,
    pub url: String,
    /// Seconds since 1970. The restart has to be ordered before.
    pub until: u64,
    /// Higher than in every job before for this board.
    pub n: u64,
}

impl Job {
    pub(super) fn check(&self) -> DriverResult<()> {
        let word = |s: &str| {
            (1..=16).contains(&s.len())
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        };
        // Fields of 32 bytes in the program file.
        let label = |s: &str| s.len() <= 96 && s.chars().all(is_visible);
        let url = |s: &str| {
            s.len() <= 256
                && s.strip_prefix("https://").is_some_and(|rest| {
                    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_graphic())
                })
        };
        let wrong = [
            (is_node_name(&self.device), "device"),
            (is_mac(&self.mac), "mac"),
            (word(&self.chip), "chip"),
            (label(&self.project), "project"),
            (label(&self.version), "version"),
            (is_sha256(&self.elf), "elf"),
            (self.size > 0, "size"),
            (is_sha256(&self.sha256), "sha256"),
            (url(&self.url), "url"),
            (self.until > 0, "until"),
            // Larger numbers do not survive every JSON reader.
            ((1..1 << 53).contains(&self.n), "n"),
        ]
        .into_iter()
        .find(|(right, _)| !right);
        match wrong {
            None => Ok(()),
            Some((_, field)) => Err(DriverError::Precondition(format!(
                "the job to load a program is not valid: {field}"
            ))),
        }
    }
}

/// Six pairs of hexadecimal digits with colons between them.
pub fn is_mac(mac: &str) -> bool {
    mac.len() == 17
        && mac.bytes().enumerate().all(|(n, b)| match n % 3 {
            2 => b == b':',
            _ => b.is_ascii_hexdigit(),
        })
}

/// 64 lower-case digits; a build without the value leaves zeros.
pub(super) fn is_sha256(hex: &str) -> bool {
    hex.len() == 64
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && hex.bytes().any(|b| b != b'0')
}

/// Whether these bytes look like an ECDSA P-256 signature in DER form.
pub(super) fn is_signature(der: &[u8]) -> bool {
    (8..=72).contains(&der.len()) && der[0] == 0x30 && usize::from(der[1]) == der.len() - 2
}

/// A signed job with the two words that belong to it. What was signed can no longer be changed.
#[derive(Debug, Clone)]
pub struct Order {
    job: Job,
    text: String,
    sig: String,
    restart: String,
    confirm: String,
}

impl Order {
    /// `sign` gets the bytes of a text and returns their ECDSA P-256 signature with SHA-256 in
    /// DER form. So the key stays where it is. It is asked for all three commands at once: a
    /// key that fails after the restart would cost the board its new program.
    pub fn sign(
        job: Job,
        mut sign: impl FnMut(&[u8]) -> DriverResult<Vec<u8>>,
    ) -> DriverResult<Self> {
        job.check()?;
        let text = serde_json::to_string(&job)
            .map_err(|_| DriverError::Precondition("the job cannot be written".into()))?;
        let mut sign = |text: &str| {
            let der = sign(text.as_bytes())?;
            if !is_signature(&der) {
                return Err(DriverError::Precondition(
                    "the job was not signed with ECDSA P-256 in DER form".into(),
                ));
            }
            Ok(BASE64_STANDARD.encode(der))
        };
        // The board builds these texts itself. No JSON begins like them.
        let of = format!("{} {} {}", job.device, job.mac.to_ascii_lowercase(), job.n);
        Ok(Self {
            sig: sign(&text)?,
            restart: sign(&format!("otc1 restart {of}"))?,
            confirm: sign(&format!("otc1 confirm {of} {}", job.elf))?,
            text,
            job,
        })
    }

    pub fn job(&self) -> &Job {
        &self.job
    }

    /// The signed text and its signature in base64.
    pub(super) fn parts(&self) -> (&str, &str) {
        (&self.text, &self.sig)
    }

    pub(super) fn restart_sig(&self) -> &str {
        &self.restart
    }

    pub(super) fn confirm_sig(&self) -> &str {
        &self.confirm
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn job(device: &str) -> Job {
        Job {
            device: device.into(),
            mac: "34:85:18:00:11:22".into(),
            chip: "esp32s3".into(),
            project: "dolum-olcum".into(),
            version: "1.5.0".into(),
            elf: "4e".repeat(32),
            size: 1_048_576,
            sha256: "5d".repeat(32),
            url: "https://10.0.1.5:8443/iot/v1/files/x7Kq".into(),
            until: 1_798_600_000,
            n: 42,
        }
    }

    pub fn der() -> Vec<u8> {
        [&[0x30, 6, 2, 1, 1, 2, 1, 1][..]].concat()
    }

    #[test]
    fn exactly_the_texts_of_the_contract_are_signed() {
        let mut signed = Vec::new();
        let mut job = job("dolum-1");
        job.mac = "5C:cf:7F:00:33:44".into();
        let order = Order::sign(job, |bytes| {
            signed.push(String::from_utf8(bytes.to_vec()).unwrap());
            Ok(der())
        })
        .unwrap();
        let text = format!(
            r#"{{"device":"dolum-1","mac":"5C:cf:7F:00:33:44","chip":"esp32s3","project":"dolum-olcum","version":"1.5.0","elf":"{}","size":1048576,"sha256":"{}","url":"https://10.0.1.5:8443/iot/v1/files/x7Kq","until":1798600000,"n":42}}"#,
            "4e".repeat(32),
            "5d".repeat(32)
        );
        let confirm = "4e".repeat(32);
        let confirm = format!("otc1 confirm dolum-1 5c:cf:7f:00:33:44 42 {confirm}");
        let restart = "otc1 restart dolum-1 5c:cf:7f:00:33:44 42";
        assert_eq!(signed, [&*text, restart, &confirm]);
        assert_eq!(order.parts(), (&*text, "MAYCAQECAQE="));
    }

    #[test]
    fn a_doubtful_job_is_not_even_signed() {
        let wrong: [fn(&mut Job); 17] = [
            |j| j.device = "+".into(),
            |j| j.device = "a/b".into(),
            |j| j.mac = String::new(),
            |j| j.mac = "34:85:18:00:11:2".into(),
            |j| j.mac = "34-85-18-00-11-22".into(),
            |j| j.chip = String::new(),
            |j| j.chip = "ESP32 S3".into(),
            |j| j.version = "1\n2".into(),
            |j| j.elf = "0".repeat(64),
            |j| j.elf = "4E".repeat(32),
            |j| j.sha256 = "5d".into(),
            |j| j.size = 0,
            |j| j.url = "http://10.0.1.5/x".into(),
            |j| j.url = "https://10.0.1.5/x y".into(),
            |j| j.until = 0,
            |j| j.n = 0,
            |j| j.n = 1 << 53,
        ];
        for change in wrong {
            let mut job = job("dolum-1");
            change(&mut job);
            let order = Order::sign(job.clone(), |_| panic!("signed {job:?}"));
            assert!(matches!(order, Err(DriverError::Precondition(_))));
        }
    }

    #[test]
    fn a_mac_address_has_one_form() {
        assert!(is_mac("34:85:18:00:11:22") && is_mac("5C:cf:7F:00:33:44"));
        for other in [
            "",
            "S C-X4U421302009",
            "34:85:18:00:11",
            "34:85:18:00:11:2x",
            "34:85:18:00:11:22:",
            "348:5:18:00:11:22",
        ] {
            assert!(!is_mac(other), "{other}");
        }
    }

    #[test]
    fn a_refused_or_strange_signature_ends_it() {
        let refused = Order::sign(job("a"), |_| Err(DriverError::Protected("vault".into())));
        assert_eq!(
            refused.map(drop),
            Err(DriverError::Protected("vault".into()))
        );
        for der in [vec![], vec![0x30, 9, 1], vec![7; 64], vec![0x30; 200]] {
            assert!(Order::sign(job("a"), |_| Ok(der.clone())).is_err());
        }
        // The key must be good for the words that come later, too.
        for good in 1..3 {
            let mut asked = 0;
            let order = Order::sign(job("a"), |_| {
                asked += 1;
                Ok(if asked > good { vec![] } else { der() })
            });
            assert!(order.is_err());
        }
    }
}
