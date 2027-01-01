use std::net::{Ipv4Addr, SocketAddr};

use session_postgres::PgConnectOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinHandle;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Relay,
    /// Discards what both sides send.
    Silence,
    /// Discards what the server sends.
    HoldResponses,
    /// Closes every connection, old or new.
    Refuse,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    ToServer,
    ToClient,
}

/// A TCP intermediary between the API and PostgreSQL.
///
/// A connection that has lost data never relays again: after `relay`, only new ones work.
pub struct Proxy {
    address: SocketAddr,
    mode: watch::Sender<Mode>,
    server: JoinHandle<()>,
}

impl Proxy {
    pub async fn start(database: &PgConnectOptions) -> Self {
        use Direction::{ToClient, ToServer};

        let target = (database.get_host().to_owned(), database.get_port());
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await;
        let listener = listener.expect("find a port");
        let address = listener.local_addr().expect("read the address");
        let (mode, observed) = watch::channel(Mode::Relay);
        let server = tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                if *observed.borrow() == Mode::Refuse {
                    continue;
                }
                let Ok(server) = TcpStream::connect(target.clone()).await else {
                    continue;
                };
                let (from_client, to_client) = client.into_split();
                let (from_server, to_server) = server.into_split();
                tokio::spawn(relay(from_client, to_server, observed.clone(), ToServer));
                tokio::spawn(relay(from_server, to_client, observed.clone(), ToClient));
            }
        });
        Self {
            address,
            mode,
            server,
        }
    }

    /// The same database through the intermediary.
    pub fn options(&self, database: &PgConnectOptions) -> PgConnectOptions {
        let database = database.clone().host("127.0.0.1");
        database.port(self.address.port())
    }

    pub fn relay(&self) {
        self.mode.send_replace(Mode::Relay);
    }

    pub fn silence(&self) {
        self.mode.send_replace(Mode::Silence);
    }

    pub fn hold_responses(&self) {
        self.mode.send_replace(Mode::HoldResponses);
    }

    pub fn refuse(&self) {
        self.mode.send_replace(Mode::Refuse);
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.server.abort();
    }
}

async fn refused(mode: &mut watch::Receiver<Mode>) {
    let _ = mode.wait_for(|mode| *mode == Mode::Refuse).await;
}

async fn relay(
    mut from: OwnedReadHalf,
    mut to: OwnedWriteHalf,
    mut mode: watch::Receiver<Mode>,
    direction: Direction,
) {
    let mut buffer = [0; 8192];
    let mut lost = false;
    loop {
        let read = tokio::select! {
            read = from.read(&mut buffer) => read,
            () = refused(&mut mode) => return,
        };
        let length = match read {
            Ok(length) if length > 0 => length,
            _ => return,
        };
        lost |= match *mode.borrow() {
            Mode::Relay => false,
            Mode::Silence | Mode::Refuse => true,
            Mode::HoldResponses => direction == Direction::ToClient,
        };
        if !lost && to.write_all(&buffer[..length]).await.is_err() {
            return;
        }
    }
}
