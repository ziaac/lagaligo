//! Letters and sounds (learning-path, Requirement 3): the 138 syllables of Lontara with their romanization, the tier that the
//! engine gives them, and the clip of each one.
//!
//! The syllables come from the engine (it embeds `letters.csv`). The clips and the facts about them come from
//! `audio_manifest.csv` and the folder `audio/`, read once at start. Every clip is read into memory and checked against the
//! SHA-256 of the manifest. A request names a key. The key is looked up in a map that was built from the manifest, and a path
//! is never built from a request. Nothing here decides a tier: the tier of a syllable is the one `parse_word` gives.
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use axum::{
    extract::{Path as UrlPath, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    Json,
};
use lagaligo_engine::{MappingTable, csvparse, letters::LETTERS, parse_word};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::api::error_with_status;

/// The vowels in the order of the columns of the table.
pub const VOWELS: [&str; 6] = ["a", "i", "u", "e", "o", "ae"];

const COLUMNS: [&str; 10] = ["key", "text", "flag", "audio_source", "speaker_code", "sha256", "reviewed", "reviewer", "review_date", "review_note"];

pub struct Clip {
    pub bytes: Vec<u8>,
    pub sha256: String,
}

pub struct Letters {
    /// The JSON of `GET /api/letters`, built once.
    pub json: Value,
    /// The clips by key. Only keys of the manifest are in it, and only clips whose bytes match the manifest.
    pub clips: HashMap<String, Clip>,
    /// Problems with single clips (a missing file, a wrong hash). The syllable of such a clip is shown without sound.
    pub problems: Vec<String>,
}

pub enum LettersState {
    Valid(Box<Letters>),
    Absent { reason: String },
    Invalid { problems: Vec<String> },
}

impl LettersState {
    pub fn status(&self) -> &'static str {
        match self {
            LettersState::Valid(_) => "ok",
            LettersState::Absent { .. } => "absent",
            LettersState::Invalid { .. } => "invalid",
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A key is lower case letters and an underscore, like `ka_ae`. Anything else is not a key.
pub fn is_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 16 && key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

struct ManifestRow {
    key: String,
    text: String,
    flag: String,
    audio_source: String,
    speaker_code: String,
    sha256: String,
    reviewed: String,
    reviewer: String,
    review_date: String,
    review_note: String,
}

fn read_manifest(text: &str) -> Result<Vec<ManifestRow>, String> {
    // The file of the owner starts with a byte order mark, which is not part of the name of the first column.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rows = csvparse::parse(text).map_err(|e| format!("audio_manifest.csv: {e}"))?;
    let header = rows.first().ok_or("audio_manifest.csv is empty")?;
    let mut at = Vec::new();
    for name in COLUMNS {
        at.push(header.iter().position(|h| h == name).ok_or_else(|| format!("audio_manifest.csv has no column {name}"))?);
    }
    let mut out = Vec::new();
    for (n, row) in rows.iter().enumerate().skip(1) {
        if row.len() == 1 && row[0].is_empty() {
            continue;
        }
        if row.len() != header.len() {
            return Err(format!("audio_manifest.csv line {}: {} fields, expected {}", n + 1, row.len(), header.len()));
        }
        let get = |i: usize| row[at[i]].clone();
        out.push(ManifestRow {
            key: get(0),
            text: get(1),
            flag: get(2),
            audio_source: get(3),
            speaker_code: get(4),
            sha256: get(5),
            reviewed: get(6),
            reviewer: get(7),
            review_date: get(8),
            review_note: get(9),
        });
    }
    Ok(out)
}

/// Reads the manifest and the clips from `dir` (it has `audio_manifest.csv` and `audio/`). A missing manifest is `Absent`.
/// A manifest that does not fit the letter table is `Invalid`. A clip that is missing or does not match its hash is left
/// out and reported, and its syllable is shown without sound.
pub fn load(dir: &Path) -> LettersState {
    let manifest_path = dir.join("audio_manifest.csv");
    let text = match std::fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(error) => return LettersState::Absent { reason: format!("{}: {error}", manifest_path.display()) },
    };
    let rows = match read_manifest(&text) {
        Ok(rows) => rows,
        Err(problem) => return LettersState::Invalid { problems: vec![problem] },
    };

    let syllables: Vec<_> = LETTERS.iter().filter(|r| r.kind == "syllable").collect();
    let mut problems = Vec::new();
    let mut fatal = Vec::new();
    let mut clips: HashMap<String, Clip> = HashMap::new();
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for row in &rows {
        *seen.entry(row.key.as_str()).or_default() += 1;
        let Some(letter) = syllables.iter().find(|l| l.key == row.key) else {
            fatal.push(format!("the manifest has the key {:?}, which is not a syllable of the letter table", row.key));
            continue;
        };
        if letter.text != row.text {
            fatal.push(format!("{}: the manifest text does not equal the letter table", row.key));
            continue;
        }
        if !is_key(&row.key) {
            fatal.push(format!("{:?} is not a valid key", row.key));
            continue;
        }
        let file = dir.join("audio").join(format!("{}.wav", row.key));
        match std::fs::read(&file) {
            Ok(bytes) => {
                let sha256 = sha256_hex(&bytes);
                if sha256 == row.sha256 {
                    clips.insert(row.key.clone(), Clip { bytes, sha256 });
                } else {
                    problems.push(format!("{}: the clip does not match the SHA-256 of the manifest", row.key));
                }
            }
            Err(error) => problems.push(format!("{}: the clip cannot be read: {error}", row.key)),
        }
    }
    for (key, count) in &seen {
        if *count > 1 {
            fatal.push(format!("{key} is in the manifest {count} times"));
        }
    }
    if !fatal.is_empty() {
        return LettersState::Invalid { problems: fatal };
    }

    let table = MappingTable::embedded();
    let mut consonants: Vec<&str> = Vec::new();
    let mut cells: Vec<Value> = Vec::new();
    for letter in &syllables {
        if !consonants.contains(&letter.consonant) {
            consonants.push(letter.consonant);
        }
        // The tier is what the engine gives for this syllable when it is read as Lontara, as `/api/decode` does.
        let parsed = match parse_word(table, letter.text) {
            Ok(parsed) if parsed.len() == 1 => parsed,
            other => {
                return LettersState::Invalid { problems: vec![format!("{}: the engine does not read this syllable as one syllable ({other:?})", letter.key)] };
            }
        };
        let s = &parsed[0];
        cells.push(json!({
            "key": letter.key,
            "text": letter.text,
            "consonant": letter.consonant,
            "vowel": letter.vowel_key,
            "roman": s.roman,
            "roman_unconfirmed": s.roman_unconfirmed,
            "sign": s.sign,
            "tier": s.tier.code(),
            "audio": clips.contains_key(letter.key),
        }));
    }

    // The facts about the sound, once: who spoke, whether it was reviewed, and what is not claimed.
    let mut speakers: BTreeMap<(String, String, String, String, String, String), usize> = BTreeMap::new();
    for row in &rows {
        let key = (row.speaker_code.clone(), row.audio_source.clone(), row.reviewed.clone(), row.reviewer.clone(), row.review_date.clone(), row.review_note.clone());
        *speakers.entry(key).or_default() += 1;
    }
    let speakers: Vec<Value> = speakers
        .into_iter()
        .map(|((code, source, reviewed, reviewer, date, note), clips)| {
            json!({ "speaker_code": code, "audio_source": source, "reviewed": reviewed == "yes", "reviewer": reviewer, "review_date": date, "review_note": note, "clips": clips })
        })
        .collect();
    let clipped = rows.iter().filter(|r| r.flag == "clipped").count();
    let json = json!({
        "vowels": VOWELS,
        "consonants": consonants,
        "syllables": cells,
        "speakers": speakers,
        "clips": rows.len(),
        "clipped": clipped,
    });
    LettersState::Valid(Box::new(Letters { json, clips, problems }))
}

fn unavailable() -> Response {
    error_with_status(StatusCode::SERVICE_UNAVAILABLE, "letters_unavailable")
}

pub async fn letters_handler(State(state): State<AppState>) -> Response {
    match &*state.letters {
        LettersState::Valid(letters) => Json(letters.json.clone()).into_response(),
        _ => unavailable(),
    }
}

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` for a body of `len` bytes. None when the header is not one range inside the body.
fn parse_range(value: &str, len: usize) -> Option<(usize, usize)> {
    let spec = value.strip_prefix("bytes=")?;
    if spec.contains(',') || len == 0 {
        return None;
    }
    let (from, to) = spec.split_once('-')?;
    let (start, end) = match (from.trim(), to.trim()) {
        ("", n) => {
            let n: usize = n.parse().ok().filter(|n| *n > 0)?;
            (len.saturating_sub(n), len - 1)
        }
        (a, "") => (a.parse().ok()?, len - 1),
        (a, b) => (a.parse().ok()?, b.parse::<usize>().ok()?.min(len - 1)),
    };
    (start <= end && start < len).then_some((start, end))
}

pub async fn audio_handler(State(state): State<AppState>, UrlPath(key): UrlPath<String>, request_headers: HeaderMap) -> Response {
    let letters = match &*state.letters {
        LettersState::Valid(letters) => letters,
        _ => return unavailable(),
    };
    // The key is only looked up. It is never used to build a path.
    let Some(clip) = letters.clips.get(&key) else {
        return error_with_status(StatusCode::NOT_FOUND, "letters_audio_not_found");
    };
    let etag = format!("\"{}\"", clip.sha256);
    let mut headers = HeaderMap::new();
    headers.insert(header::ETAG, HeaderValue::from_str(&etag).expect("hex digest is a valid header value"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    let matches = request_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(',').any(|candidate| candidate.trim() == etag));
    if matches {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("audio/wav"));
    // Some browsers ask for a part of a clip. One range is answered, as the standard asks.
    if let Some(value) = request_headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        let len = clip.bytes.len();
        return match parse_range(value, len) {
            Some((start, end)) => {
                headers.insert(header::CONTENT_RANGE, HeaderValue::from_str(&format!("bytes {start}-{end}/{len}")).expect("ascii"));
                (StatusCode::PARTIAL_CONTENT, headers, clip.bytes[start..=end].to_vec()).into_response()
            }
            None => {
                headers.insert(header::CONTENT_RANGE, HeaderValue::from_str(&format!("bytes */{len}")).expect("ascii"));
                (StatusCode::RANGE_NOT_SATISFIABLE, headers).into_response()
            }
        };
    }
    (StatusCode::OK, headers, clip.bytes.clone()).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_lower_case_letters_and_an_underscore() {
        assert!(is_key("ka_ae"));
        assert!(is_key("ngka_a"));
        for bad in ["", "..", "../ka_a", "ka/a", "ka_a%2f", "KA_a", "ka a", "ka_a.wav", "ka-a", "\u{1a00}"] {
            assert!(!is_key(bad), "{bad:?}");
        }
        assert!(!is_key(&"a".repeat(17)));
    }

    #[test]
    fn a_range_is_parsed_inside_the_body_only() {
        assert_eq!(parse_range("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(parse_range("bytes=90-", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=-10", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=50-500", 100), Some((50, 99)));
        assert_eq!(parse_range("bytes=100-101", 100), None);
        assert_eq!(parse_range("bytes=9-3", 100), None);
        assert_eq!(parse_range("bytes=0-1,5-6", 100), None);
        assert_eq!(parse_range("items=0-1", 100), None);
        assert_eq!(parse_range("bytes=0-1", 0), None);
    }

    #[test]
    fn the_manifest_is_read_with_a_byte_order_mark_and_windows_line_ends() {
        let header = "key,text,source_file,start_s,end_s,duration_s,peak_dbfs,flag,audio_source,speaker_code,sha256,params,reviewed,reviewer,review_date,review_note";
        let text = format!("\u{feff}{header}\r\nka_a,x,s,0,1,1,0,,human,A,abc,p,yes,A,2026-11-25,\"note, with a comma\"\r\n");
        let rows = read_manifest(&text).expect("a file with a mark and CRLF is read");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].key, "ka_a");
        assert_eq!(rows[0].review_note, "note, with a comma");
        assert_eq!(rows[0].review_date, "2026-11-25");
    }

    #[test]
    fn a_manifest_without_a_column_is_refused_by_name() {
        let error = read_manifest("key,text\r\nka_a,x\r\n").err().expect("refused");
        assert!(error.contains("sha256") || error.contains("flag"), "{error}");
    }

    #[test]
    fn a_missing_folder_is_absent_and_says_where() {
        let state = load(Path::new("/nonexistent/lontara-letters"));
        assert_eq!(state.status(), "absent");
    }
}
