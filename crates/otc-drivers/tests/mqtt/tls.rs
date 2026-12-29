//! Encrypted connections: the plain broker behind a small TLS front.

use std::{net::SocketAddr, sync::Arc};

use otc_core::{Condition, Driver, DriverError, Endpoint, sha256_hex};
use otc_drivers::mqtt::NodeDriver;
use otc_sim::mqtt::*;
use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, IsCa, KeyPair};
use rumqttc::tokio_rustls::TlsAcceptor;
use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer},
};
use tokio::net::{TcpListener, TcpStream};

use super::plant::*;

struct Front {
    port: u16,
    authority: String,
    sha256: String,
}

/// Takes the encryption off and passes the bytes on to the broker.
#[allow(deprecated)]
async fn front(broker: SocketAddr) -> Front {
    let mut ca = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca = CertifiedIssuer::self_signed(ca, KeyPair::generate().unwrap()).unwrap();
    let key = KeyPair::generate().unwrap();
    let names = vec!["127.0.0.1".to_string()];
    let cert = CertificateParams::new(names)
        .unwrap()
        .signed_by(&key, &ca)
        .unwrap();
    let der: CertificateDer<'static> = cert.der().clone();
    let sha256 = sha256_hex(&der);
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![der], PrivateKeyDer::Pkcs8(key.serialize_der().into()))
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
                    let mut inner = TcpStream::connect(broker).await.unwrap();
                    let _ = tokio::io::copy_bidirectional(&mut outer, &mut inner).await;
                }
            });
        }
    });
    Front {
        port,
        authority: ca.pem(),
        sha256,
    }
}

#[tokio::test]
async fn only_the_expected_certificate_gets_the_password() {
    let rules = Rules {
        accounts: vec![("izleme".into(), "p".into())],
        ..Rules::default()
    };
    let broker = broker(rules).await;
    let _node = VirtualNode::start(
        broker.addr,
        "dolum-1",
        Some(("izleme".into(), "p".into())),
        NodeState::filling(),
        NodePace::default(),
    );
    known(&broker, "otc/v1/dolum-1/health").await;
    let front = front(broker.addr).await;
    let mut base = login(&endpoint(&broker, "dolum-1"), "izleme", "p").with_port(front.port);
    base.timeout = std::time::Duration::from_secs(3);
    let with = |options: &[(&str, &str)]| -> Endpoint {
        options
            .iter()
            .fold(base.clone().with_option("tls", "on"), |ep, (key, value)| {
                ep.with_option(key, *value)
            })
    };

    // Nobody this computer trusts has signed it, and another fingerprint is another server.
    let other = "ab".repeat(32);
    for options in [vec![], vec![("tls_sha256", other.as_str())]] {
        let ep = with(&options);
        let report = NodeDriver.health(&ep).await.unwrap();
        is_broker_trouble(&report, "mqtt.tls");
        let answer = NodeDriver.identify(&ep).await;
        assert!(matches!(answer, Err(DriverError::Unreachable(_))));
    }
    let plain = NodeDriver.health(&base).await.unwrap();
    is_broker_trouble(&plain, "mqtt.broker");
    assert_eq!(sign_ins(&broker), 0);

    // Pinned, or signed by the authority of the plant, even with its lines run together.
    let flat = front.authority.replace('\n', " ");
    for options in [
        [("tls_sha256", front.sha256.as_str())],
        [("tls_ca", front.authority.as_str())],
        [("tls_ca", flat.as_str())],
    ] {
        let report = NodeDriver.health(&with(&options)).await.unwrap();
        assert_ne!(report.condition, Condition::Warning);
        assert_eq!(codes(&report), ["mqtt.retained"], "{options:?}");
    }
}
