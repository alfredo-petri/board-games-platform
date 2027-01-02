use std::future::pending;
use std::io;

use axum::Router;
use axum::serve::Listener;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};

use crate::support::{Reply, SESSION};

/// A PUT over HTTP in memory, whose body ends only when the test says so.
///
/// Without a socket there is no input for the paused clock to overtake. Dropping it disconnects
/// the client.
pub struct Upload {
    stream: DuplexStream,
    received: Vec<u8>,
}

impl Upload {
    /// Sends the headers and leaves the body pending.
    pub async fn start(app: &Router, references: &[&str]) -> Self {
        let (mut stream, server) = duplex(65_536);
        let app = app.clone();
        tokio::spawn(async move {
            let _ = axum::serve(Single(Some(server)), app).await;
        });
        let mut head = format!("PUT {SESSION} HTTP/1.1\r\nHost: localhost\r\n");
        for reference in references {
            head.push_str(&format!("Example-Session-Reference: {reference}\r\n"));
        }
        head.push_str("Transfer-Encoding: chunked\r\n\r\n");
        let sent = stream.write_all(head.as_bytes()).await;
        sent.expect("send the headers");
        Self {
            stream,
            received: Vec::new(),
        }
    }

    /// Sends headers that announce a body of this length and nothing of it.
    pub async fn announce(app: &Router, reference: &str, length: usize) -> Self {
        let (mut stream, server) = duplex(65_536);
        let app = app.clone();
        tokio::spawn(async move {
            let _ = axum::serve(Single(Some(server)), app).await;
        });
        let mut head = format!("PUT {SESSION} HTTP/1.1\r\nHost: localhost\r\n");
        head.push_str(&format!("Example-Session-Reference: {reference}\r\n"));
        head.push_str(&format!("Content-Length: {length}\r\n\r\n"));
        let sent = stream.write_all(head.as_bytes()).await;
        sent.expect("send the headers");
        Self {
            stream,
            received: Vec::new(),
        }
    }

    pub async fn send_byte(&mut self) {
        let sent = self.stream.write_all(b"1\r\na\r\n").await;
        sent.expect("send a byte of the body");
    }

    /// Fails if the server has already closed the connection.
    pub async fn end(&mut self) -> io::Result<()> {
        self.stream.write_all(b"0\r\n\r\n").await
    }

    /// Waits for the whole response. Giving up the wait loses nothing.
    pub async fn reply(&mut self) -> Reply {
        loop {
            if let Some(reply) = parse(&self.received) {
                return reply;
            }
            let read = self.stream.read_buf(&mut self.received).await;
            let length = read.expect("read the response");
            assert!(length > 0, "the connection closed without a response");
        }
    }
}

/// A listener with a single connection.
struct Single(Option<DuplexStream>);

impl Listener for Single {
    type Io = DuplexStream;
    type Addr = ();

    async fn accept(&mut self) -> (DuplexStream, ()) {
        match self.0.take() {
            Some(stream) => (stream, ()),
            None => pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<()> {
        Ok(())
    }
}

/// Nothing until the response is complete. The API gives the length of every body.
fn parse(received: &[u8]) -> Option<Reply> {
    let text = str::from_utf8(received).ok()?;
    let (head, body) = text.split_once("\r\n\r\n")?;
    let mut lines = head.split("\r\n");
    let status: u16 = lines.next()?.split(' ').nth(1)?.parse().ok()?;
    let fields = lines.filter_map(|line| line.split_once(':'));
    let headers: Vec<(String, String)> = fields
        .map(|(name, value)| (name.to_lowercase(), value.trim().to_owned()))
        .collect();
    let mut fields = headers.iter();
    let (_, length) = fields.find(|(name, _)| name == "content-length")?;
    let length: usize = length.parse().ok()?;
    let body = body.get(..length)?;
    Some(Reply {
        status,
        body: serde_json::from_str(body).unwrap_or_default(),
        headers,
    })
}
