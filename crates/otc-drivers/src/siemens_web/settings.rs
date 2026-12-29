//! Where the CPU is and which certificate it has to show.

use std::sync::{Arc, Mutex, PoisonError};

use otc_core::{DriverError, DriverResult, Endpoint, OptionSpec, Text, sha256_hex};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};

pub const PORT: u16 = 443;
const PIN: &str = "tls_sha256";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Such as `https://10.0.0.7:443`. The Web API does not exist without encryption.
    pub base: String,
    /// SHA-256 of the certificate in lower case. Without it, this computer has to trust the
    /// authority that signed the certificate.
    pub pin: Option<String>,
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
        let doorman = Doorman {
            pin: self.pin.clone(),
            trusted: rustls_platform_verifier::Verifier::new(provider.clone()).map_err(unusable)?,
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
            "CPU'nun web sunucusu sertifikasının SHA-256 değeri. Boş bırakılırsa bilgisayarın güvenmediği sertifikanın değeri hata iletisinde gösterilir; TIA Portal'daki sertifikayla karşılaştırıp buraya yazın.",
            "SHA-256 of the web server certificate of the CPU. If empty, the message about an untrusted certificate shows the value; compare it with the certificate in TIA Portal and enter it here.",
        ),
        ..Default::default()
    }]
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
struct Doorman {
    pin: Option<String>,
    trusted: rustls_platform_verifier::Verifier,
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
        let verdict = match &self.pin {
            None => self
                .trusted
                .verify_server_cert(cert, others, name, ocsp, now),
            Some(pin) if *pin == sha256 => Ok(ServerCertVerified::assertion()),
            Some(_) => Err(CertificateError::ApplicationVerificationFailure.into()),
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
