//! The examples in section 4 of the protocol note, byte by byte in both directions.

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};

use super::*;

enum Step {
    /// What has to arrive, and the answer to it.
    Line(&'static [u8], &'static [u8]),
    /// `PASV`; the answer names a port that opens for the next transfer.
    Passive,
    /// A command that is answered over the data connection.
    Transfer(&'static [u8], &'static [u8]),
}

use Step::{Line, Passive, Transfer};

async fn expect(stream: &mut TcpStream, wanted: &[u8]) {
    let mut got = vec![0; wanted.len()];
    stream.read_exact(&mut got).await.unwrap();
    assert_eq!(
        String::from_utf8_lossy(&got),
        String::from_utf8_lossy(wanted)
    );
    assert_eq!(got, wanted);
}

async fn script(greeting: &'static [u8], steps: Vec<Step>) -> (JoinHandle<()>, Endpoint) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ep = endpoint(listener.local_addr().unwrap().port());
    let task = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        stream.write_all(greeting).await.unwrap();
        let mut data = None;
        for step in steps {
            match step {
                Line(wanted, answer) => {
                    expect(&mut stream, wanted).await;
                    stream.write_all(answer).await.unwrap();
                }
                Passive => {
                    expect(&mut stream, b"PASV\r\n").await;
                    let open = TcpListener::bind("127.0.0.1:0").await.unwrap();
                    let [high, low] = open.local_addr().unwrap().port().to_be_bytes();
                    let answer = format!("227 Entering Passive Mode (127,0,0,1,{high},{low}).\r\n");
                    stream.write_all(answer.as_bytes()).await.unwrap();
                    data = Some(open);
                }
                Transfer(wanted, bytes) => {
                    expect(&mut stream, wanted).await;
                    stream.write_all(b"150 Opening\r\n").await.unwrap();
                    let (mut out, _) = data.take().unwrap().accept().await.unwrap();
                    out.write_all(bytes).await.unwrap();
                    drop(out);
                    stream
                        .write_all(b"226 Transfer complete.\r\n")
                        .await
                        .unwrap();
                }
            }
        }
        let mut rest = vec![];
        stream.read_to_end(&mut rest).await.unwrap();
        assert_eq!(rest, b"", "nothing more was sent");
    });
    (task, ep)
}

const CARD: &[u8] = b"-rw-r--r--   1 root     root            4 Dec 20 22:00 NJBackup.dat\r\n";
const USER: &[u8] = &[
    0x55, 0x53, 0x45, 0x52, 0x20, 0x6F, 0x74, 0x63, 0x2D, 0x6F, 0x6B, 0x75, 0x0D, 0x0A,
];

/// The session of the note. `last` is the list after the file was read.
fn omron_session(last: &'static [u8]) -> Vec<Step> {
    vec![
        Line(USER, b"331 Password required for otc-oku.\r\n"),
        Line(
            b"PASS Gizli parola 1\r\n",
            b"230 User otc-oku logged in.\r\n",
        ),
        Line(b"TYPE I\r\n", b"200 Type set to I.\r\n"),
        Line(b"CWD /MEMCARD1\r\n", b"250 CWD command successful.\r\n"),
        Passive,
        Transfer(b"LIST\r\n", CARD),
        // Unchanged after the wait, so it is complete.
        Passive,
        Transfer(b"LIST\r\n", CARD),
        Passive,
        Transfer(b"RETR NJBackup.dat\r\n", &[0x00, 0x0A, 0x0D, 0xFF]),
        Passive,
        Transfer(b"LIST\r\n", last),
        Line(b"QUIT\r\n", b"221 Goodbye.\r\n"),
    ]
}

#[tokio::test]
async fn the_session_with_an_omron() {
    let greeting = b"220 NJ501-1500 FTP server ready.\r\n";
    let (task, ep) = script(greeting, omron_session(CARD)).await;
    let backup = capture(&QUICK_OMRON, &ep).await.unwrap();
    task.await.unwrap();
    assert_eq!(backup.identity.model.as_deref(), Some("NJ501-1500"));
    assert_eq!(backup.artifacts.len(), 1);
    assert_eq!(backup.artifacts[0].path, "MEMCARD1/NJBackup.dat");
    assert_eq!(backup.artifacts[0].bytes, [0x00, 0x0A, 0x0D, 0xFF]);

    // Of the same size, but written again a minute later.
    let newer = b"-rw-r--r--   1 root     root            4 Dec 20 22:01 NJBackup.dat\r\n";
    let (task, ep) = script(greeting, omron_session(newer)).await;
    let r = capture(&QUICK_OMRON, &ep).await;
    task.await.unwrap();
    assert!(
        matches!(&r, Err(DriverError::Precondition(text)) if text.contains("were changed")),
        "{r:?}"
    );
}

#[tokio::test]
async fn the_replies_of_a_got2000() {
    let steps = vec![
        Line(USER, b"331 Password required.\r\n"),
        Line(b"PASS Gizli parola 1\r\n", b"230 User logged in.\r\n"),
        Line(b"gtrd\r\n", b"200 OK\r\n"),
        Line(b"TYPE I\r\n", b"200 TYPE is now BINARY.\r\n"),
        Line(b"QUIT\r\n", b"221 Goodbye.\r\n"),
    ];
    let (task, ep) = script(b"220 GOT2000 FTP server ready.\r\n", steps).await;
    HMI.health(&ep.with_option("panel", "got2000"))
        .await
        .unwrap();
    task.await.unwrap();

    let refused = vec![
        Line(USER, b"331 Password required.\r\n"),
        Line(b"PASS Gizli parola 1\r\n", b"530 Not logged in.\r\n"),
        Line(b"QUIT\r\n", b"221 Goodbye.\r\n"),
    ];
    let (task, ep) = script(b"220 GOT2000 FTP server ready.\r\n", refused).await;
    let r = HMI.health(&ep.with_option("panel", "got2000")).await;
    assert_eq!(r.unwrap_err(), DriverError::Auth);
    task.await.unwrap();
}

#[tokio::test]
async fn a_full_server_is_told_from_a_wrong_password() {
    for (greeting, panel) in [
        (&b"530 FTP server busy, Goodbye.\r\n"[..], ""),
        (
            b"421 Session limit reached, closing control connection\r\n",
            "got2000",
        ),
    ] {
        let (task, ep) = script(greeting, vec![]).await;
        let r = match panel {
            "" => QUICK_OMRON.health(&ep).await,
            panel => HMI.health(&ep.with_option("panel", panel)).await,
        };
        assert!(
            matches!(&r, Err(DriverError::Precondition(text)) if text.contains("in use")),
            "{r:?}"
        );
        // It may still say goodbye, but nothing else.
        let _ = task.await;
    }
}
