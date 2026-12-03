//! Helpers for tests that need a real PostgreSQL (the local compose `db`).
//!
//! Each test gets its own throwaway database, created from DATABASE_URL and dropped at the end, so that test data
//! never stays in a table that someone else uses. A test that panics leaves its database behind. The next test run
//! drops every database of this kind that is older than one hour.

#![allow(dead_code)]

use std::time::{SystemTime, UNIX_EPOCH};

use lagaligo_backend::{AppState, import, manuscript, migrate, router};
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

pub const FIXTURE: &str = include_str!("../fixtures/lexicon_small.jsonl");

const PREFIX: &str = "lagaligo_test_";
static SERIAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub struct TestDb {
    pub pool: PgPool,
    admin: PgPool,
    name: String,
    pub url: String,
}

fn database_url() -> String {
    // A missing variable fails the test on purpose, so a skipped database test never looks like a pass.
    std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for this test (use the compose backend-test service)")
}

/// Replaces the database name in a connection URL. The name is made of letters, digits and underscores only.
fn with_database(url: &str, name: &str) -> String {
    let (base, rest) = url.rsplit_once('/').expect("DATABASE_URL has a database name");
    let query = rest.find('?').map(|i| &rest[i..]).unwrap_or("");
    format!("{base}/{name}{query}")
}

impl TestDb {
    pub async fn create() -> TestDb {
        let admin_url = database_url();
        let admin = PgPoolOptions::new().max_connections(2).connect(&admin_url).await.expect("connect admin");

        // Drop databases that an earlier, crashed run left behind (older than one hour).
        let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_secs();
        let old = sqlx::query("SELECT datname FROM pg_database WHERE datname LIKE 'lagaligo\\_test\\_%'")
            .fetch_all(&admin)
            .await
            .expect("list test databases");
        for row in old {
            let name: String = row.get("datname");
            let secs: u64 = name.trim_start_matches(PREFIX).split('_').next().and_then(|s| s.parse().ok()).unwrap_or(u64::MAX);
            if secs.saturating_add(3600) < now {
                let _ = sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))).execute(&admin).await;
            }
        }

        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").subsec_nanos();
        // A counter is part of the name: two tests of one process can start within the same clock tick.
        let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let name = format!("{PREFIX}{now}_{nanos}_{}_{serial}", std::process::id());
        // The name has digits and underscores only, so it is safe as an identifier.
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}"))).execute(&admin).await.expect("create test database");
        let url = with_database(&admin_url, &name);
        let pool = PgPoolOptions::new().max_connections(5).connect(&url).await.expect("connect test database");
        migrate(&pool).await.expect("migrate test database");
        TestDb { pool, admin, name, url }
    }

    pub async fn with_fixture() -> TestDb {
        let db = TestDb::create().await;
        let report = import::run_import_text(&db.pool, FIXTURE, "fixture", false).await.expect("import fixture");
        assert_eq!(report.entries, 10);
        assert_eq!(report.readings, 17);
        db
    }

    pub async fn cleanup(self) {
        self.pool.close().await;
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS {} WITH (FORCE)", self.name)))
            .execute(&self.admin)
            .await
            .expect("drop test database");
        self.admin.close().await;
    }

    /// A fingerprint of all lexicon rows, to prove that nothing changed.
    pub async fn lexicon_checksum(&self) -> String {
        sqlx::query_scalar(
            "SELECT md5(coalesce((SELECT string_agg(e::text, '|' ORDER BY e.id) FROM lexicon_entries e), '') || \
                        coalesce((SELECT string_agg(r::text, '|' ORDER BY r.entry_id, r.ordinal) FROM lexicon_readings r), ''))",
        )
        .fetch_one(&self.pool)
        .await
        .expect("checksum")
    }

    pub async fn count(&self, table: &str) -> i64 {
        // The table name comes from the tests themselves, never from a request.
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}"))).fetch_one(&self.pool).await.expect("count")
    }

    /// Serves the API on a free local port and returns its address.
    pub async fn serve(&self) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr").to_string();
        let app = router(AppState::new(self.pool.clone(), "test-build".into()));
        tokio::spawn(async move {
            axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.expect("serve");
        });
        addr
    }

    /// Like `serve`, with a manuscript page loaded from a folder.
    pub async fn serve_with_manuscript(&self, dir: &std::path::Path) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr").to_string();
        let state = AppState::new(self.pool.clone(), "test-build".into()).with_manuscript(lagaligo_backend::volume::load(dir));
        serve_state(listener, state);
        addr
    }

    /// Serves with the manuscript of a folder and the English files of another folder.
    pub async fn serve_with_english(&self, dir: &std::path::Path, english_dir: &std::path::Path) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr").to_string();
        let volume = lagaligo_backend::volume::load(dir);
        let english = lagaligo_backend::verses_en::load(english_dir, &volume);
        let state = AppState::new(self.pool.clone(), "test-build".into()).with_manuscript(volume).with_english(english);
        serve_state(listener, state);
        addr
    }
    /// Serves with the letters and clips of a folder.
    pub async fn serve_with_letters(&self, dir: &std::path::Path) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr").to_string();
        let state = AppState::new(self.pool.clone(), "test-build".into()).with_letters(lagaligo_backend::letters::load(dir));
        serve_state(listener, state);
        addr
    }
    /// Serves with a manuscript page and the feedback settings.
    pub async fn serve_feedback(&self, dir: &std::path::Path, key: &[u8], trust_client_addr: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr").to_string();
        let state = AppState::new(self.pool.clone(), "test-build".into())
            .with_manuscript(lagaligo_backend::volume::load(dir))
            .with_feedback(lagaligo_backend::feedback::HashKey::new(key.to_vec()), trust_client_addr);
        serve_state(listener, state);
        addr
    }
}

/// One HTTP/1.1 request over a plain socket. Returns the status code and the JSON body (Null when empty).
pub async fn request(addr: &str, method: &str, path: &str, body: Option<&[u8]>) -> (u16, Value) {
    let mut stream = TcpStream::connect(addr).await.expect("connect");
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n");
    if let Some(b) = body {
        head.push_str(&format!("Content-Type: application/json\r\nContent-Length: {}\r\n", b.len()));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await.expect("write head");
    if let Some(b) = body {
        stream.write_all(b).await.expect("write body");
    }
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read");
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").expect("header end");
    let header = String::from_utf8_lossy(&raw[..split]).to_string();
    let mut payload = raw[split + 4..].to_vec();
    let status: u16 = header.split_whitespace().nth(1).and_then(|s| s.parse().ok()).expect("status code");
    if header.to_lowercase().contains("transfer-encoding: chunked") {
        payload = dechunk(&payload);
    }
    if payload.is_empty() {
        return (status, Value::Null);
    }
    (status, serde_json::from_slice(&payload).unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&payload))))
}

fn dechunk(mut data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let line_end = data.windows(2).position(|w| w == b"\r\n").expect("chunk size line");
        let size = usize::from_str_radix(String::from_utf8_lossy(&data[..line_end]).trim(), 16).expect("chunk size");
        data = &data[line_end + 2..];
        if size == 0 {
            return out;
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

pub async fn post_json(addr: &str, path: &str, body: &Value) -> (u16, Value) {
    request(addr, "POST", path, Some(body.to_string().as_bytes())).await
}

/// One GET with request headers. Returns the status, the response headers (lower case, one per line) and the body bytes.
pub async fn get_raw(addr: &str, path: &str, extra_headers: &[(&str, &str)]) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).await.expect("connect");
    let mut head = format!("GET {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n");
    for (name, value) in extra_headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await.expect("write");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read");
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").expect("header end");
    let header = String::from_utf8_lossy(&raw[..split]).to_lowercase();
    let status: u16 = header.split_whitespace().nth(1).and_then(|s| s.parse().ok()).expect("status code");
    let mut payload = raw[split + 4..].to_vec();
    if header.contains("transfer-encoding: chunked") {
        payload = dechunk(&payload);
    }
    (status, header, payload)
}

fn serve_state(listener: TcpListener, state: AppState) {
    let app = router(state);
    tokio::spawn(async move {
        axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.expect("serve");
    });
}

/// One POST with a JSON body and request headers. Returns the status and the JSON body (Null when empty).
pub async fn post_with_headers(addr: &str, path: &str, body: &[u8], extra_headers: &[(&str, &str)]) -> (u16, Value) {
    let mut stream = TcpStream::connect(addr).await.expect("connect");
    let mut head = format!("POST {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n", body.len());
    for (name, value) in extra_headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await.expect("write head");
    stream.write_all(body).await.expect("write body");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read");
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").expect("header end");
    let header = String::from_utf8_lossy(&raw[..split]).to_lowercase();
    let status: u16 = header.split_whitespace().nth(1).and_then(|s| s.parse().ok()).expect("status code");
    let mut payload = raw[split + 4..].to_vec();
    if header.contains("transfer-encoding: chunked") {
        payload = dechunk(&payload);
    }
    if payload.is_empty() {
        return (status, Value::Null);
    }
    (status, serde_json::from_slice(&payload).unwrap_or_else(|e| panic!("not JSON ({e}): {}", String::from_utf8_lossy(&payload))))
}
