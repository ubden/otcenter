use super::*;

#[tokio::test]
async fn the_order_of_an_encrypted_session_is_the_documented_one() {
    let (sim, ep) = modicon().await;
    SCHNEIDER.fingerprint(&ep).await.unwrap();
    assert_eq!(
        seen(&sim),
        [
            "AUTH TLS",
            "PBSZ 0",
            "PROT P",
            "USER otc-oku",
            "PASS ***",
            "TYPE I",
            "CWD /usr/App",
            "PASV",
            "LIST",
            "PASV",
            "RETR Application.crc",
            "QUIT",
        ]
    );
    assert_eq!(
        sim.device.state().harm,
        [""; 0],
        "nothing went in the clear"
    );
}

#[tokio::test]
async fn an_unknown_certificate_ends_the_session_before_the_name() {
    let other = certificate().sha256;
    for pin in ["", other.as_str()] {
        let (sim, ep) = start(m241()).await;
        let ep = ep.with_option("tls_sha256", pin);
        let error = SCHNEIDER.health(&ep).await.unwrap_err();
        let DriverError::Precondition(text) = error else {
            panic!("{error:?}");
        };
        assert!(text.contains(&CERTIFICATE.sha256), "{text}");
        assert_eq!(seen(&sim), ["AUTH TLS"]);
        assert_eq!(sim.device.state().sign_ins, 0);
    }
}

#[tokio::test]
async fn a_fingerprint_may_be_written_as_other_tools_show_it() {
    let (_sim, ep) = start(m241()).await;
    let upper = CERTIFICATE.sha256.to_ascii_uppercase();
    let pairs: Vec<_> = upper
        .as_bytes()
        .chunks(2)
        .map(|c| str::from_utf8(c).unwrap())
        .collect();
    let ep = ep.with_option("tls_sha256", pairs.join(":"));
    SCHNEIDER.identify(&ep).await.unwrap();
    let ep = ep.with_option("tls_sha256", "12:34");
    let r = SCHNEIDER.identify(&ep).await;
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
}

#[tokio::test]
async fn there_is_no_silent_step_back_to_plain_text() {
    let (sim, ep) = plain_modicon().await;
    let ep = ep.with_option("tls", "on");
    let r = SCHNEIDER.health(&ep).await;
    assert!(
        matches!(&r, Err(DriverError::Precondition(text)) if text.contains("refuses encryption")),
        "{r:?}"
    );
    assert_eq!(seen(&sim), ["AUTH TLS", "QUIT"]);
    assert_eq!(sim.device.state().sign_ins, 0);
}

#[tokio::test]
async fn a_controller_that_wants_encryption_is_not_asked_to_relax() {
    let (sim, ep) = start(m241()).await;
    let ep = ep.with_option("tls", "off");
    let r = SCHNEIDER.health(&ep).await;
    let Err(DriverError::Precondition(text)) = r else {
        panic!("{r:?}");
    };
    assert!(text.contains("switch the option tls on"), "{text}");
    assert!(
        !text.contains("1106"),
        "the setting of the controller stays as it is"
    );
    assert_eq!(seen(&sim), ["USER otc-oku", "QUIT"], "no password was sent");
}

#[tokio::test]
async fn a_reply_from_before_the_encryption_is_not_believed() {
    let (sim, ep) = modicon().await;
    sim.device.state().trouble = Trouble::Injected;
    let r = SCHNEIDER.health(&ep).await;
    assert!(matches!(r, Err(DriverError::Protocol(_))), "{r:?}");
    assert_eq!(seen(&sim), ["AUTH TLS"]);
}
