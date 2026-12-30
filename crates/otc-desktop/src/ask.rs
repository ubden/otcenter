//! Asks the address of the server who is there.

use std::{
    io::{self, ErrorKind, Read, Write},
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use serde::Deserialize;

use crate::decide::Answer;

/// Windows tries a closed port again for two seconds, although this computer answers at once.
const CONNECT: Duration = Duration::from_millis(400);
const PATIENCE: Duration = Duration::from_secs(3);
const LARGEST: usize = 64 << 10;

pub fn ask(server: SocketAddr) -> Answer {
    let Ok(stream) = TcpStream::connect_timeout(&server, CONNECT) else {
        return Answer::Nobody;
    };
    match talk(stream, server) {
        Ok(reply) if is_otcenter(&reply) => Answer::OtCenter,
        Ok(reply) if reply.is_empty() => Answer::Silent,
        Ok(_) => Answer::Other,
        // A server that is just ending.
        Err(_) => Answer::Silent,
    }
}

fn talk(mut stream: TcpStream, server: SocketAddr) -> io::Result<Vec<u8>> {
    let begun = Instant::now();
    stream.set_write_timeout(Some(PATIENCE))?;
    // `write!` would send it in pieces.
    let question = format!(
        "GET /api/v1/state HTTP/1.1\r\nHost: {server}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(question.as_bytes())?;
    let mut reply = Vec::new();
    let mut part = [0; 4096];
    while reply.len() < LARGEST {
        let Some(left) = PATIENCE.checked_sub(begun.elapsed()) else {
            break;
        };
        stream.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        match stream.read(&mut part) {
            Ok(0) => break,
            Ok(n) => reply.extend_from_slice(&part[..n]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => break,
            Err(_) if !reply.is_empty() => break,
            Err(e) => return Err(e),
        }
    }
    Ok(reply)
}

/// The part of the state that every version has.
#[derive(Deserialize)]
struct State {
    #[serde(rename = "version")]
    _version: String,
    #[serde(rename = "setup_needed")]
    _setup_needed: bool,
}

fn is_otcenter(reply: &[u8]) -> bool {
    let Some(end) = reply.windows(4).position(|w| w == b"\r\n\r\n") else {
        return false;
    };
    let ok = reply.starts_with(b"HTTP/1.1 200");
    ok && serde_json::from_slice::<State>(&reply[end + 4..]).is_ok()
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
        thread,
    };

    use super::*;

    /// A server for one question.
    fn serve(reply: &'static str) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            // Closing it before everything is read would throw the reply away.
            let lines = BufReader::new(&stream).lines().map(Result::unwrap);
            let question: Vec<_> = lines.take_while(|line| !line.is_empty()).collect();
            assert!(question.contains(&format!("Host: {address}")));
            stream.write_all(reply.as_bytes()).unwrap();
        });
        address
    }

    #[test]
    fn knows_otcenter_from_others() {
        let ours = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n\
            {\"version\":\"0.1.0\",\"setup_needed\":true,\"user\":null,\"demo\":false}";
        assert_eq!(ask(serve(ours)), Answer::OtCenter);
        for other in [
            "HTTP/1.1 404 Not Found\r\n\r\n",
            "HTTP/1.1 200 OK\r\n\r\n<html>",
            "HTTP/1.1 200 OK\r\n\r\n{\"version\":\"9\"}",
            "SSH-2.0-OpenSSH_9.5\r\n",
        ] {
            assert_eq!(ask(serve(other)), Answer::Other, "{other}");
        }
    }

    #[test]
    fn silence_is_not_an_empty_address() {
        assert_eq!(ask(serve("")), Answer::Silent);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        // Nobody accepts: like the server while it opens its data.
        assert_eq!(ask(address), Answer::Silent);
        drop(listener);
        assert_eq!(ask(address), Answer::Nobody);
    }
}
