//! Refusals, silence, and data that nobody confirmed.

use super::*;

#[tokio::test]
async fn a_wrong_family_leaves_only_the_mode() {
    let (sim, ep) = tcp(XgtPlc::xgi_cpuu()).await;
    let ep = xgt(ep, "xgb");
    let h = XgtDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, codes(&h)), (RunMode::Run, vec!["CPU info A4"]));
    // Nobody could look at the flags.
    for code in ["_SYS_STATE bit 16", "_CNF_ER bit 0", "_CNF_WAR bit 31"] {
        assert!(h.leaves_open(code), "{code}");
    }
    assert!(!h.leaves_open("PLC info error"));
    sim.device.state.lock().unwrap().errors = 1;
    for (mode, word) in [(RunMode::Run, "0185"), (RunMode::Stop, "0285")] {
        sim.device.set_mode(mode);
        let h = XgtDriver.health(&ep).await.unwrap();
        // The mode changes the word, and the same error stands.
        assert_eq!(codes(&h), ["PLC info error", "CPU info A4"]);
        assert!(h.diagnostics[0].text.en.contains(word));
    }

    // An XBC knows neither the status request nor the name of its family, yet it has
    // the points that were asked for. They are not shown under the wrong name.
    let (sim, ep) = tcp(XgtPlc::xbc()).await;
    let mut ep = xgt(ep, "xgk");
    let h = XgtDriver.health(&ep).await.unwrap();
    assert_eq!((h.mode, codes(&h)), (RunMode::Run, vec!["CPU info B0"]));
    let id = XgtDriver.identify(&ep).await.unwrap();
    assert_eq!((id.model, id.firmware), (None, None));
    let ranges = [IoRange::new("P0000", 1), IoRange::new("P0010", 1)];
    for e in [
        XgtDriver.fingerprint(&ep).await.unwrap_err(),
        XgtDriver.read_io(&ep, &ranges).await.unwrap_err(),
    ] {
        assert_eq!(e.kind(), ErrorKind::Unsupported);
        assert!(e.to_string().contains("B0"), "{e}");
    }
    assert_eq!(sim.requests(), 4, "one each, and no second try");
    // It refuses the status here, but the family is what has to be put right.
    ep.options.insert("family".into(), "xgi".into());
    let e = XgtDriver.fingerprint(&ep).await.unwrap_err();
    assert!(e.to_string().contains("B0"), "{e}");
    assert_eq!(sim.requests(), 5);

    // The manual of the XGB module prints the code of an XGK in its answers.
    let mut plc = XgtPlc::xbc();
    plc.cpu_info = 0xA0;
    let (_sim, ep) = tcp(plc).await;
    let h = XgtDriver.health(&xgt(ep, "xgb")).await.unwrap();
    assert_eq!((h.mode, codes(&h)), (RunMode::Run, vec![]));
}

#[tokio::test]
async fn a_status_of_another_size_is_not_decoded() {
    let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
    for size in [20, 28] {
        sim.device.state.lock().unwrap().status_size = size;
        let e = XgtDriver.health(&xgt(ep.clone(), "xgk")).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unsupported, "{e}");
    }
}

#[tokio::test]
async fn no_fingerprint_from_a_place_nobody_confirmed() {
    for (plc, family) in [(XgtPlc::xgi_cpuu(), "xgi"), (XgtPlc::xgr_cpuh(), "xgr")] {
        let (sim, ep) = tcp(plc).await;
        sim.device.state.lock().unwrap().flags_elsewhere = true;
        let e = XgtDriver.fingerprint(&xgt(ep, family)).await.unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unsupported, "{family} {e}");
        let reads = sim.device.reads.lock().unwrap();
        assert!(reads.iter().all(|(_, name, _)| name != "%FB280"));
    }
    // The mode fits by chance, but the CPU type does not.
    let (sim, ep) = tcp(XgtPlc::xgi_cpuu()).await;
    sim.device.state.lock().unwrap().f[44] = 0x1234;
    let e = XgtDriver.fingerprint(&xgt(ep, "xgi")).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Unsupported);
    // An XGI that is taken for an XGK.
    let (_sim, ep) = tcp(XgtPlc::xgi_cpuu()).await;
    let e = XgtDriver.fingerprint(&xgt(ep, "xgk")).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Unsupported);
}

/// No manual describes how a locked PLC answers here. Whatever it refuses with, the
/// driver takes the first answer and looks for no other way.
#[tokio::test]
async fn a_refusal_is_reported_and_not_worked_around() {
    for (code, kind) in [
        (0x0003, ErrorKind::Unsupported),
        (0x0078, ErrorKind::Unsupported),
        (0x0021, ErrorKind::Io),
        (0x0077, ErrorKind::Io),
    ] {
        for short in [false, true] {
            let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
            {
                let mut s = sim.device.state.lock().unwrap();
                (s.refusal, s.short_errors) = (Some(code), short);
            }
            let ep = xgt(ep, "xgk");
            let ranges = [IoRange::new("P0000", 1), IoRange::new("P0100", 1)];
            for (n, e) in [
                XgtDriver.identify(&ep).await.unwrap_err(),
                XgtDriver.health(&ep).await.unwrap_err(),
                XgtDriver.fingerprint(&ep).await.unwrap_err(),
                XgtDriver.read_io(&ep, &ranges).await.unwrap_err(),
            ]
            .iter()
            .enumerate()
            {
                assert_eq!(e.kind(), kind, "{n} {e}");
                assert!(e.to_string().contains(&format!("{code:04X}")), "{e}");
            }
            assert_eq!(sim.requests(), 4);
        }
    }
    // An XGB still tells its mode when it refuses the flags.
    let (sim, ep) = tcp(XgtPlc::xbc()).await;
    sim.device.state.lock().unwrap().refusal = Some(0x0003);
    let h = XgtDriver.health(&xgt(ep, "xgb")).await.unwrap();
    assert_eq!((h.mode, codes(&h)), (RunMode::Run, vec!["CPU info B0"]));
}

/// Bytes that keep coming must neither hold the driver nor pass for an answer.
#[tokio::test]
async fn a_flooding_peer_does_not_hold_the_driver() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = xgt(endpoint(listener.local_addr().unwrap().port()), "xgb");
    let peer = tokio::spawn(async move {
        let mut stream = listener.accept().await.unwrap().0;
        let flood = b"LSIS-XGT\0\0\0\x01\xB0\x11\x01\0\x18\0\0\0".repeat(200);
        while stream.write_all(&flood).await.is_ok() {}
    });
    let e = XgtDriver.health(&ep).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Protocol, "{e}");
    // It ends only because the driver hung up.
    peer.await.unwrap();
}

#[tokio::test]
async fn bad_connections_fail_cleanly() {
    let (sim, ep) = tcp(XgtPlc::xgk_cpuh()).await;
    let ep = xgt(ep, "xgk");
    sim.set_behavior(Behavior::Silent);
    assert_eq!(XgtDriver.identify(&ep).await, Err(DriverError::Timeout));
    assert_eq!(sim.requests(), 1, "no second try");
    sim.set_behavior(Behavior::Truncated);
    let ranges = [IoRange::new("P0000", 1)];
    for e in [
        XgtDriver.identify(&ep).await.unwrap_err(),
        XgtDriver.read_io(&ep, &ranges).await.unwrap_err(),
    ] {
        assert_eq!(e.kind(), ErrorKind::Protocol, "{e}");
    }
    // The host table of the module closes the door without a word.
    sim.set_behavior(Behavior::Refusing);
    let e = XgtDriver.identify(&ep).await.unwrap_err();
    assert_eq!(e.kind(), ErrorKind::Io, "{e}");
    assert!(e.to_string().contains("host table"), "{e}");
    sim.set_behavior(Behavior::Normal);
    assert!(XgtDriver.identify(&ep).await.is_ok());
    drop(sim);
    // The port closes only when the runtime gets its turn.
    tokio::task::yield_now().await;
    let e = XgtDriver.identify(&ep).await.unwrap_err();
    assert!(
        matches!(e, DriverError::Unreachable(_) | DriverError::Timeout),
        "{e:?}"
    );
}
