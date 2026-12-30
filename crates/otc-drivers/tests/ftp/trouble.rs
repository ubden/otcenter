use super::*;

#[tokio::test]
async fn a_wrong_password_is_sent_once() {
    let (sim, mut ep) = modicon().await;
    ep.credentials.as_mut().unwrap().password = "wrong".into();
    for _ in 0..3 {
        assert_eq!(SCHNEIDER.health(&ep).await.unwrap_err(), DriverError::Auth);
        assert_eq!(
            SCHNEIDER.fingerprint(&ep).await.unwrap_err(),
            DriverError::Auth
        );
        assert_eq!(
            capture(&SCHNEIDER, &ep).await.unwrap_err(),
            DriverError::Auth
        );
    }
    assert_eq!(sim.device.state().sign_ins, 1);
    assert_eq!(sim.device.state().sessions, 1);
    // Only a person starts another attempt.
    SCHNEIDER.try_again(&ep).await;
    assert_eq!(SCHNEIDER.health(&ep).await.unwrap_err(), DriverError::Auth);
    assert_eq!(sim.device.state().sign_ins, 2);
}

#[tokio::test]
async fn nothing_is_guessed_when_no_account_was_entered() {
    let (sim, mut ep) = panel("got2000").await;
    ep.credentials = None;
    assert_eq!(HMI.health(&ep).await.unwrap_err(), DriverError::Auth);
    assert_eq!(sim.device.state().sessions, 0);

    ep.credentials = Some(Credentials {
        username: "Admin".into(),
        password: String::new(),
    });
    assert_eq!(HMI.health(&ep).await.unwrap_err(), DriverError::Auth);
    assert_eq!(seen(&sim), ["USER Admin", "QUIT"]);
}

#[tokio::test]
async fn a_password_with_a_line_break_is_refused_here() {
    let (sim, mut ep) = plain_modicon().await;
    ep.credentials.as_mut().unwrap().password = "x\r\nDELE Application.app".into();
    let r = SCHNEIDER.health(&ep).await;
    let Err(DriverError::Precondition(text)) = r else {
        panic!("{r:?}");
    };
    assert!(!text.contains("DELE"));
    assert_eq!(sim.device.state().sessions, 0);
}

#[tokio::test]
async fn wrong_settings_are_named_before_any_contact() {
    let (sim, ep) = start(FtpDevice::got2000()).await;
    for (key, value) in [("panel", ""), ("panel", "ktp700")] {
        let r = HMI.health(&ep.clone().with_option(key, value)).await;
        assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    }
    let got = ep.clone().with_option("panel", "got2000");
    for folder in ["D:/", "/etc", "A:/../x"] {
        let r = HMI.health(&got.clone().with_option("folder", folder)).await;
        assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    }
    let r = SCHNEIDER.health(&ep.with_option("tls", "maybe")).await;
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    assert_eq!(sim.device.state().sessions, 0);
}

#[tokio::test]
async fn a_missing_right_is_reported_and_not_worked_around() {
    let (sim, ep) = modicon().await;
    let closed = [
        "/usr/App",
        "/usr/Cfg",
        "/usr/Rcp",
        "/usr/Log",
        "/usr/Syslog",
        "/sys/OS",
    ];
    sim.device.state().closed.extend(closed.map(String::from));
    let r = capture(&SCHNEIDER, &ep).await;
    let Err(DriverError::Protected(text)) = r else {
        panic!("{r:?}");
    };
    assert!(text.contains("VIEW"), "{text}");
    // One question for each folder, and no other way in.
    assert_eq!(count(&sim, "CWD"), closed.len());
    assert_eq!(count(&sim, "LIST") + count(&sim, "RETR"), 0);
    let r = SCHNEIDER.fingerprint(&ep).await;
    assert!(matches!(r, Err(DriverError::Protected(_))), "{r:?}");
    assert_eq!(
        SCHNEIDER.health(&ep).await.unwrap().condition,
        Condition::Reachable
    );

    let (sim, ep) = modicon().await;
    sim.device
        .state()
        .closed
        .insert("/usr/App/Application.app".into());
    let r = capture(&SCHNEIDER, &ep).await;
    assert!(matches!(r, Err(DriverError::Protected(_))), "{r:?}");
    let asked = seen(&sim)
        .iter()
        .filter(|l| *l == "RETR Application.app")
        .count();
    assert_eq!(asked, 1);

    let (sim, ep) = start(FtpDevice::nj501()).await;
    sim.device
        .state()
        .closed
        .insert("/MEMCARD1/NJBackup.dat".into());
    let r = capture(&QUICK_OMRON, &ep).await;
    assert!(matches!(r, Err(DriverError::Protected(_))), "{r:?}");
}

#[tokio::test]
async fn code_530_after_the_sign_in_is_about_the_file() {
    let (sim, ep) = panel("got2000").await;
    sim.device
        .state()
        .closed
        .insert("A:/alarm/LOG00001.CSV".into());
    let backup = capture(&HMI, &ep).await.unwrap();
    assert_eq!(backup.artifacts.len(), 1);
    let said = backup
        .missing
        .iter()
        .any(|t| t.en.contains("LOG00001.CSV (530 "));
    assert!(said, "{:?}", backup.missing);
    // The account is still a good one.
    capture(&HMI, &ep).await.unwrap();
    assert_eq!(sim.device.state().sign_ins, 2);
}

#[tokio::test]
async fn a_panel_that_stays_in_its_writing_mode_is_left() {
    let (sim, ep) = panel("got2000").await;
    sim.device.state().stays_writing = true;
    let r = capture(&HMI, &ep).await;
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    assert_eq!(seen(&sim), ["USER otc-oku", "PASS ***", "gtrd", "QUIT"]);
}

#[tokio::test]
async fn a_full_server_is_not_a_wrong_password() {
    for (sim, ep, driver) in [
        (panel("got2000").await, HMI),
        (start(FtpDevice::nj501()).await, QUICK_OMRON),
    ]
    .map(|((sim, ep), driver)| (sim, ep, driver))
    {
        sim.device.state().places = 0;
        let r = driver.health(&ep).await;
        assert!(
            matches!(&r, Err(DriverError::Precondition(text)) if text.contains("in use")),
            "{r:?}"
        );
        assert_eq!(sim.device.state().sign_ins, 0);
        // Once there is room, the same account works.
        sim.device.state().places = 4;
        driver.try_again(&ep).await;
        driver.health(&ep).await.unwrap();
    }
}

#[tokio::test]
async fn half_a_file_is_never_a_backup() {
    for trouble in [
        Trouble::Broken,
        Trouble::Cut,
        Trouble::Short,
        Trouble::Busy,
        Trouble::NoData,
        Trouble::TimedOut,
        Trouble::Unasked,
    ] {
        for (sim, mut ep) in [modicon().await, plain_modicon().await] {
            // Windows tries a closed port for two seconds.
            ep.timeout = Duration::from_secs(1);
            sim.device.state().trouble = trouble;
            let r = capture(&SCHNEIDER, &ep).await;
            let is_right = match trouble {
                Trouble::Short | Trouble::Busy => matches!(r, Err(DriverError::Precondition(_))),
                Trouble::Unasked => matches!(r, Err(DriverError::Protocol(_))),
                _ => matches!(r, Err(DriverError::Io(_))),
            };
            assert!(is_right, "{trouble:?} {r:?}");
            assert_eq!(sim.device.state().sessions, 1, "no second try");
            assert_eq!(sim.device.state().sign_ins, 1);
        }
    }
}

#[tokio::test]
async fn the_device_calls_back_only_with_permission() {
    for (sim, ep) in [modicon().await, plain_modicon().await] {
        sim.device.state().knows_passive = false;
        let r = capture(&SCHNEIDER, &ep).await;
        assert!(
            matches!(&r, Err(DriverError::Precondition(text)) if text.contains("option active")),
            "{r:?}"
        );
        assert_eq!(count(&sim, "PORT"), 0);

        let ep = ep.with_option("active", "on");
        let backup = capture(&SCHNEIDER, &ep).await.unwrap();
        assert!(
            backup
                .artifacts
                .iter()
                .any(|a| a.path == "usr/App/Application.app")
        );
        assert!(count(&sim, "PORT") > 5);
        assert_eq!(count(&sim, "PASV"), 2, "asked once in each session");
    }
}

#[tokio::test]
async fn a_silent_a_broken_and_a_closed_device() {
    for (behavior, driver) in [
        (Behavior::Silent, SCHNEIDER),
        (Behavior::Truncated, SCHNEIDER),
        (Behavior::Refusing, SCHNEIDER),
    ] {
        let (sim, mut ep) = plain_modicon().await;
        ep.timeout = Duration::from_millis(200);
        sim.set_behavior(behavior);
        let start = std::time::Instant::now();
        for r in [
            driver.identify(&ep).await.map(drop),
            driver.health(&ep).await.map(drop),
            driver.fingerprint(&ep).await.map(drop),
            capture(&driver, &ep).await.map(drop),
        ] {
            let is_right = match behavior {
                Behavior::Silent => r == Err(DriverError::Timeout),
                _ => r.is_err(),
            };
            assert!(is_right, "{behavior:?} {r:?}");
        }
        assert!(start.elapsed() < Duration::from_secs(3));
        assert_eq!(sim.device.state().sign_ins, 0);
    }
    let (sim, ep) = plain_modicon().await;
    drop(sim);
    let r = SCHNEIDER.health(&ep).await;
    assert!(
        r.is_err_and(|e| e.is_transient()),
        "tried again at the next round"
    );
}

#[tokio::test]
async fn another_service_on_the_port_is_no_file_server() {
    use tokio::{io::AsyncWriteExt, net::TcpListener};
    for greeting in [
        "SSH-2.0-OpenSSH_9.2\r\n",
        "HTTP/1.1 400 Bad Request\r\n\r\n",
        "331 x\r\n",
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let ep = endpoint(listener.local_addr().unwrap().port());
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            stream.write_all(greeting.as_bytes()).await.unwrap();
            let mut got = String::new();
            let _ = tokio::io::AsyncReadExt::read_to_string(&mut stream, &mut got).await;
            got
        });
        let r = QUICK_OMRON.health(&ep).await;
        assert!(
            matches!(r, Err(DriverError::Protocol(_))),
            "{greeting:?} {r:?}"
        );
        let got = server.await.unwrap();
        assert!(!got.contains("USER"), "{got:?}");
    }
}

#[tokio::test]
async fn not_now_is_not_a_missing_right() {
    // RFC 959: a code that begins with 4 is temporary.
    for (sim, ep, driver) in [
        (plain_modicon().await, SCHNEIDER),
        (start(FtpDevice::nj501()).await, QUICK_OMRON),
    ]
    .map(|((sim, ep), driver)| (sim, ep, driver))
    {
        sim.device.state().trouble = Trouble::BusyFolder;
        for r in [
            capture(&driver, &ep).await.map(drop),
            driver.fingerprint(&ep).await.map(drop),
        ] {
            assert!(
                matches!(&r, Err(DriverError::Precondition(text)) if text.contains("450")),
                "{r:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_checksum_that_cannot_be_read_now_is_no_change() {
    let (sim, ep) = plain_modicon().await;
    let first = SCHNEIDER.fingerprint(&ep).await.unwrap();
    for trouble in [Trouble::Busy, Trouble::Short] {
        sim.device.state().trouble = trouble;
        let r = SCHNEIDER.fingerprint(&ep).await;
        assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    }
    sim.device.state().trouble = Trouble::None;
    assert_eq!(first, SCHNEIDER.fingerprint(&ep).await.unwrap());
}

#[tokio::test]
async fn a_growing_backup_is_noticed_without_sizes_in_the_list() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    {
        let mut state = sim.device.state();
        state.list_form = ListForm::Other;
        state.growing.insert("/MEMCARD1/NJBackup.dat".into());
    }
    let r = capture(&QUICK_OMRON, &ep).await;
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    assert_eq!(count(&sim, "RETR"), 0);
    // At rest it can be read in the same way.
    sim.device.state().growing.clear();
    let backup = capture(&QUICK_OMRON, &ep).await.unwrap();
    assert_eq!(backup.artifacts.len(), 3);
}

#[tokio::test]
async fn an_empty_file_is_no_backup() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    sim.device.edit_file("/MEMCARD1/NJBackup.dat", b"");
    let r = capture(&QUICK_OMRON, &ep).await;
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
    let (sim, ep) = plain_modicon().await;
    sim.device.edit_file("/usr/App/Application.app", b"");
    let r = capture(&SCHNEIDER, &ep).await;
    assert!(matches!(r, Err(DriverError::Precondition(_))), "{r:?}");
}
