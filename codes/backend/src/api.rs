//! HTTP API of the orthography engine: POST /api/encode and POST /api/decode.
//!
//! The backend decides nothing about readings. It validates the input, asks the database for lexicon evidence,
//! hands plain data to the engine and returns what the engine said, with the honesty tier of every result.
//! No model and no external service is called. Errors carry a code, never prose, so the frontend can translate them.

use std::collections::{BTreeMap, HashMap};

use axum::{
    Json,
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use lagaligo_engine::{
    AlternativeSource, Candidate, DecodeOptions, DecodeResult, EncodeResult, EvidenceReading, LatinConfidence,
    LontaraStatus, MappingTable, OmittedKind, OutOfScopeReason, Reencode, SkipReason, SymbolKind, Tier, decode_word,
    encode, parse_word, split_words, to_modern, words_of,
};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};

use crate::AppState;

pub const MAX_BODY_BYTES: usize = 4096;
pub const MAX_TEXT_CHARS: usize = 2048;
pub const MAX_WORDS: usize = 32;
pub const DEFAULT_MAX_CANDIDATES: usize = 50;
pub const MAX_CANDIDATES_LIMIT: usize = 100;
/// The most lexicon readings passed to the engine for one word. If there are more, the response says so.
pub const EVIDENCE_LIMIT: i64 = 200;

fn error_response(code: &'static str) -> Response {
    error_with_status(StatusCode::BAD_REQUEST, code)
}

/// An error answer with a code (never prose), so the frontend can translate it.
pub fn error_with_status(status: StatusCode, code: &str) -> Response {
    (status, Json(json!({ "error": { "code": code, "message_key": format!("error.api.{code}") } }))).into_response()
}

async fn read_json<T: DeserializeOwned>(request: Request) -> Result<T, &'static str> {
    let bytes = axum::body::to_bytes(request.into_body(), MAX_BODY_BYTES).await.map_err(|_| "input_too_large")?;
    serde_json::from_slice(&bytes).map_err(|_| "invalid_json")
}

fn check_text(text: &str) -> Result<(), &'static str> {
    if text.chars().count() > MAX_TEXT_CHARS { Err("input_too_large") } else { Ok(()) }
}

fn check_word_count(count: usize) -> Result<(), &'static str> {
    if count == 0 {
        Err("empty_text")
    } else if count > MAX_WORDS {
        Err("too_many_words")
    } else {
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EncodeRequest {
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchRequest {
    text: String,
    /// The language of the words: `id` (Indonesian) or `en` (English).
    lang: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DecodeRequest {
    text: String,
    #[serde(default)]
    max_candidates: Option<i64>,
}

// ------------------------------------------------------------------ JSON of engine values

fn tier_json(tier: Tier) -> &'static str {
    tier.code()
}

fn symbol_kind(kind: SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Mark => "mark",
        SymbolKind::Run => "run",
        SymbolKind::Vowel => "vowel",
        SymbolKind::Final => "final",
    }
}

pub fn reason_json(reason: &OutOfScopeReason) -> Value {
    let code = reason.code();
    match reason {
        OutOfScopeReason::EmptyInput | OutOfScopeReason::NoVowel => json!({ "code": code }),
        OutOfScopeReason::TooLong { max, found } => json!({ "code": code, "max": max, "found": found }),
        OutOfScopeReason::NonLetter(c) => json!({ "code": code, "symbol": c.to_string() }),
        OutOfScopeReason::UnmappedSymbol { kind, symbol } => {
            json!({ "code": code, "piece": symbol_kind(*kind), "symbol": symbol })
        }
        OutOfScopeReason::MissingLetterData { key } => json!({ "code": code, "key": key }),
        OutOfScopeReason::NonLontara(c) => json!({ "code": code, "symbol": c.to_string() }),
        OutOfScopeReason::MalformedSyllable { text } => json!({ "code": code, "symbol": text }),
        OutOfScopeReason::NoSegmentation { syllables, max } => json!({ "code": code, "syllables": syllables, "max": max }),
        OutOfScopeReason::TooManyReadings { count, max } => json!({ "code": code, "count": count, "max": max }),
        OutOfScopeReason::NoReadingForLetter { letter, position } => {
            json!({ "code": code, "letter": letter, "position": position })
        }
    }
}

fn omitted_json(omitted: &[lagaligo_engine::Omitted]) -> Vec<Value> {
    omitted
        .iter()
        .map(|o| {
            let kind = match o.kind {
                OmittedKind::Final => "final",
                OmittedKind::Geminate => "geminate",
                OmittedKind::Nasal => "nasal",
                OmittedKind::Other => "other",
            };
            json!({ "kind": kind, "text": o.text, "before_syllable": o.before_syllable })
        })
        .collect()
}

pub fn encode_json(result: &EncodeResult) -> Value {
    let syllables: Vec<Value> = result
        .syllables
        .iter()
        .map(|s| {
            json!({
                "index": s.index, "run": s.run, "nucleus": s.nucleus, "letter": s.letter, "sign": s.sign,
                "lontara": s.lontara, "run_rule": s.run_rule, "vowel_rule": s.vowel_rule,
                "run_variable": s.run_variable, "vowel_variable": s.vowel_variable,
                "letter_tier": tier_json(s.letter_tier),
            })
        })
        .collect();
    let alternatives: Vec<Value> = result
        .alternatives
        .iter()
        .map(|a| {
            json!({
                "syllable": a.syllable,
                "source": match a.source { AlternativeSource::Run => "run", AlternativeSource::Vowel => "vowel" },
                "rule_id": a.rule_id, "lontara": a.lontara, "support": a.support, "total": a.total, "share": a.share,
            })
        })
        .collect();
    json!({
        "input": result.input,
        "tier": tier_json(result.tier),
        "lontara": result.lontara,
        "syllables": syllables,
        "omitted": omitted_json(&result.omitted),
        "alternatives": alternatives,
        "reason": result.reason.as_ref().map(reason_json),
    })
}

/// A lexicon reading with the display data of its entry.
#[derive(Debug, Clone)]
pub struct ReadingRow {
    pub entry_id: String,
    pub ordinal: i32,
    pub latin_raw: String,
    pub latin_confidence: String,
    pub lontara_status: String,
    pub lontara: Option<String>,
    pub headword_nl: String,
    pub printed_page: i32,
    pub note: Option<String>,
    pub gloss_en: Option<String>,
    pub gloss_id: Option<String>,
    pub gloss_unsure: bool,
}

/// The modern spelling of a reading, from the engine table (flagged: not reviewed by a reader of Lontara). When a piece has
/// no rule the answer is None, so the page shows the Matthes spelling alone, and the cause is logged, never shown.
pub fn modern_spelling(latin: &str) -> Option<String> {
    match to_modern(latin) {
        Ok(modern) => Some(modern.text),
        Err(error) => {
            tracing::warn!(latin = %latin, %error, "modern spelling not available for a reading");
            None
        }
    }
}

pub(crate) fn candidate_json(candidate: &Candidate, rows: &HashMap<(String, i32), ReadingRow>) -> Value {
    let evidence: Vec<Value> = candidate
        .evidence
        .iter()
        .map(|e| {
            let row = rows.get(&(e.entry_id.clone(), e.ordinal as i32));
            json!({
                "entry_id": e.entry_id,
                "ordinal": e.ordinal,
                "weight": e.weight,
                // Evidence is always flagged: the lexicon was read by models and has not been audited by a person.
                "tier": e.tier().code(),
                "latin_raw": row.map(|r| r.latin_raw.clone()),
                "latin_confidence": row.map(|r| r.latin_confidence.clone()),
                "lontara_status": row.map(|r| r.lontara_status.clone()),
                "stored_lontara": row.and_then(|r| r.lontara.clone()),
            })
        })
        .collect();
    json!({
        "latin": candidate.latin,
        "modern": modern_spelling(&candidate.latin),
        "tier": tier_json(candidate.tier),
        "inserted_codas": candidate.inserted_codas,
        "reencode": match candidate.reencode { Reencode::Exact => "exact", Reencode::ViaAlternative => "via_alternative" },
        "omitted": omitted_json(&candidate.omitted),
        "evidence": evidence,
        "evidence_strength": candidate.evidence_strength,
        // Why this candidate stands where it stands.
        "order_reason": if candidate.evidence_strength > 0 { "lexicon_evidence" } else { "fixed_rule" },
    })
}

fn decode_json(result: &DecodeResult, rows: &HashMap<(String, i32), ReadingRow>, evidence_state: Value) -> Value {
    let syllables: Vec<Value> = result
        .syllables
        .iter()
        .map(|s| {
            json!({
                "index": s.index, "text": s.text, "letter": s.letter, "sign": s.sign, "key": s.key,
                "roman_draft": s.roman_draft, "roman": s.roman, "roman_unconfirmed": s.roman_unconfirmed,
                "tier": tier_json(s.tier),
            })
        })
        .collect();

    let mut entry_ids: BTreeMap<String, ()> = BTreeMap::new();
    for c in &result.candidates {
        for e in &c.evidence {
            entry_ids.insert(e.entry_id.clone(), ());
        }
    }
    let by_entry: HashMap<&str, &ReadingRow> = rows.values().map(|r| (r.entry_id.as_str(), r)).collect();
    let entries: Value = Value::Object(
        entry_ids
            .keys()
            .filter_map(|id| {
                by_entry.get(id.as_str()).map(|r| {
                    (
                        id.clone(),
                        json!({
                            "headword_nl": r.headword_nl, "printed_page": r.printed_page, "note": r.note,
                            "gloss_en": r.gloss_en, "gloss_id": r.gloss_id, "gloss_unsure": r.gloss_unsure,
                        }),
                    )
                })
            })
            .collect(),
    );

    let skipped: Vec<Value> = result
        .skipped_evidence
        .iter()
        .map(|s| {
            let reason = match &s.reason {
                SkipReason::NotAReading => json!({ "code": "not_a_reading" }),
                SkipReason::OutOfScope(r) => reason_json(r),
            };
            json!({ "entry_id": s.entry_id, "ordinal": s.ordinal, "latin": s.latin, "reason": reason })
        })
        .collect();

    let any_evidence = result.candidates.iter().any(|c| c.evidence_strength > 0);
    json!({
        "input": result.input,
        "tier": tier_json(result.tier),
        "letter_tier": tier_json(result.letter_tier),
        "reason": result.reason.as_ref().map(reason_json),
        "syllables": syllables,
        "candidates": result.candidates.iter().map(|c| candidate_json(c, rows)).collect::<Vec<_>>(),
        "total_candidates": result.total_candidates,
        "truncated": result.truncated,
        // True when the order is only the fixed rule: no candidate has lexicon evidence.
        "order_is_fixed_rule_only": !result.candidates.is_empty() && !any_evidence,
        "entries": entries,
        "skipped_evidence": skipped,
        "evidence": evidence_state,
        "verification_failures": result.verification_failures,
    })
}

// ------------------------------------------------------------------ lexicon evidence

/// Readings whose Latin gives this Lontara (one of its outcomes), with the display data of their entries.
async fn fetch_evidence(pool: &PgPool, word: &str) -> Result<(Vec<ReadingRow>, bool), sqlx::Error> {
    let rows = sqlx::query(
        "SELECT r.entry_id, r.ordinal, r.latin_raw, r.latin_confidence, r.lontara_status, r.lontara, \
                e.headword_nl, e.printed_page, e.note, e.gloss_en, e.gloss_id, e.gloss_unsure \
         FROM lexicon_readings r JOIN lexicon_entries e ON e.id = r.entry_id \
         WHERE r.lontara_outcomes @> ARRAY[$1]::text[] \
         ORDER BY r.entry_id, r.ordinal \
         LIMIT $2",
    )
    .bind(word)
    .bind(EVIDENCE_LIMIT + 1)
    .fetch_all(pool)
    .await?;
    let truncated = rows.len() as i64 > EVIDENCE_LIMIT;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows.iter().take(EVIDENCE_LIMIT as usize) {
        out.push(ReadingRow {
            entry_id: row.try_get("entry_id")?,
            ordinal: row.try_get("ordinal")?,
            latin_raw: row.try_get("latin_raw")?,
            latin_confidence: row.try_get("latin_confidence")?,
            lontara_status: row.try_get("lontara_status")?,
            lontara: row.try_get("lontara")?,
            headword_nl: row.try_get("headword_nl")?,
            printed_page: row.try_get("printed_page")?,
            note: row.try_get("note")?,
            gloss_en: row.try_get("gloss_en")?,
            gloss_id: row.try_get("gloss_id")?,
            gloss_unsure: row.try_get("gloss_unsure")?,
        });
    }
    Ok((out, truncated))
}

fn evidence_readings(rows: &[ReadingRow]) -> (Vec<EvidenceReading>, usize) {
    let mut readings = Vec::with_capacity(rows.len());
    let mut unparsed = 0usize;
    for row in rows {
        match (LatinConfidence::parse(&row.latin_confidence), LontaraStatus::parse(&row.lontara_status)) {
            (Some(latin_confidence), Some(lontara_status)) => readings.push(EvidenceReading {
                entry_id: row.entry_id.clone(),
                ordinal: row.ordinal as u32,
                latin: row.latin_raw.clone(),
                latin_confidence,
                lontara_status,
            }),
            _ => {
                tracing::error!(entry = %row.entry_id, ordinal = row.ordinal, "lexicon reading has an unknown status");
                unparsed += 1;
            }
        }
    }
    (readings, unparsed)
}

// ------------------------------------------------------------------ handlers

pub async fn encode_handler(State(state): State<AppState>, request: Request) -> Response {
    let body: EncodeRequest = match read_json(request).await {
        Ok(body) => body,
        Err(code) => return error_response(code),
    };
    if let Err(code) = check_text(&body.text) {
        return error_response(code);
    }
    let words: Vec<&str> = body.text.split_whitespace().collect();
    if let Err(code) = check_word_count(words.len()) {
        return error_response(code);
    }
    // What the words mean: the lexicon entries of the typed spelling, or of a stem and its affixes. A failure to read the
    // lexicon is said in the answer and logged, and the encoding is still given.
    let index = state.latin_index.get_or_try_init(|| crate::latin_lookup::LatinIndex::load(&state.pool)).await;
    if let Err(error) = &index {
        tracing::error!(error = %error, "the Latin index of the lexicon could not be built");
    }
    let results: Vec<Value> = words
        .iter()
        .map(|w| {
            let mut value = encode_json(&encode(w));
            value["lookup"] = match &index {
                Ok(index) => crate::latin_lookup::lookup_json(index, w),
                Err(_) => json!({ "status": "unavailable" }),
            };
            value
        })
        .collect();
    Json(json!({ "words": results })).into_response()
}

/// POST /api/search: the Bugis words whose dictionary meaning has each word of the text as a whole word (a piece of a longer
/// word only when there is no whole-word match, and the answer says so). One answer per word, in the order typed.
pub async fn search_handler(State(state): State<AppState>, request: Request) -> Response {
    let body: SearchRequest = match read_json(request).await {
        Ok(body) => body,
        Err(code) => return error_response(code),
    };
    if let Err(code) = check_text(&body.text) {
        return error_response(code);
    }
    if body.lang != "id" && body.lang != "en" {
        return error_response("invalid_json");
    }
    let words = words_of(&body.text);
    if let Err(code) = check_word_count(words.len()) {
        return error_response(code);
    }
    let index = match state.latin_index.get_or_try_init(|| crate::latin_lookup::LatinIndex::load(&state.pool)).await {
        Ok(index) => index,
        Err(error) => {
            tracing::error!(error = %error, "the lexicon index could not be built for a search by meaning");
            return error_with_status(StatusCode::SERVICE_UNAVAILABLE, "server");
        }
    };
    let results: Vec<Value> = words.iter().map(|w| crate::latin_lookup::search_json(index, &body.lang, w)).collect();
    Json(json!({ "words": results })).into_response()
}

pub async fn decode_handler(State(state): State<AppState>, request: Request) -> Response {
    let body: DecodeRequest = match read_json(request).await {
        Ok(body) => body,
        Err(code) => return error_response(code),
    };
    if let Err(code) = check_text(&body.text) {
        return error_response(code);
    }
    let max_candidates = match body.max_candidates {
        None => DEFAULT_MAX_CANDIDATES,
        Some(n) if (1..=MAX_CANDIDATES_LIMIT as i64).contains(&n) => n as usize,
        Some(_) => return error_response("invalid_max_candidates"),
    };
    let words = split_words(&body.text);
    if let Err(code) = check_word_count(words.len()) {
        return error_response(code);
    }

    let mut results = Vec::with_capacity(words.len());
    for word in &words {
        results.push(decode_one(&state.pool, word, max_candidates).await.json);
    }
    Json(json!({ "words": results })).into_response()
}

/// The answer for one word: the engine result, the JSON that `/api/decode` returns for it, and whether the
/// lexicon evidence could be read (`ok`, `unavailable`, or `not_applicable` for a word the engine cannot read).
pub struct DecodedWord {
    pub result: DecodeResult,
    pub json: Value,
    pub evidence_status: String,
}

/// The one function that decodes a word with lexicon evidence. `/api/decode` and the manuscript page both use it.
pub async fn decode_one(pool: &PgPool, word: &str, max_candidates: usize) -> DecodedWord {
    let table = MappingTable::embedded();
    // Evidence is only looked up for a word that the engine can read at all.
    let readable = parse_word(table, word).is_ok();
    let (rows, evidence_state) = if !readable {
        (Vec::new(), json!({ "status": "not_applicable" }))
    } else {
        match fetch_evidence(pool, word).await {
            Ok((rows, truncated)) => {
                let found = rows.len();
                (rows, json!({ "status": "ok", "readings_found": found, "truncated": truncated, "limit": EVIDENCE_LIMIT }))
            }
            Err(error) => {
                // The engine still answers, without evidence, and the response says that evidence was unavailable.
                tracing::error!(error = %error, "could not read lexicon evidence");
                (Vec::new(), json!({ "status": "unavailable" }))
            }
        }
    };
    let (evidence, unparsed) = evidence_readings(&rows);
    let mut evidence_state = evidence_state;
    if unparsed > 0 {
        evidence_state["unparsed_readings"] = json!(unparsed);
    }
    let evidence_status = evidence_state["status"].as_str().unwrap_or("unknown").to_string();
    let by_key: HashMap<(String, i32), ReadingRow> =
        rows.into_iter().map(|r| ((r.entry_id.clone(), r.ordinal), r)).collect();
    let result = decode_word(table, word, &DecodeOptions { max_candidates, evidence: &evidence });
    let json = decode_json(&result, &by_key, evidence_state);
    DecodedWord { result, json, evidence_status }
}

#[cfg(test)]
mod tests {
    use super::modern_spelling;

    #[test]
    fn the_modern_spelling_comes_from_the_engine_table() {
        assert_eq!(modern_spelling("soera").as_deref(), Some("sura"));
    }

    #[test]
    fn a_reading_with_an_unknown_piece_has_no_modern_spelling_and_does_not_fail() {
        assert_eq!(modern_spelling("a-b"), None);
    }
}
