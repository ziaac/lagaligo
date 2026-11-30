//! POST /api/feedback: reader feedback, stored in PostgreSQL.
//!
//! Order of the steps (design section 4.2): body limit, address hash, rate limit (every attempt counts, also a bad
//! one), honeypot, validation, insert, read back, answer. The client address itself is never stored or logged.
//! Only a keyed hash (HMAC-SHA256) is kept, for 24 hours, for the rate limit. No model and no third party is called.

use std::net::{IpAddr, SocketAddr};

use axum::{
    Json,
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use hmac::{Hmac, KeyInit, Mac};
use serde::Deserialize;
use serde_json::json;
use sha2::Sha256;
use sqlx::{PgPool, Row};

use crate::AppState;
use crate::api::error_with_status;
use crate::manuscript::LoadResult;

pub const MAX_BODY_BYTES: usize = 8192;
pub const MESSAGE_MIN_CHARS: usize = 10;
pub const MESSAGE_MAX_CHARS: usize = 2000;
pub const CONTACT_MAX_CHARS: usize = 200;
pub const MAX_CONTEXT_WORDS: usize = 32;
pub const LIMIT_PER_HOUR: i64 = 5;
pub const LIMIT_PER_DAY: i64 = 20;
pub const KINDS: [&str; 5] = ["reading", "line_reading", "translation", "suggestion", "other"];
/// The header the frontend proxy sets with the client address. It is read only when `trust_client_addr` is on.
pub const CLIENT_ADDR_HEADER: &str = "x-client-addr";
/// First number of the two-number advisory lock of this module. The import uses the one-number form,
/// and PostgreSQL keeps the two forms apart.
const LOCK_CLASS: i32 = 0x4642;

/// The secret of the address hash. Never logged, never in an answer.
#[derive(Clone)]
pub struct HashKey(std::sync::Arc<Vec<u8>>);

impl HashKey {
    pub fn new(bytes: Vec<u8>) -> HashKey {
        HashKey(std::sync::Arc::new(bytes))
    }

    /// A random secret for this process. Limits then start fresh at every restart.
    pub fn random() -> HashKey {
        let mut bytes = vec![0u8; 32];
        getrandom::fill(&mut bytes).expect("the operating system gives random bytes");
        HashKey::new(bytes)
    }
}

impl std::fmt::Debug for HashKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HashKey(hidden, {} bytes)", self.0.len())
    }
}

/// The form of an address that is hashed. IPv6 is cut to its first 64 bits, so one network cannot rotate
/// addresses to pass the limit. An IPv4 address written as IPv6 counts as IPv4.
pub fn normalized_address(addr: IpAddr) -> Vec<u8> {
    match addr {
        IpAddr::V4(v4) => [b"v4:".as_slice(), &v4.octets()].concat(),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => [b"v4:".as_slice(), &v4.octets()].concat(),
            None => [b"v6:".as_slice(), &v6.octets()[..8]].concat(),
        },
    }
}

pub fn address_hash(key: &HashKey, addr: IpAddr) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&key.0).expect("HMAC takes a key of any length");
    mac.update(&normalized_address(addr));
    mac.finalize().into_bytes().into()
}

/// The address of the client: the proxy header when it is trusted and valid, otherwise the socket address.
fn client_address(state: &AppState, request: &Request) -> Option<IpAddr> {
    if state.trust_client_addr {
        let header = request.headers().get(CLIENT_ADDR_HEADER).and_then(|v| v.to_str().ok()).map(str::trim);
        match header.map(str::parse::<IpAddr>) {
            Some(Ok(addr)) => return Some(addr),
            Some(Err(_)) => tracing::warn!("feedback: the client address header is not an address, the socket address is used"),
            None => tracing::warn!("feedback: the client address header is missing, the socket address is used"),
        }
    }
    request.extensions().get::<ConnectInfo<SocketAddr>>().map(|info| info.0.ip())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Body {
    kind: String,
    message: String,
    #[serde(default)]
    contact: Option<String>,
    lang: String,
    #[serde(default)]
    context: Option<Context>,
    /// The honeypot. Real users never see this field.
    #[serde(default)]
    website: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Context {
    page_id: String,
    #[serde(default)]
    line_id: Option<String>,
    #[serde(default)]
    word_ids: Vec<String>,
}

/// A checked entry, ready to store.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    kind: String,
    message: String,
    contact: Option<String>,
    lang: String,
    page_id: Option<String>,
    line_id: Option<String>,
    word_ids: Option<Vec<String>>,
}

fn has_control(text: &str, allow_newline: bool) -> bool {
    text.chars().any(|c| c.is_control() && !(allow_newline && c == '\n'))
}

fn validate(body: Body, manuscript: &LoadResult) -> Result<Entry, &'static str> {
    if !KINDS.contains(&body.kind.as_str()) {
        return Err("invalid_kind");
    }
    if body.lang != "en" && body.lang != "id" {
        return Err("invalid_lang");
    }
    let message = body.message.replace("\r\n", "\n").trim().to_string();
    let count = message.chars().count();
    if count < MESSAGE_MIN_CHARS {
        return Err("message_too_short");
    }
    if count > MESSAGE_MAX_CHARS {
        return Err("message_too_long");
    }
    if has_control(&message, true) {
        return Err("invalid_message");
    }
    let contact = match body.contact.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(text) if text.chars().count() > CONTACT_MAX_CHARS || has_control(text, false) => return Err("invalid_contact"),
        Some(text) => Some(text.to_string()),
    };
    let (page_id, line_id, word_ids) = match body.context {
        None => (None, None, None),
        Some(context) => {
            let LoadResult::Valid(loaded) = manuscript else { return Err("invalid_context") };
            let page = &loaded.page;
            if context.page_id != page.page_id {
                return Err("invalid_context");
            }
            if context.word_ids.len() > MAX_CONTEXT_WORDS {
                return Err("invalid_context");
            }
            match &context.line_id {
                None if !context.word_ids.is_empty() => return Err("invalid_context"),
                None => {}
                Some(line_id) => {
                    let Some(line) = page.lines.iter().find(|line| &line.id == line_id) else { return Err("invalid_context") };
                    let mut seen = std::collections::HashSet::new();
                    for id in &context.word_ids {
                        if !seen.insert(id) || !line.words.iter().any(|word| &word.id == id) {
                            return Err("invalid_context");
                        }
                    }
                }
            }
            let words = if context.word_ids.is_empty() { None } else { Some(context.word_ids) };
            (Some(context.page_id), context.line_id, words)
        }
    };
    Ok(Entry { kind: body.kind, message, contact, lang: body.lang, page_id, line_id, word_ids })
}

enum Gate {
    Allowed,
    Limited { retry_after_seconds: i64 },
}

/// The two numbers of the advisory lock that guards the attempts of one address hash.
pub fn lock_key(hash: &[u8; 32]) -> (i32, i32) {
    (LOCK_CLASS, i32::from_be_bytes([hash[0], hash[1], hash[2], hash[3]]))
}

/// Counts and records one attempt under a lock on the hash, so two requests at once cannot both pass.
async fn rate_gate(pool: &PgPool, hash: &[u8; 32]) -> Result<Gate, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let (class, id) = lock_key(hash);
    sqlx::query("SELECT pg_advisory_xact_lock($1, $2)").bind(class).bind(id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM feedback_attempts WHERE attempted_at < now() - interval '24 hours'").execute(&mut *tx).await?;
    let row = sqlx::query(
        "SELECT count(*) FILTER (WHERE attempted_at > now() - interval '1 hour') AS last_hour, \
                count(*) AS last_day \
         FROM feedback_attempts WHERE ip_hash = $1",
    )
    .bind(hash.as_slice())
    .fetch_one(&mut *tx)
    .await?;
    let last_hour: i64 = row.try_get("last_hour")?;
    let last_day: i64 = row.try_get("last_day")?;
    if last_hour >= LIMIT_PER_HOUR || last_day >= LIMIT_PER_DAY {
        // The wait is until the attempt that keeps the limit full leaves its window.
        let retry: Option<i64> = sqlx::query_scalar(
            "SELECT max(wait)::bigint FROM ( \
               (SELECT ceil(extract(epoch FROM attempted_at + interval '1 hour' - now())) AS wait \
                  FROM feedback_attempts WHERE ip_hash = $1 AND attempted_at > now() - interval '1 hour' AND $2 \
                  ORDER BY attempted_at DESC OFFSET $3 LIMIT 1) \
               UNION ALL \
               (SELECT ceil(extract(epoch FROM attempted_at + interval '24 hours' - now())) AS wait \
                  FROM feedback_attempts WHERE ip_hash = $1 AND $4 \
                  ORDER BY attempted_at DESC OFFSET $5 LIMIT 1) \
             ) AS waits",
        )
        .bind(hash.as_slice())
        .bind(last_hour >= LIMIT_PER_HOUR)
        .bind(LIMIT_PER_HOUR - 1)
        .bind(last_day >= LIMIT_PER_DAY)
        .bind(LIMIT_PER_DAY - 1)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Gate::Limited { retry_after_seconds: retry.unwrap_or(60).max(1) });
    }
    sqlx::query("INSERT INTO feedback_attempts (ip_hash) VALUES ($1)").bind(hash.as_slice()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Gate::Allowed)
}

/// Inserts the entry, reads the row back by its id, and compares. Only a row that is read back counts as saved.
async fn store(pool: &PgPool, entry: &Entry) -> Result<bool, sqlx::Error> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO feedback (kind, message, contact, lang, page_id, line_id, word_ids) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(&entry.kind)
    .bind(&entry.message)
    .bind(&entry.contact)
    .bind(&entry.lang)
    .bind(&entry.page_id)
    .bind(&entry.line_id)
    .bind(&entry.word_ids)
    .fetch_one(pool)
    .await?;
    let row = sqlx::query("SELECT kind, message, contact, lang, page_id, line_id, word_ids FROM feedback WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let Some(row) = row else { return Ok(false) };
    let stored = Entry {
        kind: row.try_get("kind")?,
        message: row.try_get("message")?,
        contact: row.try_get("contact")?,
        lang: row.try_get("lang")?,
        page_id: row.try_get("page_id")?,
        line_id: row.try_get("line_id")?,
        word_ids: row.try_get("word_ids")?,
    };
    Ok(&stored == entry)
}

fn received() -> Response {
    (StatusCode::CREATED, Json(json!({ "status": "received" }))).into_response()
}

pub async fn feedback_handler(State(state): State<AppState>, request: Request) -> Response {
    // 1. Body limit.
    let address = client_address(&state, &request);
    let bytes = match axum::body::to_bytes(request.into_body(), MAX_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(_) => return error_with_status(StatusCode::PAYLOAD_TOO_LARGE, "input_too_large"),
    };

    // 2. Address hash. Without any address, all such requests share one budget, and the cause is logged.
    let hash = match address {
        Some(addr) => address_hash(&state.feedback_key, addr),
        None => {
            tracing::warn!("feedback: no client address is known, a shared rate limit is used");
            address_hash(&state.feedback_key, IpAddr::from([0u8, 0, 0, 0]))
        }
    };

    // 3. Rate limit. The attempt is recorded before validation, so bad requests count too.
    match rate_gate(&state.pool, &hash).await {
        Ok(Gate::Allowed) => {}
        Ok(Gate::Limited { retry_after_seconds }) => {
            tracing::info!(retry_after_seconds, "feedback: rate limit reached");
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({ "error": { "code": "rate_limited", "message_key": "error.api.rate_limited", "retry_after_seconds": retry_after_seconds } })),
            )
                .into_response();
        }
        Err(error) => {
            tracing::error!(error = %error, "feedback: the rate limit could not be read, nothing was saved");
            return error_with_status(StatusCode::SERVICE_UNAVAILABLE, "feedback_not_saved");
        }
    }

    let body: Body = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => return error_with_status(StatusCode::BAD_REQUEST, "invalid_json"),
    };

    // 4. Honeypot: the same answer as a success, nothing stored, no content logged.
    if body.website.as_deref().is_some_and(|value| !value.trim().is_empty()) {
        tracing::info!("feedback_honeypot");
        return received();
    }

    // 5. Validation.
    let entry = match validate(body, &state.manuscript) {
        Ok(entry) => entry,
        Err(code) => return error_with_status(StatusCode::BAD_REQUEST, code),
    };

    // 6. Insert and read back.
    match store(&state.pool, &entry).await {
        Ok(true) => {
            tracing::info!(kind = %entry.kind, has_context = entry.page_id.is_some(), "feedback saved");
            received()
        }
        Ok(false) => {
            tracing::error!("feedback: the row read back does not equal what was written");
            error_with_status(StatusCode::SERVICE_UNAVAILABLE, "feedback_not_saved")
        }
        Err(error) => {
            tracing::error!(error = %error, "feedback: the entry could not be saved");
            error_with_status(StatusCode::SERVICE_UNAVAILABLE, "feedback_not_saved")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_is_cut_to_its_network_and_mapped_ipv4_counts_as_ipv4() {
        let a: IpAddr = "2001:db8:1:2:aaaa:bbbb:cccc:dddd".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2::1".parse().unwrap();
        let c: IpAddr = "2001:db8:1:3::1".parse().unwrap();
        assert_eq!(normalized_address(a), normalized_address(b));
        assert_ne!(normalized_address(a), normalized_address(c));
        let v4: IpAddr = "203.0.113.7".parse().unwrap();
        let mapped: IpAddr = "::ffff:203.0.113.7".parse().unwrap();
        assert_eq!(normalized_address(v4), normalized_address(mapped));
    }

    #[test]
    fn the_hash_depends_on_the_key_and_on_the_address() {
        let key = HashKey::new(b"test key".to_vec());
        let other = HashKey::new(b"other key".to_vec());
        let addr: IpAddr = "203.0.113.7".parse().unwrap();
        assert_eq!(address_hash(&key, addr), address_hash(&key, addr));
        assert_ne!(address_hash(&key, addr), address_hash(&other, addr));
        assert_ne!(address_hash(&key, addr), address_hash(&key, "203.0.113.8".parse().unwrap()));
        assert!(!format!("{key:?}").contains("test key"), "the key is not printed");
    }

    #[test]
    fn two_random_keys_differ() {
        let addr: IpAddr = "203.0.113.7".parse().unwrap();
        assert_ne!(address_hash(&HashKey::random(), addr), address_hash(&HashKey::random(), addr));
    }
}
