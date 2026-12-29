//! Encrypted connections: the plain runtime behind a small TLS front.

use std::{net::SocketAddr, sync::Arc};

use otc_core::{Condition, Driver, DriverError, sha256_hex};
use otc_drivers::node_red::NodeRedDriver;
use rcgen::{CertifiedKey, generate_simple_self_signed};
use rumqttc::tokio_rustls::TlsAcceptor;
use rustls::{ServerConfig, pki_types::PrivateKeyDer};
use tokio::net::{TcpListener, TcpStream};

use super::plant::*;

/// Takes the encryption off. Returns its port and the fingerprint of its certificate.
#[allow(deprecated)]
async fn front(runtime: SocketAddr) -> (u16, String) {
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let sha256 = sha256_hex(cert.der());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let key = PrivateKeyDer::Pkcs8(signing_key.serialize_der().into());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], key)
        .unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (outer, _) = listener.accept().await.unwrap();
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                if let Ok(mut outer) = acceptor.accept(outer).await {
                    let mut inner = TcpStream::connect(runtime).await.unwrap();
                    let _ = tokio::io::copy_bidirectional(&mut outer, &mut inner).await;
                }
            });
        }
    });
    (port, sha256)
}

#[tokio::test]
async fn only_the_expected_certificate_gets_the_password() {
    let (sim, ep) = line().await;
    let (port, sha256) = front(sim.addr).await;
    let mut ep = ep.with_port(port).with_option("tls", "on");
    ep.timeout = std::time::Duration::from_secs(5);

    let other = ep.clone().with_option("tls_sha256", "ab".repeat(32));
    // Nobody this computer trusts has signed the certificate.
    for ep in [other, ep.clone()] {
        let error = NodeRedDriver.health(&ep).await.unwrap_err();
        assert!(
            matches!(&error, DriverError::Precondition(why) if why.contains("certificate")),
            "{error:?}"
        );
    }
    assert_eq!(sim.requests(), 0);

    let ep = ep.with_option("tls_sha256", sha256);
    let report = NodeRedDriver.health(&ep).await.unwrap();
    assert_eq!(report.condition, Condition::Ok);
}

#[tokio::test]
async fn a_port_without_encryption_is_not_used_instead() {
    let (sim, ep) = line().await;
    let ep = ep.with_option("tls", "on");
    let error = NodeRedDriver.health(&ep).await.unwrap_err();
    assert!(!matches!(error, DriverError::Blocked(_)), "{error:?}");
    assert!(sim.device.seen().is_empty());
}
