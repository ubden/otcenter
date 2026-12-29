//! Sign-in of the second generation and later: digest with SHA-256 (RFC 7616). The password
//! itself never leaves.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
};

use otc_core::{DriverError, DriverResult, sha256_hex};

/// The name is fixed for these devices.
pub const USER: &str = "admin";
const LONGEST: usize = 1024;

/// What the device wants to have mixed with the password.
#[derive(Debug, PartialEq, Eq)]
pub struct Challenge {
    realm: String,
    nonce: String,
}

impl Challenge {
    pub fn parse(header: &str) -> DriverResult<Self> {
        let unknown = || {
            DriverError::Unsupported("the device wants a kind of sign-in that is not known".into())
        };
        let rest = header
            .get(..7)
            .filter(|w| w.eq_ignore_ascii_case("digest "));
        if rest.is_none() || header.len() > LONGEST {
            return Err(unknown());
        }
        let fields = fields(&header[7..]).ok_or_else(unknown)?;
        let of = |key: &str| {
            let found = fields.iter().find(|(k, _)| k.eq_ignore_ascii_case(key));
            found.map_or("", |(_, v)| v.as_str())
        };
        // The older MD5 would give the password away more easily.
        let is_sha = of("algorithm").eq_ignore_ascii_case("SHA-256");
        let is_plain = of("qop").split(',').any(|q| q.trim() == "auth");
        let (realm, nonce) = (of("realm"), of("nonce"));
        if !is_sha || !is_plain || realm.is_empty() || nonce.is_empty() {
            return Err(unknown());
        }
        Ok(Self {
            realm: realm.into(),
            nonce: nonce.into(),
        })
    }

    /// The header for one request. Older firmware takes a nonce only once, so the count is
    /// always one.
    pub fn answer(&self, password: &str, method: &str, path: &str) -> String {
        self.answer_with(password, method, path, &random())
    }

    fn answer_with(&self, password: &str, method: &str, path: &str, cnonce: &str) -> String {
        const COUNT: &str = "00000001";
        let Self { realm, nonce } = self;
        let hash = |text: String| sha256_hex(text.as_bytes());
        let who = hash(format!("{USER}:{realm}:{password}"));
        let what = hash(format!("{method}:{path}"));
        let response = hash(format!("{who}:{nonce}:{COUNT}:{cnonce}:auth:{what}"));
        format!(
            "Digest username=\"{USER}\", realm=\"{realm}\", nonce=\"{nonce}\", uri=\"{path}\", \
             algorithm=SHA-256, response=\"{response}\", qop=auth, nc={COUNT}, cnonce=\"{cnonce}\""
        )
    }
}

/// The answer came too late for its challenge; the password may well be right.
pub fn is_stale(header: &str) -> bool {
    let header = header.get(..LONGEST).unwrap_or(header).to_ascii_lowercase();
    header.contains("stale=true") || header.contains("stale=\"true\"")
}

/// `a="b", c=d`. Nothing that could break out of our own answer is taken.
fn fields(mut text: &str) -> Option<Vec<(&str, String)>> {
    let mut found = Vec::new();
    loop {
        text = text.trim_start_matches([' ', ',']);
        if text.is_empty() {
            return Some(found);
        }
        let (key, rest) = text.split_once('=')?;
        let (value, rest) = match rest.strip_prefix('"') {
            Some(rest) => rest.split_once('"')?,
            None => rest.split_at(rest.find(',').unwrap_or(rest.len())),
        };
        let fits = |c: char| c.is_ascii_graphic() && c != '\\' || c == ' ';
        if !value.chars().all(fits) {
            return None;
        }
        found.push((key.trim(), value.trim().to_owned()));
        text = rest;
    }
}

/// Only has to be new each time; the hasher of the standard library is seeded at random.
fn random() -> String {
    let part = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", part(), part())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected value was worked out by hand with `sha256sum`.
    #[test]
    fn the_answer_follows_the_standard() {
        let challenge = Challenge::parse(
            r#"Digest qop="auth", realm="shellyplus1-aabbcc", nonce="65f1a2b3", algorithm=SHA-256"#,
        )
        .unwrap();
        let header = challenge.answer_with("gizli", "POST", "/rpc", "0a4f113b");
        assert!(
            header.contains(
                "response=\"83050aea572780a0723053a72626d3f9c3f1697abb32749a3d09f1012e69b32f\""
            ),
            "{header}"
        );
    }

    #[test]
    fn unknown_and_broken_challenges_are_refused() {
        let good = r#"Digest qop="auth", realm="r", nonce="n", algorithm=SHA-256"#;
        assert!(Challenge::parse(good).is_ok());
        for bad in [
            "",
            "Digest",
            "Digést realm",
            "Basic realm=\"r\"",
            r#"Digest qop="auth", realm="r", nonce="n""#,
            r#"Digest qop="auth", realm="r", nonce="n", algorithm=MD5"#,
            r#"Digest qop="auth-int", realm="r", nonce="n", algorithm=SHA-256"#,
            r#"Digest qop="auth", realm="r", algorithm=SHA-256"#,
            r#"Digest qop="auth", realm="r, nonce="n", algorithm=SHA-256"#,
            r#"Digest qop="auth", realm="r\", nonce="n", algorithm=SHA-256"#,
            &format!("{good}, x=\"{}\"", "y".repeat(2000)),
        ] {
            assert!(Challenge::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn no_two_answers_are_equal() {
        assert_ne!(random(), random());
    }
}
