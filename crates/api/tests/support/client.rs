use std::io;
use std::net::SocketAddr;

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

/// Sends a request without a body and returns the connection, with the response still unread.
pub async fn send(
    address: SocketAddr,
    method: &str,
    path: &str,
    reference: Option<&str>,
) -> io::Result<TcpStream> {
    let mut stream = TcpStream::connect(address).await?;
    let reference = reference.map(|value| format!("Example-Session-Reference: {value}\r\n"));
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n{}\r\n",
        reference.unwrap_or_default(),
    );
    stream.write_all(request.as_bytes()).await?;
    Ok(stream)
}

pub async fn request(
    address: SocketAddr,
    method: &str,
    path: &str,
    reference: Option<&str>,
) -> io::Result<Reply> {
    let mut stream = send(address, method, path, reference).await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    let (head, body) = response.split_once("\r\n\r\n").unwrap_or_default();
    let status = head.split(' ').nth(1).and_then(|code| code.parse().ok());
    Ok(Reply {
        status: status.ok_or(io::ErrorKind::InvalidData)?,
        body: serde_json::from_str(body).unwrap_or_default(),
    })
}
