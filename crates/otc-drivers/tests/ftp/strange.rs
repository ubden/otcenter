//! A file server that does not keep to the rules. It does the usual, except for what a
//! test replaces.

use std::{
    io,
    sync::{Arc, Mutex},
    time::Instant,
};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
    time::{advance, pause, resume, sleep},
};

use super::*;

#[derive(Clone, Copy)]
enum Flow {
    Once(&'static [u8]),
    /// As much as anybody takes.
    Endless,
    /// A byte now and then, and no end.
    Drip,
}

#[derive(Clone, Copy)]
struct Odd {
    /// Replies by the verb they answer.
    replies: &'static [(&'static str, &'static str)],
    data: Flow,
}

const USUAL: Odd = Odd {
    replies: &[],
    data: Flow::Once(b""),
};

struct Server {
    ep: Endpoint,
    seen: Arc<Mutex<Vec<String>>>,
    calls: Arc<Mutex<usize>>,
    task: JoinHandle<()>,
}

impl Server {
    async fn start(odd: Odd) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let ep = endpoint(listener.local_addr().unwrap().port());
        let (seen, calls) = (Arc::default(), Arc::default());
        let (log, count): (Arc<Mutex<Vec<String>>>, Arc<Mutex<usize>>) = (seen, calls);
        let (seen, calls) = (log.clone(), count.clone());
        let task = tokio::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.unwrap();
                *count.lock().unwrap() += 1;
                let _ = serve(stream, odd, &log).await;
            }
        });
        Self {
            ep,
            seen,
            calls,
            task,
        }
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    fn calls(&self) -> usize {
        *self.calls.lock().unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(stream: TcpStream, odd: Odd, log: &Mutex<Vec<String>>) -> io::Result<()> {
    let (from, mut to) = stream.into_split();
    let mut lines = BufReader::new(from).lines();
    let reply_to = |verb: &str| {
        let found = odd.replies.iter().find(|(v, _)| *v == verb);
        found.map(|(_, reply)| *reply)
    };
    let greeting = reply_to("").unwrap_or("220 NJ501-1500 FTP server ready.\r\n");
    to.write_all(greeting.as_bytes()).await?;
    if greeting.is_empty() {
        return Ok(());
    }
    let mut data = None;
    while let Some(line) = lines.next_line().await? {
        log.lock().unwrap().push(line.clone());
        let verb = line.split(' ').next().unwrap_or("");
        let reply = match (reply_to(verb), verb) {
            (Some(reply), _) => reply.to_owned(),
            (None, "USER") => "331 Password required.\r\n".into(),
            (None, "PASS") => "230 User logged in.\r\n".into(),
            (None, "PASV") => {
                let open = TcpListener::bind("127.0.0.1:0").await?;
                let [high, low] = open.local_addr()?.port().to_be_bytes();
                data = Some(open);
                format!("227 Entering Passive Mode (127,0,0,1,{high},{low})\r\n")
            }
            (None, "LIST" | "NLST" | "RETR") => {
                to.write_all(b"150 Opening connection.\r\n").await?;
                if let Some(open) = data.take() {
                    pour(open.accept().await?.0, odd.data).await;
                }
                "226 Closing data connection.\r\n".into()
            }
            (None, _) => "200 Command successful.\r\n".into(),
        };
        to.write_all(reply.as_bytes()).await?;
    }
    Ok(())
}

/// Until the driver has enough.
async fn pour(mut out: TcpStream, flow: Flow) {
    match flow {
        Flow::Once(bytes) => {
            let _ = out.write_all(bytes).await;
        }
        Flow::Endless => while out.write_all(&[b'x'; 4096]).await.is_ok() {},
        Flow::Drip => {
            while out.write_all(b"x").await.is_ok() {
                sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

#[tokio::test]
async fn a_farewell_is_no_consent() {
    // A GOT2000 that gives up on a session says this, and its code looks like success.
    const BYE: &str = "221 You could at least say goodbye.\r\n";
    for odd in [
        &[("PASS", BYE)][..],
        &[("gtrd", BYE)],
        &[("TYPE", BYE)],
        &[("CWD", BYE)],
        &[("PASV", BYE)],
        &[("LIST", BYE)],
    ] {
        let server = Server::start(Odd {
            replies: odd,
            ..USUAL
        })
        .await;
        let ep = server.ep.clone().with_option("panel", "got2000");
        let r = capture(&HMI, &ep).await;
        assert!(matches!(r, Err(DriverError::Io(_))), "{odd:?} {r:?}");
        let last = server.seen().pop().unwrap();
        assert!(last.starts_with(odd[0].0), "{last} came after the farewell");
    }
}

#[tokio::test]
async fn a_flood_and_a_trickle_come_to_an_end() {
    const SHORT: FtpDriver = FtpDriver(&[Profile {
        longest: Duration::from_secs(1),
        ..OMRON
    }]);
    for data in [Flow::Endless, Flow::Drip] {
        let server = Server::start(Odd { data, ..USUAL }).await;
        let start = Instant::now();
        let r = capture(&SHORT, &server.ep).await;
        assert!(r.is_err(), "{r:?}");
        assert!(start.elapsed() < Duration::from_secs(4));
        assert_eq!(server.calls(), 1);
    }
}

#[tokio::test]
async fn a_server_that_hangs_up_is_not_called_again_and_again() {
    // An Omron shuts out a client that connects too often: W506, section 10-2-2.
    let server = Server::start(Odd {
        replies: &[("", "")],
        ..USUAL
    })
    .await;
    for _ in 0..10 {
        assert!(QUICK_OMRON.health(&server.ep).await.is_err());
    }
    assert_eq!(server.calls(), 2, "one failure may be bad luck");
    pass(500).await;
    assert!(QUICK_OMRON.health(&server.ep).await.is_err());
    assert_eq!(server.calls(), 2);
    pass(200).await;
    for _ in 0..10 {
        assert!(QUICK_OMRON.health(&server.ep).await.is_err());
    }
    assert_eq!(server.calls(), 3);
    QUICK_OMRON.try_again(&server.ep).await;
    assert!(QUICK_OMRON.health(&server.ep).await.is_err());
    assert_eq!(server.calls(), 4, "a person may look at once");
}

#[tokio::test]
async fn a_well_server_is_visited_every_ten_minutes() {
    let (sim, ep) = start(FtpDevice::nj501()).await;
    for (seconds, sessions) in [(0, 1), (500, 1), (200, 2), (500, 2)] {
        pass(seconds).await;
        QUICK_OMRON.health(&ep).await.unwrap();
        assert_eq!(sim.device.state().sessions, sessions);
    }
}

async fn pass(seconds: u64) {
    pause();
    advance(Duration::from_secs(seconds)).await;
    resume();
}
