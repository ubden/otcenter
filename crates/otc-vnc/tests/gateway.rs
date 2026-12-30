//! The gateway between a pretended browser and the virtual panel, over real connections.

use std::time::Duration;

use otc_sim::vnc::{Guard, Input, JOG, PanelOptions, START, STOP, VncSim, middle};
use otc_vnc::{
    End, Recorder, ScreenInfo, Session, Target, VncError, connect, greet, relay, replay,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex},
    sync::oneshot,
    task::JoinHandle,
    time::{sleep, timeout},
};

const PASSWORD: &str = "panel-99";

async fn panel(change: impl FnOnce(&mut PanelOptions)) -> VncSim {
    let mut options = PanelOptions::new("Dolum paneli", PASSWORD);
    change(&mut options);
    VncSim::start(([127, 0, 0, 1], 0), options).await.unwrap()
}

fn target(sim: &VncSim, password: Option<&str>) -> Target {
    Target {
        host: "127.0.0.1".into(),
        port: sim.addr.port(),
        password: password.map(Into::into),
        timeout: Duration::from_secs(3),
    }
}

/// The browser's half of the handshake, as noVNC does it.
async fn browser_login(b: &mut DuplexStream) -> (u16, u16) {
    let mut hello = [0; 12];
    b.read_exact(&mut hello).await.unwrap();
    b.write_all(&hello).await.unwrap();
    let mut types = [0; 2];
    b.read_exact(&mut types).await.unwrap();
    assert_eq!(
        types,
        [1, 1],
        "the browser must not be asked for a password"
    );
    b.write_u8(1).await.unwrap();
    assert_eq!(b.read_u32().await.unwrap(), 0);
    b.write_u8(1).await.unwrap();
    let size = (b.read_u16().await.unwrap(), b.read_u16().await.unwrap());
    let mut rest = [0; 16];
    b.read_exact(&mut rest).await.unwrap();
    let mut name = vec![0; b.read_u32().await.unwrap() as usize];
    b.read_exact(&mut name).await.unwrap();
    size
}

const WHOLE: [u8; 10] = [3, 0, 0, 0, 0, 0, 3, 32, 1, 224];

fn touch((x, y): (u16, u16), down: bool) -> Vec<u8> {
    let mut m = vec![5, u8::from(down)];
    m.extend(x.to_be_bytes());
    m.extend(y.to_be_bytes());
    m
}

/// Reads one whole picture and returns the colour of a point.
async fn picture(b: &mut DuplexStream, at: (usize, usize)) -> [u8; 3] {
    b.write_all(&WHOLE).await.unwrap();
    let mut head = [0; 16];
    b.read_exact(&mut head).await.unwrap();
    assert_eq!(&head[..4], [0, 0, 0, 1]);
    assert_eq!(&head[4..], [0, 0, 0, 0, 3, 32, 1, 224, 0, 0, 0, 0]);
    let mut px = vec![0; 800 * 480 * 4];
    b.read_exact(&mut px).await.unwrap();
    let i = (at.1 * 800 + at.0) * 4;
    [px[i + 2], px[i + 1], px[i]]
}

struct Open {
    browser: DuplexStream,
    stop: Option<oneshot::Sender<()>>,
    end: JoinHandle<End>,
}

async fn open(sim: &VncSim, control: bool, idle: Duration) -> Open {
    let (stream, info) = connect(&target(sim, Some(PASSWORD))).await.unwrap();
    let (mut ours, mut browser) = duplex(64 * 1024);
    let (stop, stopped) = oneshot::channel::<()>();
    let end = tokio::spawn(async move {
        greet(&mut ours, &info).await.unwrap();
        let session = Session { control, idle };
        relay(ours, stream, session, None, async {
            let _ = stopped.await;
        })
        .await
    });
    assert_eq!(browser_login(&mut browser).await, (800, 480));
    Open {
        browser,
        stop: Some(stop),
        end,
    }
}

async fn until(what: &str, check: impl Fn() -> bool) {
    for _ in 0..200 {
        if check() {
            return;
        }
        sleep(Duration::from_millis(10)).await;
    }
    panic!("never happened: {what}");
}

const LONG: Duration = Duration::from_secs(60);

#[tokio::test]
async fn every_kind_of_login_works() {
    let cases: [fn(&mut PanelOptions); 7] = [
        |_| {},
        |o| o.version = (3, 3),
        |o| o.version = (3, 7),
        |o| o.version = (4, 1),
        |o| o.guard = Guard::None,
        |o| (o.guard, o.version) = (Guard::None, (3, 7)),
        |o| o.guard = Guard::SiemensTight,
    ];
    for (i, case) in cases.into_iter().enumerate() {
        let sim = panel(case).await;
        let (_stream, info) = connect(&target(&sim, Some(PASSWORD)))
            .await
            .unwrap_or_else(|e| panic!("case {i}: {e}"));
        let ScreenInfo {
            width,
            height,
            name,
            open,
            ..
        } = info;
        assert_eq!((width, height, name.as_str()), (800, 480, "Dolum paneli"));
        assert_eq!(open, sim.device.options.guard == Guard::None, "case {i}");
    }
}

#[tokio::test]
async fn refused_logins_say_why() {
    let sim = panel(|_| {}).await;
    assert!(matches!(
        connect(&target(&sim, Some("wrong"))).await,
        Err(VncError::WrongPassword)
    ));
    assert!(matches!(
        connect(&target(&sim, None)).await,
        Err(VncError::PasswordNeeded)
    ));
    assert!(matches!(
        connect(&target(&sim, Some(""))).await,
        Err(VncError::PasswordNeeded)
    ));

    let sim = panel(|o| o.guard = Guard::EncryptedOnly).await;
    match connect(&target(&sim, Some(PASSWORD))).await {
        Err(VncError::Security(offered)) => assert_eq!(offered, [19]),
        other => panic!("{other:?}"),
    }

    let sim = panel(|o| o.max_clients = 1).await;
    let _first = connect(&target(&sim, Some(PASSWORD))).await.unwrap();
    match connect(&target(&sim, Some(PASSWORD))).await {
        Err(VncError::Refused(why)) => assert_eq!(why, "too many clients"),
        other => panic!("{other:?}"),
    }

    sim.switch_off();
    let is_free = || std::net::TcpListener::bind(sim.addr).is_ok();
    until("the port is closed", is_free).await;
    match connect(&target(&sim, Some(PASSWORD))).await {
        Err(VncError::Unreachable(e)) => {
            assert_eq!(e.kind(), std::io::ErrorKind::ConnectionRefused)
        }
        other => panic!("{other:?}"),
    }
    sim.switch_on().unwrap();
    connect(&target(&sim, Some(PASSWORD))).await.unwrap();
}

#[tokio::test]
async fn something_else_on_the_port_is_recognised() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut s, _) = listener.accept().await.unwrap();
        s.write_all(b"SSH-2.0-OpenSSH_9.6\r\n").await.unwrap();
        // Then silence.
        let (_s, _) = listener.accept().await.unwrap();
        sleep(LONG).await;
    });
    let t = Target {
        host: "127.0.0.1".into(),
        port,
        password: None,
        timeout: Duration::from_millis(300),
    };
    assert!(matches!(connect(&t).await, Err(VncError::NotVnc(_))));
    assert!(matches!(connect(&t).await, Err(VncError::Timeout)));
}

#[tokio::test]
async fn a_viewer_sees_the_screen_but_cannot_press() {
    let sim = panel(|_| {}).await;
    let mut o = open(&sim, false, LONG).await;
    let running = sim.device.machine.lock().unwrap().running;
    assert!(running);
    o.browser
        .write_all(&touch(middle(STOP), true))
        .await
        .unwrap();
    o.browser
        .write_all(&touch(middle(STOP), false))
        .await
        .unwrap();
    o.browser
        .write_all(&[4, 1, 0, 0, 0, 0, 0, 65])
        .await
        .unwrap();
    // The picture arrives after the presses, so the panel had its chance to see them.
    assert_eq!(picture(&mut o.browser, (5, 5)).await, [0x33, 0x56, 0x6F]);
    assert!(sim.device.inputs.lock().unwrap().is_empty());
    assert!(sim.device.machine.lock().unwrap().running);
    drop(o.browser);
    assert_eq!(o.end.await.unwrap(), End::Browser);
    until("the panel is free again", || sim.device.clients() == 0).await;
}

#[tokio::test]
async fn a_controller_operates_the_panel() {
    let sim = panel(|_| {}).await;
    let mut o = open(&sim, true, LONG).await;
    for (button, running) in [(STOP, false), (START, true)] {
        o.browser
            .write_all(&touch(middle(button), true))
            .await
            .unwrap();
        o.browser
            .write_all(&touch(middle(button), false))
            .await
            .unwrap();
        until("the button works", || {
            sim.device.machine.lock().unwrap().running == running
        })
        .await;
    }
    o.stop.take().unwrap().send(()).unwrap();
    assert_eq!(o.end.await.unwrap(), End::Stopped);
}

#[tokio::test]
async fn a_lost_browser_lets_go_of_the_jog_button() {
    let sim = panel(|_| {}).await;
    sim.device.machine.lock().unwrap().running = false;
    let mut o = open(&sim, true, LONG).await;
    o.browser
        .write_all(&touch(middle(JOG), true))
        .await
        .unwrap();
    until("jogging", || sim.device.machine.lock().unwrap().jog).await;
    drop(o.browser);
    assert_eq!(o.end.await.unwrap(), End::Browser);
    until("released", || !sim.device.machine.lock().unwrap().jog).await;
    let (x, y) = middle(JOG);
    let last = sim.device.inputs.lock().unwrap().last().copied();
    assert_eq!(last, Some(Input::Touch { x, y, buttons: 0 }));
}

#[tokio::test]
async fn control_ends_after_a_while_without_input() {
    let sim = panel(|_| {}).await;
    let mut o = open(&sim, true, Duration::from_millis(300)).await;
    // Asking for pictures does not count as using the panel.
    let end = timeout(Duration::from_secs(3), async {
        loop {
            if o.browser.write_all(&WHOLE).await.is_err() {
                break;
            }
            sleep(Duration::from_millis(50)).await;
            if o.end.is_finished() {
                break;
            }
            let mut sink = vec![0; 1 << 16];
            let _ = timeout(Duration::from_millis(20), o.browser.read(&mut sink)).await;
        }
        o.end.await.unwrap()
    })
    .await
    .unwrap();
    assert_eq!(end, End::Idle);
}

#[tokio::test]
async fn an_unknown_message_or_a_dead_panel_ends_the_session() {
    let sim = panel(|_| {}).await;
    let mut o = open(&sim, true, LONG).await;
    o.browser.write_all(&[250, 0, 1, 2]).await.unwrap();
    assert_eq!(o.end.await.unwrap(), End::Misuse("unknown message"));

    let o = open(&sim, true, LONG).await;
    sim.switch_off();
    assert_eq!(o.end.await.unwrap(), End::Panel);
}

#[tokio::test]
async fn a_recording_shows_the_same_picture_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session.rfb");
    let sim = panel(|_| {}).await;
    let (stream, info) = connect(&target(&sim, Some(PASSWORD))).await.unwrap();
    let (mut ours, mut browser) = duplex(64 * 1024);
    let file = path.clone();
    let session = tokio::spawn(async move {
        greet(&mut ours, &info).await.unwrap();
        let mut recorder = Recorder::create(&file, &info).await.unwrap();
        let session = Session {
            control: true,
            idle: LONG,
        };
        let end = relay(
            ours,
            stream,
            session,
            Some(&mut recorder),
            std::future::pending(),
        )
        .await;
        (end, recorder.finish().await)
    });
    browser_login(&mut browser).await;
    let live = picture(&mut browser, (100, 420)).await;
    drop(browser);
    let (end, (size, complete)) = session.await.unwrap();
    assert_eq!((end, complete), (End::Browser, true));
    assert_eq!(size, std::fs::metadata(&path).unwrap().len());

    let (ours, mut browser) = duplex(64 * 1024);
    let file = path.clone();
    let playing = tokio::spawn(async move { replay(ours, &file, 1.0).await });
    assert_eq!(browser_login(&mut browser).await, (800, 480));
    assert_eq!(picture(&mut browser, (100, 420)).await, live);
    assert_eq!(playing.await.unwrap().unwrap(), End::Panel);

    // A file that was cut off by a power failure still plays up to that point.
    let whole = std::fs::read(&path).unwrap();
    std::fs::write(&path, &whole[..whole.len() - 1000]).unwrap();
    let (ours, mut browser) = duplex(64 * 1024);
    let file = path.clone();
    let playing = tokio::spawn(async move { replay(ours, &file, 1.0).await });
    browser_login(&mut browser).await;
    tokio::io::copy(&mut browser, &mut tokio::io::sink())
        .await
        .unwrap();
    assert_eq!(playing.await.unwrap().unwrap(), End::Panel);
    std::fs::write(&path, b"something else").unwrap();
    assert!(replay(duplex(64).0, &path, 1.0).await.is_err());
}
