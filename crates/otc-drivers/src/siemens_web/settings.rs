//! Where the CPU is and which certificate it has to show.

use std::sync::{Arc, Mutex, PoisonError};

use otc_core::{
    DriverError, DriverResult, Endpoint, Function, OptionSpec, Text, UNATTENDED, sha256_hex,
};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};

pub const PORT: u16 = 443;
const PIN: &str = "tls_sha256";
const IN_RUN: &str = "backup_in_run";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Such as `https://10.0.0.7:443`. The Web API does not exist without encryption.
    pub base: String,
    /// SHA-256 of the certificate in lower case. Without it, this computer has to trust the
    /// authority that signed the certificate.
    pub pin: Option<String>,
}

/// Under which conditions a backup may be made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Terms {
    /// A person has allowed it while the machine runs.
    pub in_run: bool,
    /// Nobody waits for it, so nobody could start a CPU that the backup keeps in STOP.
    pub unattended: bool,
}

impl Terms {
    pub fn of(ep: &Endpoint) -> Self {
        let is_on = |key| ep.options.get(key).is_some_and(|v| v.trim() == "on");
        Self {
            in_run: is_on(IN_RUN),
            unattended: is_on(UNATTENDED),
        }
    }
}

impl Settings {
    pub fn of(ep: &Endpoint) -> DriverResult<Self> {
        let host = ep.host.trim().trim_matches(['[', ']']);
        let fits = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ':');
        if host.is_empty() || !host.chars().all(fits) {
            return wrong("the address of the CPU is missing or not valid");
        }
        let shown = match host.contains(':') {
            true => format!("[{host}]"),
            false => host.to_owned(),
        };
        let pin = ep.options.get(PIN).map_or("", |v| v.trim());
        Ok(Self {
            base: format!("https://{shown}:{}", ep.port.unwrap_or(PORT)),
            pin: match pin {
                "" => None,
                text => Some(fingerprint(text)?),
            },
        })
    }

    pub fn tls(&self) -> DriverResult<(ClientConfig, Refused)> {
        let unusable = |e: rustls::Error| DriverError::Io(e.to_string());
        let provider = provider();
        let refused = Refused::default();
        // A small Linux has no list of authorities, and with a fingerprint nobody asks for it.
        let trust = match &self.pin {
            Some(pin) => Trust::One(pin.clone()),
            None => {
                let known = rustls_platform_verifier::Verifier::new(provider.clone());
                Trust::Known(known.map_err(unusable)?)
            }
        };
        let doorman = Doorman {
            trust,
            provider: provider.clone(),
            refused: refused.clone(),
        };
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(unusable)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(doorman))
            .with_no_client_auth();
        Ok((config, refused))
    }
}

fn wrong<T>(text: &str) -> DriverResult<T> {
    Err(DriverError::Precondition(text.into()))
}

fn fingerprint(text: &str) -> DriverResult<String> {
    let hex: String = text.chars().filter(|c| !matches!(c, ':' | ' ')).collect();
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(hex.to_ascii_lowercase())
    } else {
        wrong("option tls_sha256: a SHA-256 fingerprint has 64 hexadecimal digits")
    }
}

pub fn option_specs() -> Vec<OptionSpec> {
    vec![OptionSpec {
        key: PIN.into(),
        label: Text::new("Sertifika parmak izi", "Certificate fingerprint"),
        help: Text::new(
            "CPU'nun web sunucusu sertifikasının SHA-256 değeri. Boş bırakırsanız bilgisayarın güvenmediği sertifika ilk denemede gösterilir ve TIA Portal'daki sertifikayla karşılaştırıp onaylamanız istenir.",
            "SHA-256 of the web server certificate of the CPU. If empty, the first attempt shows a certificate that this computer does not trust and asks you to compare it with the one in TIA Portal.",
        ),
        ..Default::default()
    },
    OptionSpec {
        key: IN_RUN.into(),
        label: Text::new("Makine çalışırken yedekle", "Back up while the machine runs"),
        default: "off".into(),
        help: Text::new(
            "Yalnızca S7-1500, V4.2'den itibaren. Açıkken günlük yedek CPU RUN'dayken alınır; CPU STOP'taysa takvim bekler. Siemens yedeğin çevrim süresine etkisini yazmıyor: ilk yedeği üretim dışında alın ve çevrim süresine bakın.",
            "Only S7-1500, from V4.2 on. When on, the daily backup is made while the CPU is in RUN; if it is in STOP, the schedule waits. Siemens does not say what the backup does to the cycle time: make the first one outside production and watch the cycle time.",
        ),
        ..Default::default()
    }
    .switch()
    .in_run(Function::Image)]
}

/// The certificate that was turned down last.
#[derive(Debug, Clone, Default)]
pub struct Refused(Arc<Mutex<Option<String>>>);

impl Refused {
    fn note(&self, sha256: String) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(sha256);
    }

    pub fn take(&self) -> Option<String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// The provider that needs no C tool chain. rustls marks it as deprecated because it lacks
/// post-quantum algorithms.
#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// Lets in the one certificate a person entered or, without one, those this computer
/// trusts. A CPU normally signs its own, so the first contact ends here.
#[derive(Debug)]
enum Trust {
    One(String),
    Known(rustls_platform_verifier::Verifier),
}

#[derive(Debug)]
struct Doorman {
    trust: Trust,
    provider: Arc<CryptoProvider>,
    refused: Refused,
}

impl ServerCertVerifier for Doorman {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        others: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let sha256 = sha256_hex(cert);
        let verdict = match &self.trust {
            Trust::Known(known) => known.verify_server_cert(cert, others, name, ocsp, now),
            Trust::One(pin) if *pin == sha256 => Ok(ServerCertVerified::assertion()),
            Trust::One(_) => Err(CertificateError::ApplicationVerificationFailure.into()),
        };
        if verdict.is_err() {
            self.refused.note(sha256);
        }
        verdict
    }

    // The signature proves that the CPU also holds the private key of the certificate.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(host: &str, pin: &str) -> DriverResult<Settings> {
        Settings::of(&Endpoint::new(host).with_option(PIN, pin))
    }

    #[test]
    fn there_is_no_address_without_encryption() {
        let base = |host| with(host, "").unwrap().base;
        assert_eq!(base("10.0.0.7"), "https://10.0.0.7:443");
        assert_eq!(base("fe80::1"), "https://[fe80::1]:443");
        for host in ["", "a/b", "user:p@host", "host?x", "a b", "h#x"] {
            assert!(with(host, "").is_err(), "{host}");
        }
    }

    #[test]
    fn a_fingerprint_is_read_as_programs_show_it() {
        let shown = "AB:".repeat(31) + "AB";
        let pin = with("cpu", &shown).unwrap().pin;
        assert_eq!(pin, Some("ab".repeat(32)));
        for wrong in ["abcd", "off", &"g".repeat(64)] {
            assert!(with("cpu", wrong).is_err(), "{wrong}");
        }
    }
}
