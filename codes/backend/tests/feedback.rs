//! POST /api/feedback through a real socket, against a throwaway PostgreSQL database.
//! The client address is simulated with the proxy header and `trust_client_addr`. Each test removes its database,
//! so no test data stays behind.
mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use common::{TestDb, post_with_headers};
use serde_json::{Value, json};
use sqlx::Row;

const KEY: &[u8] = b"a local test key, not a real secret";
static COUNTER: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("lagaligo-feedback-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

/// A folder with the v2 fixture page (invented data), so that a context can be checked.
fn page_dir() -> TempDir {
    let dir = TempDir::new();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manuscript/v2.json");
    std::fs::copy(src, dir.0.join("page.json")).unwrap();
    std::fs::write(dir.0.join("fake.png"), png_header(1000, 1500)).unwrap();
    dir
}

fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/manuscript/vol1")
}

fn entry(kind: &str) -> Value {
    json!({ "kind": kind, "message": "The second word of this line reads differently.", "lang": "en" })
}

async fn send(addr: &str, body: &Value, client: &str) -> (u16, Value) {
    post_with_headers(addr, "/api/feedback", body.to_string().as_bytes(), &[("x-client-addr", client)]).await
}

async fn rows(db: &TestDb) -> Vec<Value> {
    sqlx::query("SELECT row_to_json(f)::text AS row FROM feedback f ORDER BY id")
        .fetch_all(&db.pool)
        .await
        .expect("read feedback")
        .iter()
        .map(|row| serde_json::from_str(&row.get::<String, _>("row")).unwrap())
        .collect()
}

#[track_caller]
fn assert_code(result: &(u16, Value), status: u16, code: &str) {
    assert_eq!(result.0, status, "{:?}", result.1);
    assert_eq!(result.1["error"]["code"], code, "{:?}", result.1);
}

// ---------------------------------------------------------------- stored and read back

#[tokio::test]
async fn every_kind_is_stored_and_read_back() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    for (i, kind) in ["reading", "line_reading", "translation", "suggestion", "other"].iter().enumerate() {
        let result = send(&addr, &entry(kind), &format!("203.0.113.{}", 10 + i)).await;
        assert_eq!(result, (201, json!({ "status": "received" })), "{kind}");
    }
    let stored = rows(&db).await;
    assert_eq!(stored.len(), 5);
    assert_eq!(stored[1]["kind"], "line_reading");
    assert_eq!(stored[1]["message"], "The second word of this line reads differently.");
    assert!(stored[1]["contact"].is_null());
    assert!(stored[1]["page_id"].is_null());
    db.cleanup().await;
}

#[tokio::test]
async fn a_line_reading_with_the_context_of_a_split_word_is_stored_with_its_ids() {
    let db = TestDb::create().await;
    let addr = db.serve_feedback(&real_dir(), KEY, true).await;
    // l05w08 is the start of the split word "massalimperrang" on the real page.
    let mut body = entry("line_reading");
    body["context"] = json!({ "page_id": "nbg188-part1-p001", "line_id": "l05", "word_ids": ["l05w08"] });
    body["contact"] = json!("  reader at example dot org  ");
    body["lang"] = json!("id");
    body["message"] = json!("  Batas baris ini\r\nmeleset satu suku kata.  ");
    let result = send(&addr, &body, "203.0.113.20").await;
    assert_eq!(result.0, 201, "{:?}", result.1);
    let stored = rows(&db).await;
    assert_eq!(stored.len(), 1);
    let row = &stored[0];
    assert_eq!(row["kind"], "line_reading");
    assert_eq!(row["page_id"], "nbg188-part1-p001");
    assert_eq!(row["line_id"], "l05");
    assert_eq!(row["word_ids"], json!(["l05w08"]));
    assert_eq!(row["contact"], "reader at example dot org", "trimmed");
    assert_eq!(row["message"], "Batas baris ini\nmeleset satu suku kata.", "trimmed, line break kept");
    assert_eq!(row["lang"], "id");
    db.cleanup().await;
}

// ---------------------------------------------------------------- validation

#[tokio::test]
async fn each_validation_rule_answers_its_code_and_stores_nothing() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    let cases: Vec<(Value, &str)> = vec![
        (json!({ "kind": "praise", "message": "long enough text", "lang": "en" }), "invalid_kind"),
        (json!({ "kind": "other", "message": "short", "lang": "en" }), "message_too_short"),
        (json!({ "kind": "other", "message": "          a b c          ", "lang": "en" }), "message_too_short"),
        (json!({ "kind": "other", "message": "x".repeat(2001), "lang": "en" }), "message_too_long"),
        (json!({ "kind": "other", "message": "has a bell \u{7} inside", "lang": "en" }), "invalid_message"),
        (json!({ "kind": "other", "message": "long enough text", "lang": "fr" }), "invalid_lang"),
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "contact": "c".repeat(201) }), "invalid_contact"),
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "contact": "a\tb" }), "invalid_contact"),
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "context": { "page_id": "other-page" } }), "invalid_context"),
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "context": { "page_id": "fake-v2", "line_id": "zz" } }), "invalid_context"),
        // A word of another line.
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "context": { "page_id": "fake-v2", "line_id": "b1", "word_ids": ["b2w1"] } }), "invalid_context"),
        // Words without a line.
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "context": { "page_id": "fake-v2", "word_ids": ["b1w1"] } }), "invalid_context"),
        // The same word twice.
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "context": { "page_id": "fake-v2", "line_id": "b1", "word_ids": ["b1w1", "b1w1"] } }), "invalid_context"),
        (json!({ "kind": "other", "message": "long enough text", "lang": "en", "name": "not asked for" }), "invalid_json"),
    ];
    for (i, (body, code)) in cases.iter().enumerate() {
        // A new address for each case, so the rate limit does not hide a code.
        let result = send(&addr, body, &format!("198.51.100.{}", i + 1)).await;
        assert_code(&result, 400, code);
    }
    let result = post_with_headers(&addr, "/api/feedback", b"{ not json", &[("x-client-addr", "198.51.100.99")]).await;
    assert_code(&result, 400, "invalid_json");
    assert_eq!(db.count("feedback").await, 0);

    // Exactly at the limits is accepted.
    let ok = json!({ "kind": "other", "message": "x".repeat(2000), "lang": "en", "contact": "c".repeat(200) });
    assert_eq!(send(&addr, &ok, "198.51.100.100").await.0, 201);
    let ok = json!({ "kind": "other", "message": "x".repeat(10), "lang": "en", "context": { "page_id": "fake-v2" } });
    assert_eq!(send(&addr, &ok, "198.51.100.101").await.0, 201);
    db.cleanup().await;
}

#[tokio::test]
async fn a_body_over_the_limit_is_refused_with_413() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    let big = vec![b' '; 8193];
    let result = post_with_headers(&addr, "/api/feedback", &big, &[("x-client-addr", "198.51.100.1")]).await;
    assert_code(&result, 413, "input_too_large");
    assert_eq!(db.count("feedback").await, 0);
    db.cleanup().await;
}

// ---------------------------------------------------------------- honeypot

#[tokio::test]
async fn a_filled_honeypot_stores_nothing_and_answers_like_a_success() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    let mut body = entry("suggestion");
    body["website"] = json!("http://spam.invalid");
    let trap = send(&addr, &body, "192.0.2.1").await;
    let real = send(&addr, &entry("suggestion"), "192.0.2.2").await;
    assert_eq!(trap, real, "the honeypot answer equals a real success");
    assert_eq!(trap, (201, json!({ "status": "received" })));
    assert_eq!(db.count("feedback").await, 1, "only the real entry is stored");
    // An empty honeypot is a normal entry.
    body["website"] = json!("");
    assert_eq!(send(&addr, &body, "192.0.2.3").await.0, 201);
    assert_eq!(db.count("feedback").await, 2);
    db.cleanup().await;
}

// ---------------------------------------------------------------- rate limit

#[tokio::test]
async fn the_sixth_attempt_in_an_hour_is_refused_and_bad_requests_count_too() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    // Three bad requests and two good ones use the budget of five.
    for _ in 0..3 {
        assert_code(&send(&addr, &json!({ "kind": "x", "message": "m", "lang": "en" }), "192.0.2.50").await, 400, "invalid_kind");
    }
    for _ in 0..2 {
        assert_eq!(send(&addr, &entry("other"), "192.0.2.50").await.0, 201);
    }
    let limited = send(&addr, &entry("other"), "192.0.2.50").await;
    assert_code(&limited, 429, "rate_limited");
    let retry = limited.1["error"]["retry_after_seconds"].as_i64().unwrap();
    assert!((3000..=3600).contains(&retry), "about one hour: {retry}");
    // Another address is not affected.
    assert_eq!(send(&addr, &entry("other"), "192.0.2.51").await.0, 201);
    // A refused attempt is not recorded, so a waiting client is not locked out longer.
    assert_eq!(db.count("feedback_attempts").await, 6);
    assert_eq!(db.count("feedback").await, 3);
    db.cleanup().await;
}

#[tokio::test]
async fn the_daily_limit_counts_older_attempts_of_the_day() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    // One attempt now creates the hash. Then 19 older attempts of the same hash are added (2 to 20 hours ago).
    assert_eq!(send(&addr, &entry("other"), "192.0.2.60").await.0, 201);
    sqlx::query(
        "INSERT INTO feedback_attempts (ip_hash, attempted_at) \
         SELECT ip_hash, now() - make_interval(hours => g) FROM feedback_attempts, generate_series(2, 20) AS g",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    let limited = send(&addr, &entry("other"), "192.0.2.60").await;
    assert_code(&limited, 429, "rate_limited");
    let retry = limited.1["error"]["retry_after_seconds"].as_i64().unwrap();
    assert!((3600..=4 * 3600).contains(&retry), "until the attempt of 20 hours ago leaves the day: {retry}");
    db.cleanup().await;
}

#[tokio::test]
async fn attempts_older_than_a_day_are_purged_and_do_not_count() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    assert_eq!(send(&addr, &entry("other"), "192.0.2.70").await.0, 201);
    sqlx::query(
        "INSERT INTO feedback_attempts (ip_hash, attempted_at) \
         SELECT ip_hash, now() - interval '25 hours' FROM feedback_attempts, generate_series(1, 30)",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    assert_eq!(db.count("feedback_attempts").await, 31);
    assert_eq!(send(&addr, &entry("other"), "192.0.2.70").await.0, 201, "old attempts do not count");
    let old: i64 = sqlx::query_scalar("SELECT count(*) FROM feedback_attempts WHERE attempted_at < now() - interval '24 hours'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(old, 0, "old attempts are deleted");
    assert_eq!(db.count("feedback_attempts").await, 2);
    db.cleanup().await;
}

#[tokio::test]
async fn parallel_requests_cannot_pass_the_limit_together() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    let mut tasks = Vec::new();
    for _ in 0..12 {
        let addr = addr.clone();
        tasks.push(tokio::spawn(async move { send(&addr, &entry("other"), "192.0.2.80").await.0 }));
    }
    let mut statuses = Vec::new();
    for task in tasks {
        statuses.push(task.await.unwrap());
    }
    assert_eq!(statuses.iter().filter(|s| **s == 201).count(), 5, "{statuses:?}");
    assert_eq!(statuses.iter().filter(|s| **s == 429).count(), 7, "{statuses:?}");
    assert_eq!(db.count("feedback").await, 5);
    db.cleanup().await;
}

#[tokio::test]
async fn a_request_waits_for_the_lock_of_its_address_hash() {
    use lagaligo_backend::feedback::{HashKey, address_hash, lock_key};
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    let (class, id) = lock_key(&address_hash(&HashKey::new(KEY.to_vec()), "192.0.2.90".parse().unwrap()));
    // The test holds the lock that the handler needs for this address.
    let mut holder = db.pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1, $2)").bind(class).bind(id).execute(&mut *holder).await.unwrap();
    let request = tokio::spawn({
        let addr = addr.clone();
        async move { send(&addr, &entry("other"), "192.0.2.90").await.0 }
    });
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
    assert!(!request.is_finished(), "the request must wait while the lock is held");
    assert_eq!(db.count("feedback_attempts").await, 0, "nothing is counted before the lock is free");
    holder.commit().await.unwrap();
    assert_eq!(request.await.unwrap(), 201);
    assert_eq!(db.count("feedback_attempts").await, 1);
    db.cleanup().await;
}

#[tokio::test]
async fn an_untrusted_header_is_ignored_and_the_socket_address_is_used() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, false).await;
    // Five different header values share the budget of the one socket address.
    for i in 0..5 {
        assert_eq!(send(&addr, &entry("other"), &format!("192.0.2.{}", 100 + i)).await.0, 201);
    }
    assert_code(&send(&addr, &entry("other"), "192.0.2.200").await, 429, "rate_limited");
    let hashes: i64 = sqlx::query_scalar("SELECT count(DISTINCT ip_hash) FROM feedback_attempts").fetch_one(&db.pool).await.unwrap();
    assert_eq!(hashes, 1);
    db.cleanup().await;
}

#[tokio::test]
async fn one_ipv6_network_shares_one_budget() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    for i in 1..=5 {
        assert_eq!(send(&addr, &entry("other"), &format!("2001:db8:1:2::{i}")).await.0, 201);
    }
    assert_code(&send(&addr, &entry("other"), "2001:db8:1:2:ffff::9").await, 429, "rate_limited");
    assert_eq!(send(&addr, &entry("other"), "2001:db8:1:3::1").await.0, 201, "another network");
    db.cleanup().await;
}

// ---------------------------------------------------------------- privacy

#[tokio::test]
async fn the_tables_hold_no_address_and_no_user_agent() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    let client = "203.0.113.77";
    let result = post_with_headers(
        &addr,
        "/api/feedback",
        entry("other").to_string().as_bytes(),
        &[("x-client-addr", client), ("User-Agent", "TestBrowser/9.9 marker-ua")],
    )
    .await;
    assert_eq!(result.0, 201);

    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT table_name || '.' || column_name FROM information_schema.columns \
         WHERE table_name IN ('feedback', 'feedback_attempts') ORDER BY table_name, ordinal_position",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(
        columns,
        [
            "feedback.id", "feedback.created_at", "feedback.kind", "feedback.message", "feedback.contact", "feedback.lang",
            "feedback.page_id", "feedback.line_id", "feedback.word_ids", "feedback_attempts.ip_hash", "feedback_attempts.attempted_at",
        ]
    );
    let all: String = sqlx::query_scalar(
        "SELECT coalesce((SELECT string_agg(row_to_json(f)::text, '|') FROM feedback f), '') || \
                coalesce((SELECT string_agg(row_to_json(a)::text || encode(a.ip_hash, 'escape'), '|') FROM feedback_attempts a), '')",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert!(!all.contains(client), "no raw address");
    assert!(!all.contains("marker-ua"), "no user agent");
    let hash: Vec<u8> = sqlx::query_scalar("SELECT ip_hash FROM feedback_attempts").fetch_one(&db.pool).await.unwrap();
    assert_eq!(hash.len(), 32);
    assert_ne!(&hash[..], client.as_bytes());
    db.cleanup().await;
}

#[tokio::test]
async fn a_failed_save_answers_503_feedback_not_saved() {
    let db = TestDb::create().await;
    let dir = page_dir();
    let addr = db.serve_feedback(&dir.0, KEY, true).await;
    // The table cannot take rows any more. The attempt table still works, so the failure is at the insert.
    sqlx::query("ALTER TABLE feedback RENAME TO feedback_gone").execute(&db.pool).await.unwrap();
    let result = send(&addr, &entry("other"), "203.0.113.90").await;
    assert_code(&result, 503, "feedback_not_saved");
    db.cleanup().await;
}
