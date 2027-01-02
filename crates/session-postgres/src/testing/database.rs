use std::env;
use std::error::Error;
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use session_core::{PawnColor, Session};
use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection};

static CREATED: AtomicU32 = AtomicU32::new(0);

/// A database of its own for one test, removed when dropped.
pub struct TestDatabase {
    server: PgConnectOptions,
    name: String,
}

impl TestDatabase {
    pub async fn create() -> Self {
        let url = env::var("DATABASE_URL")
            .expect("the database tests need a PostgreSQL server in DATABASE_URL");
        let server: PgConnectOptions = url.parse().expect("DATABASE_URL must be a PostgreSQL URL");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the clock is after 1970");
        let name = format!(
            "bgp_test_{}_{}_{}",
            process::id(),
            now.as_millis(),
            CREATED.fetch_add(1, Ordering::Relaxed),
        );
        execute(&server, format!("CREATE DATABASE {name}"))
            .await
            .expect("create the test database");
        Self { server, name }
    }

    /// With the embedded migrations applied.
    pub async fn migrated() -> Self {
        let database = Self::create().await;
        crate::migrate(&database.options())
            .await
            .expect("migrate the test database");
        database
    }

    pub fn options(&self) -> PgConnectOptions {
        self.server.clone().database(&self.name)
    }

    pub fn url(&self) -> String {
        self.options().to_url_lossy().to_string()
    }

    pub async fn connect(&self) -> PgConnection {
        PgConnection::connect_with(&self.options())
            .await
            .expect("connect to the test database")
    }

    /// Runs statements without parameters.
    pub async fn run(&self, sql: &'static str) {
        let mut connection = self.connect().await;
        sqlx::raw_sql(sql)
            .execute(&mut connection)
            .await
            .expect("run the statements of the test");
        connection.close().await.expect("close the connection");
    }

    /// The first column of the only row, which must be text.
    pub async fn text(&self, sql: &'static str) -> String {
        let mut connection = self.connect().await;
        let text = sqlx::query_scalar(sql)
            .fetch_one(&mut connection)
            .await
            .expect("read a text of the test database");
        connection.close().await.expect("close the connection");
        text
    }

    /// The first column of the only row, which must be a `bigint`.
    pub async fn number(&self, sql: &'static str) -> i64 {
        let mut connection = self.connect().await;
        let number = sqlx::query_scalar(sql)
            .fetch_one(&mut connection)
            .await
            .expect("read a number of the test database");
        connection.close().await.expect("close the connection");
        number
    }

    pub async fn has_table(&self, name: &str) -> bool {
        let mut connection = self.connect().await;
        let found = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
            .bind(name)
            .fetch_one(&mut connection)
            .await
            .expect("look for a table");
        connection.close().await.expect("close the connection");
        found
    }

    pub async fn assert_migrated(&self) {
        assert!(
            self.has_table("example_sessions").await,
            "the initial migration did not create the table example_sessions",
        );
    }

    pub async fn count_sessions(&self) -> i64 {
        self.assert_migrated().await;
        self.number("SELECT count(*) FROM example_sessions").await
    }

    /// Every recorded migration with all its columns.
    pub async fn history(&self) -> String {
        assert!(
            self.has_table("_sqlx_migrations").await,
            "no migration was recorded",
        );
        self.text(
            "SELECT coalesce(string_agg(entry::text, E'\\n' ORDER BY version), '')
             FROM _sqlx_migrations entry",
        )
        .await
    }
}

impl Drop for TestDatabase {
    fn drop(&mut self) {
        let server = self.server.clone();
        let statement = format!("DROP DATABASE {} WITH (FORCE)", self.name);
        // The runtime of the test cannot be blocked from within, so the removal has its own.
        let removal = thread::spawn(move || -> Result<(), Box<dyn Error + Send + Sync>> {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            runtime.block_on(execute(&server, statement))?;
            Ok(())
        });
        let removed = matches!(removal.join(), Ok(Ok(())));
        if !thread::panicking() {
            assert!(removed, "the test database {} was left behind", self.name);
        }
    }
}

async fn execute(server: &PgConnectOptions, statement: String) -> sqlx::Result<()> {
    let mut connection = PgConnection::connect_with(server).await?;
    sqlx::raw_sql(AssertSqlSafe(statement))
        .execute(&mut connection)
        .await?;
    connection.close().await
}

/// Inserts a session outside the adapter, in the transaction of the connection, if any.
pub async fn insert_session(
    connection: &mut PgConnection,
    reference_digest: &[u8],
    session: &Session,
) -> sqlx::Result<()> {
    let pawn_color = match session.state.pawn_color {
        PawnColor::Blue => "blue",
        PawnColor::Green => "green",
        PawnColor::Red => "red",
    };
    sqlx::query(
        "INSERT INTO example_sessions
            (id, reference_digest, name, state, format_version, created_at)
         VALUES ($1, $2, $3, jsonb_build_object('pawnColor', $4::text, 'square', $5::int), $6,
            timestamptz 'epoch' + $7::bigint * interval '1 millisecond')",
    )
    .bind(session.id)
    .bind(reference_digest)
    .bind(&session.name)
    .bind(pawn_color)
    .bind(i32::from(session.state.square))
    .bind(session.format_version)
    .bind(session.created_at_ms)
    .execute(connection)
    .await?;
    Ok(())
}
