//! Endpoints of the manuscript viewer: GET /api/manuscript, /api/manuscript/pages/{id} and its image.
//!
//! The page comes from the validated Page file. For every word the Backend decodes the word with the same function
//! as `/api/decode` and returns a small summary with the marker tier. The marker tier is decided in `marker.rs`
//! and nowhere else. The edition Latin is data from the file: it is returned as stored and never sent to the
//! Engine. Nothing here calls a model.

use std::collections::HashMap;
use std::time::Instant;

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use crate::AppState;
use crate::api::{DEFAULT_MAX_CANDIDATES, DecodedWord, decode_one, error_with_status, reason_json};
use crate::manuscript::{LoadedPage, Page, Split, WordKind};
use crate::volume::{PageContent, Volume, VolumePage};
use crate::marker::cap_tier;
use lagaligo_engine::Tier;

/// The volume, or the error answer for the reason that it cannot be used.
fn volume(state: &AppState) -> Result<&Volume, Response> {
    match state.manuscript.as_ref() {
        v @ Volume::Valid { .. } => Ok(v),
        Volume::Absent { .. } => Err(error_with_status(StatusCode::SERVICE_UNAVAILABLE, "manuscript_absent")),
        Volume::Invalid(_) => Err(error_with_status(StatusCode::SERVICE_UNAVAILABLE, "manuscript_invalid")),
    }
}

/// A page of the volume by its id, whatever its content.
fn entry<'a>(state: &'a AppState, page_id: &str) -> Result<&'a VolumePage, Response> {
    volume(state)?.page(page_id).ok_or_else(|| error_with_status(StatusCode::NOT_FOUND, "page_not_found"))
}

/// A page with text by its id. A page without text answers 404 `page_has_no_text`, an invalid page 503 `page_invalid`.
fn find<'a>(state: &'a AppState, page_id: &str) -> Result<&'a LoadedPage, Response> {
    match &entry(state, page_id)?.content {
        PageContent::Text(loaded) => Ok(loaded),
        PageContent::NoText { .. } => Err(error_with_status(StatusCode::NOT_FOUND, "page_has_no_text")),
        PageContent::Invalid(_) => Err(error_with_status(StatusCode::SERVICE_UNAVAILABLE, "page_invalid")),
    }
}

/// The address of the scan of a page, with a part of its hash, so that a new scan is a new address.
fn image_url(page_id: &str, sha256: &str) -> String {
    let prefix: String = sha256.chars().take(12).collect();
    format!("/api/manuscript/pages/{page_id}/image?v={prefix}")
}

/// Every page of the volume in order: its number, id, status, whether it was checked, and the scan. A page with text also
/// gives its counts, where it comes from and its citation. Nothing is decoded here.
pub async fn index_handler(State(state): State<AppState>) -> Response {
    let volume = match volume(&state) {
        Ok(volume) => volume,
        Err(response) => return response,
    };
    let pages: Vec<Value> = volume
        .pages()
        .iter()
        .map(|entry| match &entry.content {
            PageContent::Text(loaded) => {
                let page = &loaded.page;
                json!({
                    "n": entry.n,
                    "page_id": page.page_id,
                    "status": "ok",
                    "checked": entry.checked,
                    "image_url": image_url(&page.page_id, &loaded.image_sha256),
                    "image": { "width": page.image.width, "height": page.image.height },
                    "line_count": page.lines.len(),
                    "word_count": page.word_count(),
                    "mark_count": page.mark_count(),
                    // Where the page comes from, as the Page file states it. Read by the Disclaimer page.
                    "source": page.source,
                    "transcription": page.transcription,
                    // The citation of the verses file when the verses are served, because the translation runs further.
                    "text_source": match &loaded.verses {
                        crate::verses::VersesState::Valid(verses) => Some(verses.text_source.clone()),
                        _ => page.text_source.clone(),
                    },
                })
            }
            PageContent::NoText { reason, scan } => json!({
                "n": entry.n,
                "page_id": entry.page_id,
                "status": "no_text",
                "checked": entry.checked,
                "reason": reason,
                "image_url": image_url(&entry.page_id, &scan.sha256),
                "image": { "width": scan.width, "height": scan.height },
            }),
            // An invalid page is listed and says so. Its problems are in the log.
            PageContent::Invalid(_) => json!({ "n": entry.n, "page_id": entry.page_id, "status": "invalid", "checked": entry.checked }),
        })
        .collect();
    Json(json!({ "pages": pages })).into_response()
}

pub async fn page_handler(State(state): State<AppState>, Path(page_id): Path<String>) -> Response {
    let loaded = match find(&state, &page_id) {
        Ok(page) => page,
        Err(response) => return response,
    };
    let started = Instant::now();
    let body = build_page(&state, loaded).await;
    tracing::info!(page = %page_id, millis = started.elapsed().as_millis() as u64, "built the manuscript page");
    Json(body).into_response()
}

/// The page as stored in the Page file, without any Engine reading. Cheap: nothing is decoded.
/// The feedback form uses it to show the place that an entry refers to.
pub async fn text_handler(State(state): State<AppState>, Path(page_id): Path<String>) -> Response {
    match find(&state, &page_id) {
        Ok(loaded) => Json(json!({ "page": loaded.page })).into_response(),
        Err(response) => response,
    }
}

/// The verses of the edition as stored. Nothing is translated or changed. When the file is absent or broken the answer
/// is 503 `verses_unavailable`, never half of the verses.
pub async fn verses_handler(State(state): State<AppState>, Path(page_id): Path<String>) -> Response {
    match find(&state, &page_id) {
        Ok(loaded) => match &loaded.verses {
            // The English (a machine translation of the Indonesian) comes beside the verses, or null when the page has none.
            crate::verses::VersesState::Valid(verses) => Json(json!({ "verses": verses.as_ref(), "english": state.english.get(&page_id) })).into_response(),
            _ => error_with_status(StatusCode::SERVICE_UNAVAILABLE, "verses_unavailable"),
        },
        Err(response) => response,
    }
}
pub async fn image_handler(State(state): State<AppState>, Path(page_id): Path<String>, request_headers: HeaderMap) -> Response {
    let entry = match entry(&state, &page_id) {
        Ok(entry) => entry,
        Err(response) => return response,
    };
    let (path, sha256, content_type) = match &entry.content {
        PageContent::Text(loaded) => (loaded.image_path.clone(), loaded.image_sha256.clone(), loaded.image_content_type()),
        PageContent::NoText { scan, .. } => (scan.path.clone(), scan.sha256.clone(), scan.content_type),
        PageContent::Invalid(_) => return error_with_status(StatusCode::SERVICE_UNAVAILABLE, "page_invalid"),
    };
    let etag = format!("\"{sha256}\"");
    let mut headers = HeaderMap::new();
    headers.insert(header::ETAG, HeaderValue::from_str(&etag).expect("hex digest is a valid header value"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
    let matches = request_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(',').any(|candidate| candidate.trim() == etag));
    if matches {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    // The scan is read when it is asked for. It is served only when it is still the file that was checked at start.
    let read = tokio::task::spawn_blocking(move || std::fs::read(&path)).await;
    let bytes = match read {
        Ok(Ok(bytes)) if crate::manuscript::sha256_hex(&bytes) == sha256 => bytes,
        Ok(Ok(_)) => {
            tracing::error!(page = %page_id, "the scan changed on disk after the start, it is not served");
            return error_with_status(StatusCode::SERVICE_UNAVAILABLE, "page_invalid");
        }
        Ok(Err(error)) => {
            tracing::error!(page = %page_id, error = %error, "the scan could not be read");
            return error_with_status(StatusCode::SERVICE_UNAVAILABLE, "page_invalid");
        }
        Err(error) => {
            tracing::error!(page = %page_id, error = %error, "reading the scan failed");
            return error_with_status(StatusCode::SERVICE_UNAVAILABLE, "page_invalid");
        }
    };
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    (StatusCode::OK, headers, bytes).into_response()
}

/// Where the decoded text of a word comes from: the word itself, or the joined word of a split pair.
struct DecodeTarget {
    text: String,
    joined_with: Option<String>,
}

/// The text to decode for each word that has text. A fragment of a split word gets the joined word (the text of the
/// `start` fragment followed by the text of the `end` fragment). The validator has already proven that the pairs exist.
fn decode_targets(page: &Page) -> HashMap<String, DecodeTarget> {
    let mut targets = HashMap::new();
    let mut lines: Vec<_> = page.lines.iter().collect();
    lines.sort_by_key(|line| line.number);
    for word in lines.iter().flat_map(|line| line.words.iter()) {
        if word.kind == WordKind::Word {
            if let Some(text) = &word.lontara {
                targets.insert(word.id.clone(), DecodeTarget { text: text.clone(), joined_with: None });
            }
        }
    }
    for pair in lines.windows(2) {
        let (Some(start), Some(end)) = (pair[0].words.last(), pair[1].words.first()) else { continue };
        if start.split != Some(Split::Start) || end.split != Some(Split::End) {
            continue;
        }
        let joined = format!("{}{}", start.lontara.as_deref().unwrap_or(""), end.lontara.as_deref().unwrap_or(""));
        targets.insert(start.id.clone(), DecodeTarget { text: joined.clone(), joined_with: Some(end.id.clone()) });
        targets.insert(end.id.clone(), DecodeTarget { text: joined, joined_with: Some(start.id.clone()) });
    }
    targets
}

/// What the page needs from one decode: the Engine tier and a few facts. Candidates are fetched by the menu.
struct Summary {
    engine_tier: Tier,
    candidate_count: u64,
    truncated: bool,
    order_basis: &'static str,
    out_of_scope_reason: Value,
    evidence: String,
}

fn summarize(decoded: &DecodedWord) -> Summary {
    let result = &decoded.result;
    let order_basis = if result.candidates.is_empty() {
        "none"
    } else if result.candidates.iter().any(|candidate| candidate.evidence_strength > 0) {
        "evidence"
    } else {
        "fixed_rule"
    };
    Summary {
        engine_tier: result.tier,
        candidate_count: result.total_candidates,
        truncated: result.truncated,
        order_basis,
        out_of_scope_reason: result.reason.as_ref().map(reason_json).unwrap_or(Value::Null),
        evidence: decoded.evidence_status.clone(),
    }
}

async fn build_page(state: &AppState, loaded: &LoadedPage) -> Value {
    let page = &loaded.page;
    let targets = decode_targets(page);

    // Each distinct text is decoded once for this answer (the two fragments of a split word share one decode).
    let mut summaries: HashMap<String, Summary> = HashMap::new();
    for line in &page.lines {
        for word in &line.words {
            let Some(target) = targets.get(&word.id) else { continue };
            if !summaries.contains_key(&target.text) {
                let decoded = decode_one(&state.pool, &target.text, DEFAULT_MAX_CANDIDATES).await;
                if decoded.result.verification_failures > 0 {
                    tracing::error!(word = %word.id, failures = decoded.result.verification_failures, "candidates failed the forward check");
                }
                summaries.insert(target.text.clone(), summarize(&decoded));
            }
        }
    }

    let mut value = serde_json::to_value(page).expect("the page serializes");
    let mut counts = [0u32; 3];
    let mut evidence_unavailable = 0u32;
    for (line_index, line) in page.lines.iter().enumerate() {
        for (word_index, word) in line.words.iter().enumerate() {
            if word.kind == WordKind::Mark {
                continue;
            }
            let is_split = word.split.is_some();
            let (reading, tier) = match targets.get(&word.id).and_then(|t| summaries.get(&t.text).map(|s| (t, s))) {
                Some((target, summary)) => {
                    let marker = cap_tier(Some(summary.engine_tier), page.transcription.status, word.legibility, is_split);
                    if summary.evidence == "unavailable" {
                        evidence_unavailable += 1;
                    }
                    (
                        json!({
                            "marker_tier": marker.tier.code(),
                            "marker_reason": marker.reason.code(),
                            "engine_tier": summary.engine_tier.code(),
                            "decoded_text": target.text,
                            "joined_with": target.joined_with,
                            "candidate_count": summary.candidate_count,
                            "truncated": summary.truncated,
                            "order_basis": summary.order_basis,
                            "out_of_scope_reason": summary.out_of_scope_reason,
                            "evidence": summary.evidence,
                        }),
                        marker.tier,
                    )
                }
                None => {
                    let marker = cap_tier(None, page.transcription.status, word.legibility, is_split);
                    (json!({ "marker_tier": marker.tier.code(), "marker_reason": marker.reason.code() }), marker.tier)
                }
            };
            counts[match tier {
                Tier::Proven => 0,
                Tier::Flagged => 1,
                Tier::OutOfScope => 2,
            }] += 1;
            value["lines"][line_index]["words"][word_index]["reading"] = reading;
        }
    }
    let number = state.manuscript.page(&page.page_id).map(|entry| entry.n);
    json!({
        "page": value,
        "n": number,
        "checked": loaded.checked(),
        "image_url": image_url(&page.page_id, &loaded.image_sha256),
        "image_sha256": loaded.image_sha256,
        // Counts of the words that carry a marker. Marks have no marker and are counted apart.
        "marker_counts": {
            "proven": counts[0],
            "flagged": counts[1],
            "out_of_scope": counts[2],
            "words": counts.iter().sum::<u32>(),
            "marks": page.mark_count(),
        },
        "evidence_unavailable_words": evidence_unavailable,
    })
}
