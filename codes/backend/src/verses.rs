//! The verses of the demo page: the Bugis text and the Indonesian translation of the 2017 edition, verse by verse,
//! each verse with the manuscript lines that it falls on (`<page>.verses.json`, supplied by the owner).
//!
//! The file is validated against the Page file. A broken file turns the verses off and says why, it never shows half
//! of them. The Backend serves the text as stored: it does not translate, shorten or change it.
use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::manuscript::{Page, Problem, Severity, TextSource};

pub const MAX_VERSES: usize = 200;
pub const MAX_LINES_PER_VERSE: usize = 4;
pub const MAX_VERSE_CHARS: usize = 600;
pub const MAX_METHOD_CHARS: usize = 600;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Title {
    pub line: u32,
    pub bugis: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Verse {
    pub n: u32,
    pub bugis: String,
    pub id: String,
    pub lines: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Verses {
    pub format_version: u8,
    pub page_id: String,
    /// The title of the work. Only the first page of the volume has it; on the other pages it is null.
    #[serde(default)]
    pub title: Option<Title>,
    pub verses: Vec<Verse>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    pub text_source: TextSource,
}

/// What was found next to the Page file.
#[derive(Debug, Clone)]
pub enum VersesState {
    /// No verses file. The manuscript page works without it.
    Absent,
    /// A file exists but is not usable. Every problem is listed, and none of the verses is served.
    Invalid(Vec<Problem>),
    Valid(Box<Verses>),
}

impl VersesState {
    pub fn status(&self) -> &'static str {
        match self {
            VersesState::Absent => "absent",
            VersesState::Invalid(_) => "invalid",
            VersesState::Valid(_) => "ok",
        }
    }
}

fn problem(severity: Severity, path: &str, code: &'static str, message: impl Into<String>) -> Problem {
    Problem { severity, path: path.to_string(), code, message: message.into() }
}

fn error(path: &str, code: &'static str, message: impl Into<String>) -> Problem {
    problem(Severity::Error, path, code, message)
}

/// The citation without the page numbers: "..., 2017, pp. 62-65" gives "..., 2017". The Page file and the verses file
/// cite different page ranges of the same edition (the translation runs further), so only the part before is compared.
fn citation_stem(citation: &str) -> &str {
    citation.split(", pp.").next().unwrap_or(citation).trim()
}

fn text<'a>(map: &'a Map<String, Value>, key: &str, path: &str, max: usize, out: &mut Vec<Problem>) -> Option<&'a str> {
    let at = format!("{path}.{key}");
    match map.get(key) {
        None => {
            out.push(error(&at, "missing_field", "this field is required"));
            None
        }
        Some(Value::String(s)) if s.trim().is_empty() => {
            out.push(error(&at, "empty_text", "the text is empty"));
            None
        }
        Some(Value::String(s)) if s.chars().count() > max => {
            out.push(error(&at, "text_too_long", format!("more than {max} characters")));
            None
        }
        // A tab is white space, as the edition text was copied. Any other control character is an error.
        Some(Value::String(s)) if s.chars().any(|c| c.is_control() && c != '\t') => {
            out.push(error(&at, "control_character", "the text has a control character"));
            None
        }
        Some(Value::String(s)) => Some(s),
        Some(_) => {
            out.push(error(&at, "wrong_type", "expected text"));
            None
        }
    }
}

fn unknown_keys(map: &Map<String, Value>, path: &str, known: &[&str], out: &mut Vec<Problem>) {
    for key in map.keys() {
        if !known.contains(&key.as_str()) {
            out.push(error(&format!("{path}.{key}"), "unknown_field", "this field is not known"));
        }
    }
}

/// Validates the verses file against the Page file. The rules are those of Requirement 6.1 of the learning-path spec.
pub fn validate(value: &Value, page: &Page) -> Vec<Problem> {
    let mut out = Vec::new();
    let Some(root) = value.as_object() else {
        return vec![error("", "wrong_type", "expected an object")];
    };
    unknown_keys(root, "", &["format_version", "page_id", "title", "verses", "method", "text_source"], &mut out);
    match root.get("format_version").and_then(Value::as_u64) {
        Some(1) => {}
        Some(other) => out.push(error("format_version", "unsupported_version", format!("format version {other} is not known, expected 1"))),
        None => out.push(error("format_version", "missing_field", "the format version is required")),
    }
    match root.get("page_id").and_then(Value::as_str) {
        Some(id) if id == page.page_id => {}
        Some(id) => out.push(error("page_id", "page_id_mismatch", format!("{id} is not the page {} of the Page file", page.page_id))),
        None => out.push(error("page_id", "missing_field", "the page id is required")),
    }
    let lines: HashSet<u64> = page.lines.iter().map(|l| u64::from(l.number)).collect();

    match root.get("title").and_then(Value::as_object) {
        Some(title) => {
            unknown_keys(title, "title", &["line", "bugis", "id"], &mut out);
            match title.get("line").and_then(Value::as_u64) {
                Some(n) if lines.contains(&n) => {}
                Some(n) => out.push(error("title.line", "unknown_line", format!("line {n} is not a line of the page"))),
                None => out.push(error("title.line", "missing_field", "the title line is required")),
            }
            text(title, "bugis", "title", MAX_VERSE_CHARS, &mut out);
            text(title, "id", "title", MAX_VERSE_CHARS, &mut out);
        }
        // The title stands only on the first page of the volume. A page without it says so with null.
        None if matches!(root.get("title"), Some(Value::Null)) => {}
        None => out.push(error("title", "missing_field", "the title is required, or null on a page without it")),
    }
    // A tab in a text is kept as one space when the verses are served. It is reported, so that it is not silent.
    for (path, text) in texts_with_tabs(root) {
        out.push(problem(Severity::Warning, &path, "tab_in_text", format!("a tab in the text is shown as a space: {text:?}")));
    }

    match root.get("verses").and_then(Value::as_array) {
        Some(verses) if verses.is_empty() => out.push(error("verses", "no_verses", "the file has no verse")),
        Some(verses) if verses.len() > MAX_VERSES => out.push(error("verses", "too_many_verses", format!("more than {MAX_VERSES} verses"))),
        Some(verses) => {
            for (i, verse) in verses.iter().enumerate() {
                let path = format!("verses[{i}]");
                let Some(map) = verse.as_object() else {
                    out.push(error(&path, "wrong_type", "expected an object"));
                    continue;
                };
                unknown_keys(map, &path, &["n", "bugis", "id", "lines"], &mut out);
                match map.get("n").and_then(Value::as_u64) {
                    Some(n) if n == i as u64 + 1 => {}
                    Some(n) => out.push(error(&format!("{path}.n"), "verse_number", format!("verse number {n} where {} is expected, the numbers run 1, 2, 3 without a gap", i + 1))),
                    None => out.push(error(&format!("{path}.n"), "missing_field", "the verse number is required")),
                }
                text(map, "bugis", &path, MAX_VERSE_CHARS, &mut out);
                text(map, "id", &path, MAX_VERSE_CHARS, &mut out);
                match map.get("lines").and_then(Value::as_array) {
                    Some(list) if list.is_empty() => out.push(error(&format!("{path}.lines"), "no_lines", "a verse falls on at least one line")),
                    Some(list) if list.len() > MAX_LINES_PER_VERSE => {
                        out.push(error(&format!("{path}.lines"), "too_many_lines", format!("more than {MAX_LINES_PER_VERSE} lines")))
                    }
                    Some(list) => {
                        let mut last = 0u64;
                        for (j, item) in list.iter().enumerate() {
                            let at = format!("{path}.lines[{j}]");
                            match item.as_u64() {
                                Some(n) if !lines.contains(&n) => out.push(error(&at, "unknown_line", format!("line {n} is not a line of the page"))),
                                Some(n) if n <= last => out.push(error(&at, "lines_not_ascending", "the lines must be in ascending order, without repeats")),
                                Some(n) => last = n,
                                None => out.push(error(&at, "wrong_type", "expected a line number")),
                            }
                        }
                    }
                    None => out.push(error(&format!("{path}.lines"), "missing_field", "the lines are required")),
                }
            }
        }
        None => out.push(error("verses", "missing_field", "the verses are required")),
    }

    if let Some(method) = root.get("method") {
        match method.as_str() {
            Some(s) if !s.trim().is_empty() && s.chars().count() <= MAX_METHOD_CHARS => {}
            _ => out.push(error("method", "bad_method", format!("the method is text of 1 to {MAX_METHOD_CHARS} characters"))),
        }
    }

    match (root.get("text_source").and_then(Value::as_object), page.text_source.as_ref()) {
        (Some(source), Some(page_source)) => {
            unknown_keys(source, "text_source", &["citation", "url", "licence"], &mut out);
            let get = |k: &str| source.get(k).and_then(Value::as_str).unwrap_or("");
            if citation_stem(get("citation")) != citation_stem(&page_source.citation) || get("citation").is_empty() {
                out.push(error("text_source.citation", "source_mismatch", "the edition is not the one that the Page file cites"));
            }
            if get("licence") != page_source.licence {
                out.push(error("text_source.licence", "source_mismatch", "the licence is not the one of the Page file"));
            }
            if get("url") != page_source.url {
                out.push(error("text_source.url", "source_mismatch", "the url is not the one of the Page file"));
            }
        }
        (None, _) => out.push(error("text_source", "missing_field", "the source of the text is required")),
        (Some(_), None) => out.push(error("text_source", "source_mismatch", "the Page file has no text source to compare with")),
    }
    out
}

fn texts_with_tabs(root: &Map<String, Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (i, verse) in root.get("verses").and_then(Value::as_array).into_iter().flatten().enumerate() {
        for key in ["bugis", "id"] {
            if let Some(s) = verse.get(key).and_then(Value::as_str).filter(|s| s.contains('\t')) {
                out.push((format!("verses[{i}].{key}"), s.to_string()));
            }
        }
    }
    out
}

/// Runs of white space (spaces and tabs) as one space, without white space at the ends.
fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Validates the bytes of a verses file. Returns the verses only when there is no error.
pub fn parse(bytes: &[u8], page: &Page) -> (Option<Verses>, Vec<Problem>) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return (None, vec![error("", "utf8_bom", "the file must be UTF-8 without a byte order mark")]);
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(e) => return (None, vec![error("", "invalid_utf8", format!("the file is not UTF-8: {e}"))]),
    };
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(e) => return (None, vec![error("", "invalid_json", format!("line {}, column {}: {e}", e.line(), e.column()))]),
    };
    let problems = validate(&value, page);
    if problems.iter().any(|p| p.severity == Severity::Error) {
        return (None, problems);
    }
    match serde_json::from_value::<Verses>(value) {
        Ok(mut verses) => {
            for verse in &mut verses.verses {
                if verse.bugis.contains('\t') {
                    verse.bugis = one_space(&verse.bugis);
                }
                if verse.id.contains('\t') {
                    verse.id = one_space(&verse.id);
                }
            }
            (Some(verses), problems)
        }
        Err(e) => {
            let mut problems = problems;
            problems.push(error("", "internal_mismatch", format!("the validator accepted a file that the types reject: {e}")));
            (None, problems)
        }
    }
}

/// Reads `<page file stem>.verses.json` from the folder of the Page file.
pub fn load(dir: &std::path::Path, page_file: &std::path::Path, page: &Page) -> VersesState {
    let Some(stem) = page_file.file_stem().and_then(|s| s.to_str()) else { return VersesState::Absent };
    let path = dir.join(format!("{stem}{SUFFIX}"));
    if !path.exists() {
        return VersesState::Absent;
    }
    match std::fs::read(&path) {
        Ok(bytes) => match parse(&bytes, page) {
            (Some(verses), _) => VersesState::Valid(Box::new(verses)),
            (None, problems) => VersesState::Invalid(problems),
        },
        Err(e) => VersesState::Invalid(vec![error("", "unreadable_file", format!("{}: {e}", path.display()))]),
    }
}

/// The end of the name of a verses file. The loader of the Page file must not take such a file for a Page file.
pub const SUFFIX: &str = ".verses.json";
