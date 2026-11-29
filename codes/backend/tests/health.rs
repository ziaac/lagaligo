//! Full path through HTTP against a real PostgreSQL (the local compose `db`).
//! DATABASE_URL must be set. A missing variable fails the test on purpose, so a skipped
//! database test never looks like a pass.

use lagaligo_backend::{AppState, migrate, router};
use sqlx::postgres::PgPoolOptions;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

async fn get_health(state: AppState) -> (u16, serde_json::Value) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, router(state)).await.expect("serve");
    });

    let mut stream = TcpStream::connect(addr).await.expect("connect");
    stream
        .write_all(b"GET /api/health HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
        .await
        .expect("write");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).await.expect("read");

    let status: u16 = raw
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("status code");
    let body = raw.split("\r\n\r\n").nth(1).expect("body");
    // The server may send chunked encoding; take the JSON object between the outer braces.
    let start = body.find('{').expect("json start");
    let end = body.rfind('}').expect("json end");
    (
        status,
        serde_json::from_str(&body[start..=end]).expect("json"),
    )
}

#[tokio::test]
async fn health_reads_schema_version_from_postgres() {
    let url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for this test (use the compose backend-test service)");
    let pool = PgPoolOptions::new().connect(&url).await.expect("connect db");
    migrate(&pool).await.expect("migrate");
    // Idempotent: running migrations twice must be fine.
    migrate(&pool).await.expect("migrate again");

    let (status, json) = get_health(AppState {
        pool,
        build_id: "test-build".into(),
    })
    .await;

    assert_eq!(status, 200);
    assert_eq!(json["status"], "ok");
    assert_eq!(json["db"], "ok");
    assert_eq!(json["schema_version"], "1");
    assert_eq!(json["build_id"], "test-build");
}

#[tokio::test]
async fn health_returns_503_when_database_is_unreachable() {
    // Port 1 on localhost refuses connections. connect_lazy defers the failure to the query.
    let pool = PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_secs(2))
        .connect_lazy("postgres://nobody:nobody@127.0.0.1:1/none")
        .expect("lazy pool");

    let (status, json) = get_health(AppState {
        pool,
        build_id: "test-build".into(),
    })
    .await;

    assert_eq!(status, 503);
    assert_eq!(json["status"], "db_unavailable");
    assert_eq!(json["db"], "unavailable");
    assert!(json["schema_version"].is_null());
}
