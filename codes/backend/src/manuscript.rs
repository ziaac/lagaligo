//! Page file of the manuscript viewer: types, validation, loading.
//!
//! The validator works on the raw JSON value so that it can report every problem of a file
//! (unknown fields, wrong types, bad boxes) together, each with its path. Only a file without
//! errors is turned into the typed `Page`. Nothing here calls the Engine, a model, or a network.
//! The rules are numbered as in `.kiro/specs/manuscript-viewer/design.md` section 2.5.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub const MAX_LINES: usize = 60;
pub const MAX_WORDS: usize = 400;
pub const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_LONTARA_CHARS: usize = 64;
pub const MAX_NOTE_CHARS: usize = 120;
pub const MAX_METHOD_CHARS: usize = 300;
pub const MAX_CITATION_CHARS: usize = 500;
pub const MAX_LICENCE_CHARS: usize = 120;
pub const MAX_EDITION_LATIN_CHARS: usize = 64;
/// A word box may stick out of its line box by this many pixels before a warning is given.
const LINE_BOX_TOLERANCE: f64 = 0.5;
/// Slack for decimal rounding when a box is compared with the image size.
const IMAGE_BOX_TOLERANCE: f64 = 0.001;

// ---------------------------------------------------------------- types

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub format_version: u8,
    pub page_id: String,
    pub source: Source,
    pub image: Image,
    pub transcription: Transcription,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_source: Option<TextSource>,
    pub lines: Vec<Line>,
    /// Whether a person compared the lines of this page with the scan, and what that means. Never a reading by a Lontara reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub checked: bool,
    pub meaning: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub manuscript: String,
    pub holder: String,
    pub folio: String,
    pub url: String,
    pub rights: String,
    pub retrieved_on: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Image {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub alt: ImageAlt,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ImageAlt {
    pub en: String,
    pub id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    ModelDraft,
    EditionAligned,
    ReaderReviewed,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transcription {
    pub status: Status,
    pub produced_by: String,
    pub produced_on: String,
    pub reviewed_by: Option<String>,
    pub reviewed_on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TextSource {
    pub citation: String,
    pub url: String,
    pub licence: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub id: String,
    pub number: u32,
    #[serde(rename = "box")]
    pub bbox: [f64; 4],
    pub words: Vec<Word>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WordKind {
    #[default]
    Word,
    Mark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Legibility {
    Clear,
    Uncertain,
    Unreadable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Start,
    End,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub id: String,
    #[serde(default)]
    pub kind: WordKind,
    pub lontara: Option<String>,
    #[serde(rename = "box")]
    pub bbox: [f64; 4],
    pub legibility: Legibility,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition_latin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<Split>,
    #[serde(default)]
    pub box_approximate: bool,
}

impl Page {
    pub fn word_count(&self) -> usize {
        self.lines.iter().map(|line| line.words.len()).sum()
    }

    pub fn mark_count(&self) -> usize {
        self.lines
            .iter()
            .flat_map(|line| &line.words)
            .filter(|word| word.kind == WordKind::Mark)
            .count()
    }
}

// ---------------------------------------------------------------- problems

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// One finding of the validator. `path` is a JSON path such as `lines[3].words[2].box`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub severity: Severity,
    pub path: String,
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let level = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{level} {} [{}]: {}", self.path, self.code, self.message)
    }
}

pub fn errors(problems: &[Problem]) -> Vec<&Problem> {
    problems.iter().filter(|p| p.severity == Severity::Error).collect()
}

// ---------------------------------------------------------------- validation

struct Checker {
    problems: Vec<Problem>,
    version: u8,
    status: Option<String>,
    image_size: Option<(u64, u64)>,
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() { key.to_string() } else { format!("{path}.{key}") }
}

fn valid_id(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.chars().count() <= max
        && value.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| if i == 4 || i == 7 { *b == b'-' } else { b.is_ascii_digit() })
}

fn is_word_char(c: char) -> bool {
    ('\u{1A00}'..='\u{1A1D}').contains(&c)
}

fn is_mark_char(c: char) -> bool {
    c == '\u{1A1E}' || c == '\u{1A1F}'
}

impl Checker {
    fn error(&mut self, path: &str, code: &'static str, message: impl Into<String>) {
        self.problems.push(Problem { severity: Severity::Error, path: path.to_string(), code, message: message.into() });
    }

    fn warning(&mut self, path: &str, code: &'static str, message: impl Into<String>) {
        self.problems.push(Problem { severity: Severity::Warning, path: path.to_string(), code, message: message.into() });
    }

    fn object<'a>(&mut self, value: &'a Value, path: &str) -> Option<&'a Map<String, Value>> {
        match value.as_object() {
            Some(map) => Some(map),
            None => {
                self.error(path, "wrong_type", "expected an object");
                None
            }
        }
    }

    /// Rule 1: only the known fields. `v2_only` fields are rejected in a version 1 file.
    fn keys(&mut self, map: &Map<String, Value>, path: &str, required: &[&str], optional: &[&str], v2_only: &[&str]) {
        for key in map.keys() {
            let known = required.contains(&key.as_str()) || optional.contains(&key.as_str());
            if known {
                continue;
            }
            if v2_only.contains(&key.as_str()) {
                if self.version == 1 {
                    self.error(&join(path, key), "field_not_allowed_in_version", "this field exists only in format version 2");
                }
            } else {
                self.error(&join(path, key), "unknown_field", "field is not part of the format");
            }
        }
        for key in required {
            if !map.contains_key(*key) {
                self.error(&join(path, key), "missing_field", "required field is missing");
            }
        }
    }

    fn text<'a>(&mut self, map: &'a Map<String, Value>, key: &str, path: &str, max: usize) -> Option<&'a str> {
        let at = join(path, key);
        match map.get(key)? {
            Value::String(text) => {
                if text.trim().is_empty() {
                    self.error(&at, "empty_string", "text must not be empty");
                } else if text.chars().count() > max {
                    self.error(&at, "too_long", format!("at most {max} characters"));
                } else if text.chars().any(char::is_control) {
                    self.error(&at, "control_character", "control characters are not allowed");
                }
                Some(text.as_str())
            }
            _ => {
                self.error(&at, "wrong_type", "expected a string");
                None
            }
        }
    }

    fn nullable_text<'a>(&mut self, map: &'a Map<String, Value>, key: &str, path: &str, max: usize) -> Option<&'a str> {
        match map.get(key) {
            Some(Value::Null) | None => None,
            Some(_) => self.text(map, key, path, max),
        }
    }

    fn https_url(&mut self, map: &Map<String, Value>, key: &str, path: &str) {
        if let Some(url) = self.text(map, key, path, 500) {
            if !url.starts_with("https://") {
                self.error(&join(path, key), "url_not_https", "the url must start with https://");
            }
        }
    }

    fn date(&mut self, map: &Map<String, Value>, key: &str, path: &str) -> Option<()> {
        let text = self.text(map, key, path, 10)?;
        if !valid_date(text) {
            self.error(&join(path, key), "invalid_date", "expected a date as YYYY-MM-DD");
        }
        Some(())
    }

    fn id(&mut self, map: &Map<String, Value>, path: &str, max: usize) -> Option<String> {
        let at = join(path, "id");
        match map.get("id")? {
            Value::String(id) if valid_id(id, max) => Some(id.clone()),
            Value::String(_) => {
                self.error(&at, "invalid_id", format!("1 to {max} characters, only a-z, 0-9 and -"));
                None
            }
            _ => {
                self.error(&at, "wrong_type", "expected a string");
                None
            }
        }
    }

    /// Rule 8: four finite numbers, width and height above 0, inside the image.
    fn boxed(&mut self, map: &Map<String, Value>, path: &str) -> Option<[f64; 4]> {
        let at = join(path, "box");
        let values = match map.get("box")? {
            Value::Array(values) if values.len() == 4 => values,
            _ => {
                self.error(&at, "invalid_box", "expected [x, y, width, height]");
                return None;
            }
        };
        let mut numbers = [0.0_f64; 4];
        for (slot, value) in numbers.iter_mut().zip(values) {
            match value.as_f64() {
                Some(number) if number.is_finite() => *slot = number,
                _ => {
                    self.error(&at, "invalid_box", "expected four finite numbers");
                    return None;
                }
            }
        }
        let [x, y, w, h] = numbers;
        if w <= 0.0 || h <= 0.0 {
            self.error(&at, "invalid_box", "width and height must be above 0");
            return None;
        }
        if x < 0.0 || y < 0.0 {
            self.error(&at, "box_outside_image", "x and y must not be negative");
            return None;
        }
        if let Some((image_w, image_h)) = self.image_size {
            if x + w > image_w as f64 + IMAGE_BOX_TOLERANCE || y + h > image_h as f64 + IMAGE_BOX_TOLERANCE {
                self.error(&at, "box_outside_image", format!("the box leaves the image ({image_w} x {image_h})"));
                return None;
            }
        }
        Some(numbers)
    }
}

/// Validates a parsed Page file. `image_dir` is the folder that holds the Page image. When it is
/// `None` the image file itself is not checked (the declared size is still used for boxes).
/// Returns every error and warning found.
pub fn validate(value: &Value, image_dir: Option<&Path>) -> Vec<Problem> {
    let mut c = Checker { problems: Vec::new(), version: 2, status: None, image_size: None };
    let Some(root) = c.object(value, "") else {
        return c.problems;
    };
    // Rule 2. The version is read first, because the other rules depend on it.
    match root.get("format_version").and_then(Value::as_u64) {
        Some(1) => c.version = 1,
        Some(2) => c.version = 2,
        _ => {
            if root.contains_key("format_version") {
                c.error("format_version", "unsupported_version", "format_version must be 1 or 2");
            }
        }
    }
    c.keys(
        root,
        "",
        &["format_version", "page_id", "source", "image", "transcription", "lines"],
        &[],
        &["text_source", "review"],
    );
    match root.get("page_id") {
        Some(Value::String(id)) if valid_id(id, 40) => {}
        Some(_) => c.error("page_id", "invalid_id", "1 to 40 characters, only a-z, 0-9 and -"),
        None => {}
    }

    if let Some(source) = root.get("source").and_then(|v| c.object(v, "source")) {
        check_source(&mut c, source);
    }
    if let Some(image) = root.get("image").and_then(|v| c.object(v, "image")) {
        check_image(&mut c, image, image_dir);
    }
    if let Some(transcription) = root.get("transcription").and_then(|v| c.object(v, "transcription")) {
        check_transcription(&mut c, transcription);
    }
    check_text_source(&mut c, root);
    if let Some(review) = root.get("review") {
        check_review(&mut c, review);
    }
    if let Some(lines) = root.get("lines") {
        check_lines(&mut c, lines);
    }
    c.problems
}

/// The review of a page: a flag and the sentence that says what it means.
fn check_review(c: &mut Checker, review: &Value) {
    let Some(map) = c.object(review, "review") else { return };
    c.keys(map, "review", &["checked", "meaning"], &[], &[]);
    if map.get("checked").is_some_and(|v| !v.is_boolean()) {
        c.error("review.checked", "wrong_type", "expected true or false");
    }
    c.text(map, "meaning", "review", 300);
}

fn check_source(c: &mut Checker, source: &Map<String, Value>) {
    // Rule 3.
    c.keys(source, "source", &["manuscript", "holder", "folio", "url", "rights", "retrieved_on"], &[], &[]);
    for key in ["manuscript", "holder", "folio", "rights"] {
        c.text(source, key, "source", 300);
    }
    c.https_url(source, "url", "source");
    c.date(source, "retrieved_on", "source");
}

fn check_image(c: &mut Checker, image: &Map<String, Value>, dir: Option<&Path>) -> Option<()> {
    c.keys(image, "image", &["file", "width", "height", "alt"], &[], &[]);
    if let Some(alt) = image.get("alt").and_then(|v| c.object(v, "image.alt")) {
        c.keys(alt, "image.alt", &["en", "id"], &[], &[]);
        c.text(alt, "en", "image.alt", 300);
        c.text(alt, "id", "image.alt", 300);
    }
    let mut size = [None, None];
    for (slot, key) in size.iter_mut().zip(["width", "height"]) {
        match image.get(key) {
            Some(value) => match value.as_u64() {
                Some(n) if n > 0 && n <= u32::MAX as u64 => *slot = Some(n),
                _ => c.error(&join("image", key), "invalid_image_size", "expected a whole number above 0"),
            },
            None => {}
        }
    }
    if let [Some(w), Some(h)] = size {
        c.image_size = Some((w, h));
    }
    let file = c.text(image, "file", "image", 200)?;
    // Rule 4.
    if file.contains('/') || file.contains('\\') || file.contains("..") {
        c.error("image.file", "invalid_image_file", "the file name must not contain a path");
        return None;
    }
    let dir = dir?;
    let path = dir.join(file);
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => {
            c.error("image.file", "image_file_missing", format!("{file} was not found next to the Page file"));
            return None;
        }
    };
    if metadata.len() > MAX_IMAGE_BYTES {
        c.error("image.file", "image_too_large", format!("the image is {} bytes, the limit is {MAX_IMAGE_BYTES}", metadata.len()));
        return None;
    }
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            c.error("image.file", "image_unreadable", format!("the file could not be read: {error}"));
            return None;
        }
    };
    match imagesize::image_type(&bytes) {
        Ok(imagesize::ImageType::Jpeg | imagesize::ImageType::Png | imagesize::ImageType::Webp) => {}
        Ok(_) => c.error("image.file", "image_type_not_supported", "the image must be a JPEG, a PNG or a WebP file"),
        Err(error) => c.error("image.file", "image_unreadable", format!("the image type could not be read: {error}")),
    }
    match imagesize::blob_size(&bytes) {
        Ok(real) => {
            if let [Some(w), Some(h)] = size {
                if real.width as u64 != w || real.height as u64 != h {
                    c.error(
                        "image",
                        "image_size_mismatch",
                        format!("declared {w} x {h}, the file is {} x {}", real.width, real.height),
                    );
                }
            }
        }
        Err(error) => c.error("image.file", "image_unreadable", format!("the size could not be read: {error}")),
    }
    Some(())
}

fn check_transcription(c: &mut Checker, t: &Map<String, Value>) {
    c.keys(t, "transcription", &["status", "produced_by", "produced_on", "reviewed_by", "reviewed_on"], &[], &["method"]);
    c.text(t, "produced_by", "transcription", 300);
    c.date(t, "produced_on", "transcription");
    // Rule 5.
    match t.get("status").and_then(Value::as_str) {
        Some(status @ ("model_draft" | "reader_reviewed")) => c.status = Some(status.to_string()),
        Some("edition_aligned") => {
            if c.version == 1 {
                c.error("transcription.status", "status_not_allowed_in_version", "edition_aligned needs format version 2");
            }
            c.status = Some("edition_aligned".to_string());
        }
        Some(_) => c.error("transcription.status", "invalid_status", "expected model_draft, edition_aligned or reader_reviewed"),
        None => {
            if t.contains_key("status") {
                c.error("transcription.status", "wrong_type", "expected a string");
            }
        }
    }
    let by = c.nullable_text(t, "reviewed_by", "transcription", 200).is_some();
    let on = t.get("reviewed_on").map(|v| !v.is_null()).unwrap_or(false);
    if on {
        c.date(t, "reviewed_on", "transcription");
    }
    match c.status.as_deref() {
        Some("reader_reviewed") => {
            if !by {
                c.error("transcription.reviewed_by", "reviewer_required", "reader_reviewed needs a named reviewer");
            }
            if !on {
                c.error("transcription.reviewed_on", "reviewer_required", "reader_reviewed needs a review date");
            }
        }
        Some(_) => {
            if by || on {
                c.error("transcription", "reviewer_not_allowed", "reviewed_by and reviewed_on must be null unless the status is reader_reviewed");
            }
        }
        None => {}
    }
    // Rule 6, method.
    let method = c.nullable_text(t, "method", "transcription", MAX_METHOD_CHARS).is_some();
    if c.status.as_deref() == Some("edition_aligned") && c.version == 2 && !method {
        c.error("transcription.method", "missing_field", "edition_aligned needs a method");
    }
}

fn check_text_source(c: &mut Checker, root: &Map<String, Value>) {
    // Rule 6, text_source.
    let edition = c.status.as_deref() == Some("edition_aligned");
    match root.get("text_source") {
        Some(value) => {
            if c.version == 1 || !edition {
                if c.version == 2 {
                    c.error("text_source", "field_not_allowed_for_status", "text_source is only for the status edition_aligned");
                }
                return;
            }
            if let Some(source) = c.object(value, "text_source") {
                c.keys(source, "text_source", &["citation", "url", "licence"], &[], &[]);
                c.text(source, "citation", "text_source", MAX_CITATION_CHARS);
                c.https_url(source, "url", "text_source");
                c.text(source, "licence", "text_source", MAX_LICENCE_CHARS);
            }
        }
        None => {
            if edition && c.version == 2 {
                c.error("text_source", "missing_field", "edition_aligned needs text_source");
            }
        }
    }
}

struct WordFacts {
    kind: WordKind,
    split: Option<Split>,
    edition_latin: Option<String>,
    lontara: Option<String>,
}

fn check_lines(c: &mut Checker, lines: &Value) {
    let Some(lines) = lines.as_array() else {
        c.error("lines", "wrong_type", "expected a list");
        return;
    };
    if lines.is_empty() {
        c.error("lines", "empty_list", "the page needs at least one line");
    }
    // Rule 12.
    if lines.len() > MAX_LINES {
        c.error("lines", "too_many_lines", format!("at most {MAX_LINES} lines"));
    }
    let mut line_ids = HashSet::new();
    let mut word_ids = HashSet::new();
    let mut numbers = HashSet::new();
    let mut total_words = 0usize;
    // (number, per word facts) of every line that could be read, for the split pairing.
    let mut facts_by_line: Vec<(u64, String, Vec<WordFacts>)> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let path = format!("lines[{i}]");
        let Some(map) = c.object(line, &path) else { continue };
        c.keys(map, &path, &["id", "number", "box", "words"], &[], &[]);
        // Rule 7.
        if let Some(id) = c.id(map, &path, 20) {
            if !line_ids.insert(id) {
                c.error(&join(&path, "id"), "duplicate_id", "line ids must be unique");
            }
        }
        let number = match map.get("number") {
            Some(value) => match value.as_u64() {
                Some(n) if n > 0 && n <= u32::MAX as u64 => {
                    if !numbers.insert(n) {
                        c.error(&join(&path, "number"), "duplicate_number", "line numbers must be unique");
                    }
                    Some(n)
                }
                _ => {
                    c.error(&join(&path, "number"), "invalid_number", "expected a whole number above 0");
                    None
                }
            },
            None => None,
        };
        let line_box = c.boxed(map, &path);
        let Some(words) = map.get("words") else { continue };
        let Some(words) = words.as_array() else {
            c.error(&join(&path, "words"), "wrong_type", "expected a list");
            continue;
        };
        if words.is_empty() {
            c.error(&join(&path, "words"), "empty_list", "a line needs at least one word");
        }
        total_words += words.len();
        let mut facts = Vec::new();
        for (j, word) in words.iter().enumerate() {
            let word_path = format!("{path}.words[{j}]");
            if let Some(fact) = check_word(c, word, &word_path, line_box, &mut word_ids) {
                facts.push(fact);
            }
        }
        if let Some(number) = number {
            if facts.len() == words.len() {
                facts_by_line.push((number, join(&path, "words"), facts));
            }
        }
    }
    if total_words > MAX_WORDS {
        c.error("lines", "too_many_words", format!("at most {MAX_WORDS} words"));
    }
    check_split_pairs(c, &mut facts_by_line);
}

fn check_word(
    c: &mut Checker,
    value: &Value,
    path: &str,
    line_box: Option<[f64; 4]>,
    ids: &mut HashSet<String>,
) -> Option<WordFacts> {
    let map = c.object(value, path)?;
    c.keys(
        map,
        path,
        &["id", "lontara", "box", "legibility"],
        &["kind", "note"],
        &["edition_latin", "split", "box_approximate"],
    );
    let mut ok = true;
    match c.id(map, path, 24) {
        Some(id) => {
            if !ids.insert(id) {
                c.error(&join(path, "id"), "duplicate_id", "word ids must be unique");
                ok = false;
            }
        }
        None => ok = false,
    }
    let kind = match map.get("kind").and_then(Value::as_str) {
        None if !map.contains_key("kind") => WordKind::Word,
        Some("word") => WordKind::Word,
        Some("mark") => WordKind::Mark,
        _ => {
            c.error(&join(path, "kind"), "invalid_kind", "expected word or mark");
            ok = false;
            WordKind::Word
        }
    };
    let legibility = match map.get("legibility").and_then(Value::as_str) {
        Some("clear") => Some(Legibility::Clear),
        Some("uncertain") => Some(Legibility::Uncertain),
        Some("unreadable") => Some(Legibility::Unreadable),
        Some(_) => {
            c.error(&join(path, "legibility"), "invalid_legibility", "expected clear, uncertain or unreadable");
            None
        }
        None => {
            if map.contains_key("legibility") {
                c.error(&join(path, "legibility"), "wrong_type", "expected a string");
            }
            None
        }
    };
    if let Some(boxed) = c.boxed(map, path) {
        // Rule 9.
        if let Some([lx, ly, lw, lh]) = line_box {
            let [x, y, w, h] = boxed;
            let t = LINE_BOX_TOLERANCE;
            if x < lx - t || y < ly - t || x + w > lx + lw + t || y + h > ly + lh + t {
                c.warning(&join(path, "box"), "word_box_outside_line_box", "the word box is not inside its line box");
            }
        }
    }
    // Rule 10.
    let lontara = match map.get("lontara") {
        Some(Value::Null) => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(_) => {
            c.error(&join(path, "lontara"), "wrong_type", "expected a string or null");
            None
        }
        None => None,
    };
    let at = join(path, "lontara");
    match (&lontara, legibility) {
        (None, Some(Legibility::Unreadable)) | (Some(_), Some(Legibility::Clear | Legibility::Uncertain)) => {}
        (None, Some(_)) if map.contains_key("lontara") => {
            c.error(&at, "lontara_required", "lontara may be null only when legibility is unreadable")
        }
        (Some(_), Some(Legibility::Unreadable)) => c.error(&at, "lontara_not_allowed", "an unreadable word has lontara null"),
        _ => {}
    }
    if let Some(text) = &lontara {
        let count = text.chars().count();
        if text.is_empty() || count > MAX_LONTARA_CHARS {
            c.error(&at, "invalid_lontara", format!("1 to {MAX_LONTARA_CHARS} characters"));
        } else if kind == WordKind::Word && !text.chars().all(is_word_char) {
            c.error(&at, "invalid_lontara", "a word has only the code points U+1A00 to U+1A1D, no spaces and no marks");
        } else if kind == WordKind::Mark && !text.chars().all(is_mark_char) {
            c.error(&at, "invalid_lontara", "a mark has only U+1A1E or U+1A1F");
        }
    }
    if kind == WordKind::Mark && legibility != Some(Legibility::Clear) && legibility.is_some() {
        c.error(&join(path, "legibility"), "mark_must_be_clear", "a mark has legibility clear");
    }
    // Rule 13.
    c.text(map, "note", path, MAX_NOTE_CHARS);

    // Rule 6, per word. Version 1 problems of these fields are reported by `keys`.
    let edition = c.status.as_deref() == Some("edition_aligned");
    let mut edition_latin = None;
    if c.version == 2 {
        match map.get("edition_latin") {
            Some(_) if !edition => {
                c.error(&join(path, "edition_latin"), "field_not_allowed_for_status", "edition_latin is only for the status edition_aligned");
            }
            Some(_) if kind == WordKind::Mark => {
                c.error(&join(path, "edition_latin"), "field_not_allowed_for_mark", "a mark has no edition_latin");
            }
            Some(_) => edition_latin = c.text(map, "edition_latin", path, MAX_EDITION_LATIN_CHARS).map(str::to_string),
            None => {
                if edition && kind == WordKind::Word {
                    c.error(&join(path, "edition_latin"), "missing_field", "edition_aligned needs edition_latin on every word");
                }
            }
        }
        if map.contains_key("box_approximate") && !map["box_approximate"].is_boolean() {
            c.error(&join(path, "box_approximate"), "wrong_type", "expected true or false");
        }
    }
    let split = match (c.version, map.get("split")) {
        (2, Some(value)) => {
            let split = match value.as_str() {
                Some("start") => Some(Split::Start),
                Some("end") => Some(Split::End),
                _ => {
                    c.error(&join(path, "split"), "invalid_split", "expected start or end");
                    None
                }
            };
            if !edition {
                c.error(&join(path, "split"), "field_not_allowed_for_status", "split is only for the status edition_aligned");
            } else if kind == WordKind::Mark {
                c.error(&join(path, "split"), "field_not_allowed_for_mark", "a mark cannot be split");
            }
            split
        }
        _ => None,
    };
    if split.is_some() && legibility.is_some() && legibility != Some(Legibility::Uncertain) {
        c.error(&join(path, "legibility"), "split_must_be_uncertain", "a split word has legibility uncertain");
    }
    if !ok {
        return None;
    }
    Some(WordFacts { kind, split, edition_latin, lontara })
}

/// Rule 11: a `start` word is the last word of its line and the first word of the next line (by
/// number) is the `end` word with the same `edition_latin`. The joined text must fit the limit.
fn check_split_pairs(c: &mut Checker, lines: &mut [(u64, String, Vec<WordFacts>)]) {
    lines.sort_by_key(|(number, _, _)| *number);
    for index in 0..lines.len() {
        let words_path = lines[index].1.clone();
        let count = lines[index].2.len();
        for (j, word) in lines[index].2.iter().enumerate() {
            let at = format!("{words_path}[{j}].split");
            match word.split {
                Some(Split::Start) => {
                    if j + 1 != count {
                        c.error(&at, "split_pair_invalid", "a start word must be the last word of its line");
                        continue;
                    }
                    let next = lines.get(index + 1).and_then(|(_, _, words)| words.first());
                    match next {
                        Some(end) if end.split == Some(Split::End) && end.edition_latin == word.edition_latin => {
                            let joined = word.lontara.as_deref().unwrap_or("").chars().count()
                                + end.lontara.as_deref().unwrap_or("").chars().count();
                            if joined > MAX_LONTARA_CHARS {
                                c.error(&at, "split_joined_too_long", format!("the joined word has {joined} characters, the limit is {MAX_LONTARA_CHARS}"));
                            }
                            if word.kind != WordKind::Word || end.kind != WordKind::Word {
                                c.error(&at, "split_pair_invalid", "both parts of a split word must be words");
                            }
                        }
                        _ => c.error(
                            &at,
                            "split_pair_invalid",
                            "the first word of the next line must have split end and the same edition_latin",
                        ),
                    }
                }
                Some(Split::End) => {
                    let previous = index.checked_sub(1).and_then(|p| lines[p].2.last());
                    let ok = j == 0
                        && previous.is_some_and(|start| start.split == Some(Split::Start) && start.edition_latin == word.edition_latin);
                    if !ok {
                        c.error(
                            &at,
                            "split_pair_invalid",
                            "an end word must be the first word of its line, after a start word with the same edition_latin",
                        );
                    }
                }
                None => {}
            }
        }
    }
}

// ---------------------------------------------------------------- loading

/// A page that passed validation, with its image.
#[derive(Debug, Clone)]
pub struct LoadedPage {
    pub page: Page,
    pub image_path: PathBuf,
    /// The SHA-256 of the bytes that were validated. The image is read from disk when it is asked for, and the endpoint serves
    /// it only when its hash is still this one, so that a page of a volume does not keep every scan in memory.
    pub image_sha256: String,
    /// `image/jpeg`, `image/png` or `image/webp`, from the bytes.
    pub image_type: &'static str,
    pub warnings: Vec<Problem>,
    /// The verses of the edition next to the page. Their problems never stop the page.
    pub verses: crate::verses::VersesState,
}

impl LoadedPage {
    pub fn image_content_type(&self) -> &'static str {
        self.image_type
    }
}

/// `image/jpeg`, `image/png` or `image/webp`, from the bytes (the validator accepts only these three).
pub fn image_type_of(bytes: &[u8]) -> &'static str {
    match imagesize::image_type(bytes) {
        Ok(imagesize::ImageType::Png) => "image/png",
        Ok(imagesize::ImageType::Webp) => "image/webp",
        _ => "image/jpeg",
    }
}

/// The SHA-256 of some bytes, in lower case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

impl LoadedPage {
    /// Whether this page has been compared with the scan by a person. A page without the field has not.
    pub fn checked(&self) -> bool {
        self.page.review.as_ref().is_some_and(|r| r.checked)
    }
}

#[derive(Debug, Clone)]
pub enum LoadResult {
    /// No Page file in the folder.
    Absent { reason: String },
    /// A file exists but is not usable. Every problem is listed.
    Invalid(Vec<Problem>),
    Valid(Box<LoadedPage>),
}

impl LoadResult {
    pub fn status(&self) -> &'static str {
        match self {
            LoadResult::Absent { .. } => "absent",
            LoadResult::Invalid(_) => "invalid",
            LoadResult::Valid(_) => "ok",
        }
    }
}

/// Validates the bytes of a Page file. Returns the page only when there is no error.
pub fn parse(bytes: &[u8], image_dir: Option<&Path>) -> (Option<Page>, Vec<Problem>) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return (None, vec![fatal("", "utf8_bom", "the file must be UTF-8 without a byte order mark")]);
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => return (None, vec![fatal("", "invalid_utf8", format!("the file is not UTF-8: {error}"))]),
    };
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            return (None, vec![fatal("", "invalid_json", format!("line {}, column {}: {error}", error.line(), error.column()))]);
        }
    };
    let problems = validate(&value, image_dir);
    if !errors(&problems).is_empty() {
        return (None, problems);
    }
    match serde_json::from_value::<Page>(value) {
        Ok(page) => (Some(page), problems),
        Err(error) => {
            let mut problems = problems;
            problems.push(fatal("", "internal_mismatch", format!("the validator accepted a file that the types reject: {error}")));
            (None, problems)
        }
    }
}

fn fatal(path: &str, code: &'static str, message: impl Into<String>) -> Problem {
    Problem { severity: Severity::Error, path: path.to_string(), code, message: message.into() }
}

/// Loads the demo page from a folder. The demo shows exactly one page, so exactly one `.json`
/// file is expected. A missing or invalid page never stops the service. The caller logs the result.
pub fn load(dir: &Path) -> LoadResult {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => return LoadResult::Absent { reason: format!("folder {} cannot be read: {error}", dir.display()) },
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        // The verses file lies next to the Page file and is not a Page file.
        .filter(|path| !path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(crate::verses::SUFFIX)))
        .collect();
    files.sort();
    let file = match files.as_slice() {
        [] => return LoadResult::Absent { reason: format!("no .json Page file in {}", dir.display()) },
        [one] => one.clone(),
        _ => {
            return LoadResult::Invalid(vec![fatal(
                "",
                "more_than_one_page",
                format!("the demo shows exactly one page, found {} .json files", files.len()),
            )]);
        }
    };
    load_file(dir, &file)
}

/// Loads one Page file of a folder, its image and its verses.
pub fn load_file(dir: &Path, file: &Path) -> LoadResult {
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) => return LoadResult::Invalid(vec![fatal("", "unreadable_file", format!("{}: {error}", file.display()))]),
    };
    let (page, problems) = parse(&bytes, Some(dir));
    let Some(page) = page else { return LoadResult::Invalid(problems) };
    let image_path = dir.join(&page.image.file);
    let image_bytes = match std::fs::read(&image_path) {
        Ok(bytes) => bytes,
        Err(error) => return LoadResult::Invalid(vec![fatal("image.file", "unreadable_file", format!("{}: {error}", image_path.display()))]),
    };
    let image_sha256 = sha256_hex(&image_bytes);
    let image_type = image_type_of(&image_bytes);
    let verses = crate::verses::load(dir, file, &page);
    LoadResult::Valid(Box::new(LoadedPage { page, image_path, image_sha256, image_type, warnings: problems, verses }))
}
