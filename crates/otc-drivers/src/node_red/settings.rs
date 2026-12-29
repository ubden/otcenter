//! Where the runtime is and how the connection is secured.

use std::{net::IpAddr, sync::Arc};

use otc_core::{DriverError, DriverResult, Endpoint, OptionSpec, Text, sha256_hex};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};

pub const PORT: u16 = 1880;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tls {
    Off,
    /// Whatever this computer trusts.
    System,
    /// SHA-256 of the certificate, lower case.
    Pinned(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Without a slash at the end, such as `http://10.0.0.7:1880/red`.
    pub base: String,
    pub tls: Tls,
    /// Others on the network can read along.
    pub is_readable: bool,
}

impl Settings {
    pub fn of(ep: &Endpoint) -> DriverResult<Self> {
        let option = |key: &str| ep.options.get(key).map_or("", |v| v.trim());
        let pin = option("tls_sha256");
        let tls = match option("tls") {
            "" | "off" if pin.is_empty() => Tls::Off,
            "" | "off" => return wrong("option tls: a certificate is given but TLS is off"),
            "on" if pin.is_empty() => Tls::System,
            "on" => Tls::Pinned(fingerprint(pin)?),
            _ => return wrong("option tls: only on and off are valid"),
        };
        let host = ep.host.trim().trim_matches(['[', ']']);
        let fits = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ':');
        if host.is_empty() || !host.chars().all(fits) {
            return wrong("the address of the runtime is missing or not valid");
        }
        let scheme = if tls == Tls::Off { "http" } else { "https" };
        let shown = match host.contains(':') {
            true => format!("[{host}]"),
            false => host.to_owned(),
        };
        let port = ep.port.unwrap_or(PORT);
        Ok(Self {
            base: format!("{scheme}://{shown}:{port}{}", root(option("root"))?),
            is_readable: tls == Tls::Off && !is_this_computer(host),
            tls,
        })
    }

    pub fn client_config(&self) -> Result<ClientConfig, rustls::Error> {
        let provider = provider();
        let builder = ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()?;
        let verifier: Arc<dyn ServerCertVerifier> = match &self.tls {
            Tls::Off => {
                // Trusts nobody, and is never asked.
                let nobody = RootCertStore::empty();
                return Ok(builder.with_root_certificates(nobody).with_no_client_auth());
            }
            Tls::System => Arc::new(rustls_platform_verifier::Verifier::new(provider)?),
            Tls::Pinned(sha256) => Arc::new(Pinned {
                sha256: sha256.clone(),
                provider,
            }),
        };
        Ok(builder
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth())
    }
}

fn wrong<T>(text: &str) -> DriverResult<T> {
    Err(DriverError::Precondition(text.into()))
}

/// `httpAdminRoot` of the runtime as a prefix: empty, or `/red`.
fn root(text: &str) -> DriverResult<String> {
    let parts: Vec<&str> = text.split('/').filter(|p| !p.is_empty()).collect();
    let fits = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '~');
    let is_name = |p: &&str| p.chars().all(fits) && !p.chars().all(|c| c == '.');
    if text.len() > 200 || !parts.iter().all(is_name) {
        return wrong("option root: only a path such as /red is valid");
    }
    Ok(parts.iter().map(|p| format!("/{p}")).collect())
}

fn is_this_computer(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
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
    let spec = |key: &str, label: (&str, &str), default: &str, help: (&str, &str)| OptionSpec {
        key: key.into(),
        label: Text::new(label.0, label.1),
        default: default.into(),
        help: Text::new(help.0, help.1),
        ..Default::default()
    };
    vec![
        spec(
            "root",
            ("Düzenleyicinin yolu", "Path of the editor"),
            "/",
            (
                "settings.js içindeki httpAdminRoot değeri. Değiştirilmediyse / kalır.",
                "Value of httpAdminRoot in settings.js. Stays / unless it was changed there.",
            ),
        ),
        spec(
            "tls",
            ("Şifreli bağlantı (TLS)", "Encrypted connection (TLS)"),
            "off",
            (
                "Kapalıyken parola ağda okunabilir.",
                "While it is off, the password can be read on the network.",
            ),
        )
        .switch(),
        spec(
            "tls_sha256",
            ("Sertifika parmak izi", "Certificate fingerprint"),
            "",
            (
                "Node-RED sertifikasının SHA-256 değeri. Doluysa yalnızca bu sertifika kabul edilir, boşsa bilgisayarın güvendiği makamlar geçerlidir.",
                "SHA-256 of the certificate of Node-RED. If given, only this certificate is accepted; if empty, the authorities this computer trusts apply.",
            ),
        )
        .only_with("tls", "on"),
    ]
}

/// The provider that needs no C tool chain. rustls marks it as deprecated because it lacks
/// post-quantum algorithms.
#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// Accepts exactly one certificate, whoever signed it.
#[derive(Debug)]
struct Pinned {
    sha256: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if sha256_hex(cert) == self.sha256 {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(CertificateError::ApplicationVerificationFailure.into())
        }
    }

    // The signature proves that the server also holds the private key of the certificate.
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

    fn with(host: &str, options: &[(&str, &str)]) -> DriverResult<Settings> {
        let ep = Endpoint::new(host);
        Settings::of(
            &options
                .iter()
                .fold(ep, |ep, (key, value)| ep.with_option(key, *value)),
        )
    }

    #[test]
    fn the_address_is_put_together_from_its_parts() {
        let base = |host, options: &[_]| with(host, options).unwrap().base;
        assert_eq!(base("10.0.0.7", &[]), "http://10.0.0.7:1880");
        assert_eq!(base("pi.local", &[("root", "/")]), "http://pi.local:1880");
        assert_eq!(
            base("pi", &[("root", "red/admin/"), ("tls", "on")]),
            "https://pi:1880/red/admin"
        );
        assert_eq!(base("fe80::1", &[]), "http://[fe80::1]:1880");
    }

    #[test]
    fn an_address_cannot_smuggle_in_another_request() {
        for host in ["", "a/b", "user:p@host", "host?x", "a b", "h#x"] {
            assert!(with(host, &[]).is_err(), "{host}");
        }
        for root in ["/../flows", "/a?x=1", "/a/./b", "/a%2f", "http://x", "/a b"] {
            assert!(with("pi", &[("root", root)]).is_err(), "{root}");
        }
    }

    #[test]
    fn others_can_read_along_except_on_this_computer_and_with_tls() {
        for (host, is_readable) in [
            ("127.0.0.1", false),
            ("127.77.0.41", false),
            ("[::1]", false),
            ("LOCALHOST", false),
            ("10.0.0.7", true),
            ("localhost.example", true),
        ] {
            let settings = with(host, &[]).unwrap();
            assert_eq!(settings.is_readable, is_readable, "{host}");
        }
        assert!(!with("10.0.0.7", &[("tls", "on")]).unwrap().is_readable);
    }

    #[test]
    fn a_certificate_without_encryption_is_a_mistake() {
        let pin = "AB:".repeat(31) + "AB";
        let settings = with("pi", &[("tls", "on"), ("tls_sha256", &pin)]).unwrap();
        assert_eq!(settings.tls, Tls::Pinned("ab".repeat(32)));
        for wrong in [
            vec![("tls_sha256", pin.as_str())],
            vec![("tls", "on"), ("tls_sha256", "abcd")],
            vec![("tls", "maybe")],
        ] {
            assert!(with("pi", &wrong).is_err(), "{wrong:?}");
        }
    }
}
