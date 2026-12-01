//! Tests of the Page file validator (design section 2.5, one test or group per rule).
//! The fixtures hold invented data. The real Page file is tested at the end.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use lagaligo_backend::manuscript::{self, LoadResult, Legibility, Page, Problem, Severity, Split, Status, WordKind};
use serde_json::{Value, json};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A folder in the system temp folder that is removed when the value is dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("lagaligo-ms-{}-{tag}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The first bytes of a PNG file (signature and the IHDR chunk). Enough for the size check.
/// It is not a complete image and is never served.
fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

fn fixture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manuscript").join(name);
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("fixture json")
}

/// Validates a value with a folder that holds a fake image of 1000 x 1500.
fn check(value: &Value) -> Vec<Problem> {
    let dir = TempDir::new("check");
    std::fs::write(dir.0.join("fake.png"), png_header(1000, 1500)).unwrap();
    manuscript::validate(value, Some(&dir.0))
}

fn mutated(name: &str, edit: impl FnOnce(&mut Value)) -> Vec<Problem> {
    let mut value = fixture(name);
    edit(&mut value);
    check(&value)
}

/// Replaces a value, or adds the field when the parent object exists but the field does not.
fn set(value: &mut Value, pointer: &str, new: Value) {
    if let Some(slot) = value.pointer_mut(pointer) {
        *slot = new;
        return;
    }
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let parent = value.pointer_mut(parent).unwrap_or_else(|| panic!("no parent of {pointer}"));
    parent.as_object_mut().unwrap_or_else(|| panic!("{pointer}: parent is not an object")).insert(key.to_string(), new);
}

fn remove(value: &mut Value, pointer: &str) {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    value.pointer_mut(parent).unwrap().as_object_mut().unwrap().remove(key);
}

fn has(problems: &[Problem], path: &str, code: &str) -> bool {
    problems.iter().any(|p| p.path == path && p.code == code && p.severity == Severity::Error)
}

#[track_caller]
fn assert_error(problems: &[Problem], path: &str, code: &str) {
    assert!(has(problems, path, code), "expected error {code} at {path}, got:\n{}", dump(problems));
}

fn dump(problems: &[Problem]) -> String {
    problems.iter().map(|p| format!("  {p}")).collect::<Vec<_>>().join("\n")
}

fn error_count(problems: &[Problem]) -> usize {
    manuscript::errors(problems).len()
}

// ---------------------------------------------------------------- good files

#[test]
fn good_v1_and_v2_files_have_no_errors() {
    for name in ["v1.json", "v2.json"] {
        let problems = check(&fixture(name));
        assert_eq!(error_count(&problems), 0, "{name}:\n{}", dump(&problems));
        assert!(problems.is_empty(), "{name} should have no warning either:\n{}", dump(&problems));
    }
}

#[test]
fn good_files_parse_into_typed_pages() {
    let dir = TempDir::new("typed");
    std::fs::write(dir.0.join("fake.png"), png_header(1000, 1500)).unwrap();
    let v2 = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manuscript/v2.json")).unwrap();
    let (page, problems) = manuscript::parse(&v2, Some(&dir.0));
    let page: Page = page.unwrap_or_else(|| panic!("{}", dump(&problems)));
    assert_eq!(page.transcription.status, Status::EditionAligned);
    assert_eq!(page.word_count(), 7);
    assert_eq!(page.mark_count(), 1);
    let start = &page.lines[0].words[2];
    assert_eq!(start.split, Some(Split::Start));
    assert_eq!(start.legibility, Legibility::Uncertain);
    assert!(start.box_approximate);
    assert_eq!(page.lines[0].words[1].kind, WordKind::Mark);
    assert_eq!(page.lines[1].words[2].lontara, None);
    assert_eq!(page.text_source.as_ref().unwrap().licence, "none, invented");

    let v1 = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manuscript/v1.json")).unwrap();
    let (page, problems) = manuscript::parse(&v1, Some(&dir.0));
    let page = page.unwrap_or_else(|| panic!("{}", dump(&problems)));
    assert_eq!(page.format_version, 1);
    assert_eq!(page.transcription.status, Status::ModelDraft);
    assert!(page.text_source.is_none());
    assert!(!page.lines[0].words[0].box_approximate);
}

#[test]
fn reader_reviewed_with_a_named_reviewer_is_accepted() {
    let problems = mutated("v1.json", |v| {
        set(v, "/transcription/status", json!("reader_reviewed"));
        set(v, "/transcription/reviewed_by", json!("A. Reader"));
        set(v, "/transcription/reviewed_on", json!("2026-03-04"));
    });
    assert_eq!(error_count(&problems), 0, "{}", dump(&problems));
}

// ---------------------------------------------------------------- rule 1: fields and file

#[test]
fn rule1_unknown_fields_are_rejected_at_every_level() {
    let problems = mutated("v2.json", |v| {
        set(v, "/latin_reading", json!("x"));
        set(v, "/source/extra", json!(1));
        set(v, "/lines/0/words/0/candidates", json!([]));
        set(v, "/lines/0/tier", json!("proven"));
    });
    assert_error(&problems, "latin_reading", "unknown_field");
    assert_error(&problems, "source.extra", "unknown_field");
    assert_error(&problems, "lines[0].words[0].candidates", "unknown_field");
    assert_error(&problems, "lines[0].tier", "unknown_field");
}

#[test]
fn rule1_version_2_fields_are_rejected_in_a_version_1_file() {
    let problems = mutated("v1.json", |v| {
        set(v, "/text_source", json!({ "citation": "x", "url": "https://x.invalid", "licence": "y" }));
        set(v, "/transcription/method", json!("m"));
        set(v, "/lines/0/words/0/edition_latin", json!("ki"));
        set(v, "/lines/0/words/0/split", json!("start"));
        set(v, "/lines/0/words/0/box_approximate", json!(true));
    });
    assert_error(&problems, "text_source", "field_not_allowed_in_version");
    assert_error(&problems, "transcription.method", "field_not_allowed_in_version");
    assert_error(&problems, "lines[0].words[0].edition_latin", "field_not_allowed_in_version");
    assert_error(&problems, "lines[0].words[0].split", "field_not_allowed_in_version");
    assert_error(&problems, "lines[0].words[0].box_approximate", "field_not_allowed_in_version");
}

#[test]
fn rule1_edition_aligned_needs_version_2() {
    let problems = mutated("v1.json", |v| set(v, "/transcription/status", json!("edition_aligned")));
    assert_error(&problems, "transcription.status", "status_not_allowed_in_version");
}

#[test]
fn rule1_missing_required_fields_are_named() {
    let problems = mutated("v2.json", |v| {
        remove(v, "/page_id");
        remove(v, "/source/holder");
        remove(v, "/lines/1/words/0/legibility");
    });
    assert_error(&problems, "page_id", "missing_field");
    assert_error(&problems, "source.holder", "missing_field");
    assert_error(&problems, "lines[1].words[0].legibility", "missing_field");
}

#[test]
fn rule1_bad_json_and_bad_encoding_are_rejected() {
    let (page, problems) = manuscript::parse(b"{ not json", None);
    assert!(page.is_none());
    assert_error(&problems, "", "invalid_json");
    let (_, problems) = manuscript::parse(&[0xEF, 0xBB, 0xBF, b'{', b'}'], None);
    assert_error(&problems, "", "utf8_bom");
    let (_, problems) = manuscript::parse(&[b'{', 0xFF, 0xFE, b'}'], None);
    assert_error(&problems, "", "invalid_utf8");
    let (_, problems) = manuscript::parse(b"[1, 2]", None);
    assert_error(&problems, "", "wrong_type");
}

// ---------------------------------------------------------------- rule 2 and 3

#[test]
fn rule2_version_and_page_id() {
    let problems = mutated("v2.json", |v| {
        set(v, "/format_version", json!(3));
        set(v, "/page_id", json!("Bad Id"));
    });
    assert_error(&problems, "format_version", "unsupported_version");
    assert_error(&problems, "page_id", "invalid_id");
    let problems = mutated("v2.json", |v| set(v, "/page_id", json!("a".repeat(41))));
    assert_error(&problems, "page_id", "invalid_id");
}

#[test]
fn rule3_source_fields() {
    let problems = mutated("v2.json", |v| {
        set(v, "/source/url", json!("http://example.invalid/x"));
        set(v, "/source/rights", json!(""));
        set(v, "/source/retrieved_on", json!("25 November 2026"));
    });
    assert_error(&problems, "source.url", "url_not_https");
    assert_error(&problems, "source.rights", "empty_string");
    assert_error(&problems, "source.retrieved_on", "invalid_date");
}

// ---------------------------------------------------------------- rule 4: image

#[test]
fn rule4_image_file_missing_and_path_names() {
    let dir = TempDir::new("noimage");
    let problems = manuscript::validate(&fixture("v2.json"), Some(&dir.0));
    assert_error(&problems, "image.file", "image_file_missing");
    let problems = mutated("v2.json", |v| set(v, "/image/file", json!("../fake.png")));
    assert_error(&problems, "image.file", "invalid_image_file");
    let problems = mutated("v2.json", |v| set(v, "/image/file", json!("sub/fake.png")));
    assert_error(&problems, "image.file", "invalid_image_file");
}

#[test]
fn rule4_declared_size_must_equal_the_real_size() {
    let problems = mutated("v2.json", |v| set(v, "/image/width", json!(999)));
    assert_error(&problems, "image", "image_size_mismatch");
    let problems = mutated("v2.json", |v| set(v, "/image/height", json!(0)));
    assert_error(&problems, "image.height", "invalid_image_size");
}

#[test]
fn rule4_image_too_large_and_unreadable() {
    let dir = TempDir::new("big");
    let mut bytes = png_header(1000, 1500);
    bytes.resize(manuscript::MAX_IMAGE_BYTES as usize + 1, 0);
    std::fs::write(dir.0.join("fake.png"), bytes).unwrap();
    let problems = manuscript::validate(&fixture("v2.json"), Some(&dir.0));
    assert_error(&problems, "image.file", "image_too_large");

    let dir = TempDir::new("junk");
    std::fs::write(dir.0.join("fake.png"), b"this is not an image").unwrap();
    let problems = manuscript::validate(&fixture("v2.json"), Some(&dir.0));
    assert_error(&problems, "image.file", "image_unreadable");
}

// ---------------------------------------------------------------- rule 5: status and reviewer

#[test]
fn rule5_status_and_reviewer_fields() {
    let problems = mutated("v2.json", |v| set(v, "/transcription/status", json!("verified")));
    assert_error(&problems, "transcription.status", "invalid_status");
    let problems = mutated("v1.json", |v| set(v, "/transcription/reviewed_by", json!("Somebody")));
    assert_error(&problems, "transcription", "reviewer_not_allowed");
    let problems = mutated("v1.json", |v| set(v, "/transcription/status", json!("reader_reviewed")));
    assert_error(&problems, "transcription.reviewed_by", "reviewer_required");
    assert_error(&problems, "transcription.reviewed_on", "reviewer_required");
}

// ---------------------------------------------------------------- rule 6: edition_aligned

#[test]
fn rule6_edition_aligned_needs_method_text_source_and_edition_latin() {
    let problems = mutated("v2.json", |v| {
        remove(v, "/transcription/method");
        remove(v, "/text_source");
        remove(v, "/lines/2/words/0/edition_latin");
    });
    assert_error(&problems, "transcription.method", "missing_field");
    assert_error(&problems, "text_source", "missing_field");
    assert_error(&problems, "lines[2].words[0].edition_latin", "missing_field");
}

#[test]
fn rule6_text_source_fields_are_checked() {
    let problems = mutated("v2.json", |v| {
        set(v, "/text_source/url", json!("http://example.invalid"));
        set(v, "/text_source/licence", json!(""));
        set(v, "/text_source/citation", json!("c".repeat(501)));
    });
    assert_error(&problems, "text_source.url", "url_not_https");
    assert_error(&problems, "text_source.licence", "empty_string");
    assert_error(&problems, "text_source.citation", "too_long");
}

#[test]
fn rule6_edition_fields_are_not_allowed_for_other_statuses() {
    let problems = mutated("v2.json", |v| set(v, "/transcription/status", json!("model_draft")));
    assert_error(&problems, "text_source", "field_not_allowed_for_status");
    assert_error(&problems, "lines[0].words[0].edition_latin", "field_not_allowed_for_status");
    assert_error(&problems, "lines[0].words[2].split", "field_not_allowed_for_status");
}

#[test]
fn rule6_a_mark_has_no_edition_latin_and_cannot_be_split() {
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/0/words/1/edition_latin", json!("."));
        set(v, "/lines/0/words/1/split", json!("end"));
    });
    assert_error(&problems, "lines[0].words[1].edition_latin", "field_not_allowed_for_mark");
    assert_error(&problems, "lines[0].words[1].split", "field_not_allowed_for_mark");
}

// ---------------------------------------------------------------- rule 7: ids and numbers

#[test]
fn rule7_ids_and_numbers() {
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/1/words/0/id", json!("b1w1"));
        set(v, "/lines/1/id", json!("b1"));
        set(v, "/lines/2/number", json!(1));
        set(v, "/lines/0/words/2/id", json!("Bad_Id"));
    });
    assert_error(&problems, "lines[1].words[0].id", "duplicate_id");
    assert_error(&problems, "lines[1].id", "duplicate_id");
    assert_error(&problems, "lines[2].number", "duplicate_number");
    assert_error(&problems, "lines[0].words[2].id", "invalid_id");
    let problems = mutated("v2.json", |v| set(v, "/lines/0/number", json!(0)));
    assert_error(&problems, "lines[0].number", "invalid_number");
}

// ---------------------------------------------------------------- rule 8 and 9: boxes

#[test]
fn rule8_boxes_are_numbers_inside_the_image() {
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/0/words/0/box", json!([100, 100, 0, 100]));
        set(v, "/lines/0/box", json!([100, 100, 800]));
        set(v, "/lines/1/box", json!([100, 250, "wide", 100]));
        set(v, "/lines/2/words/0/box", json!([900, 400, 200, 100]));
    });
    assert_error(&problems, "lines[0].words[0].box", "invalid_box");
    assert_error(&problems, "lines[0].box", "invalid_box");
    assert_error(&problems, "lines[1].box", "invalid_box");
    assert_error(&problems, "lines[2].words[0].box", "box_outside_image");
    let problems = mutated("v2.json", |v| set(v, "/lines/0/box", json!([-1, 100, 800, 100])));
    assert_error(&problems, "lines[0].box", "box_outside_image");
}

#[test]
fn rule9_a_word_box_outside_its_line_box_is_only_a_warning() {
    let problems = mutated("v2.json", |v| set(v, "/lines/2/words/0/box", json!([100, 400, 900, 100])));
    assert_eq!(error_count(&problems), 0, "{}", dump(&problems));
    let warning = problems.iter().find(|p| p.code == "word_box_outside_line_box").expect("a warning");
    assert_eq!(warning.severity, Severity::Warning);
    assert_eq!(warning.path, "lines[2].words[0].box");
}

// ---------------------------------------------------------------- rule 10: lontara and legibility

#[test]
fn rule10_lontara_characters() {
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/0/words/0/lontara", json!("abc"));
        set(v, "/lines/1/words/1/lontara", json!("\u{1A00} \u{1A01}"));
        set(v, "/lines/2/words/0/lontara", json!("\u{1A00}\u{1A1E}"));
        set(v, "/lines/0/words/1/lontara", json!("\u{1A00}"));
    });
    assert_error(&problems, "lines[0].words[0].lontara", "invalid_lontara");
    assert_error(&problems, "lines[1].words[1].lontara", "invalid_lontara");
    assert_error(&problems, "lines[2].words[0].lontara", "invalid_lontara");
    assert_error(&problems, "lines[0].words[1].lontara", "invalid_lontara");
}

#[test]
fn rule10_length_and_empty() {
    let problems = mutated("v2.json", |v| set(v, "/lines/2/words/0/lontara", json!("\u{1A00}".repeat(65))));
    assert_error(&problems, "lines[2].words[0].lontara", "invalid_lontara");
    let problems = mutated("v2.json", |v| set(v, "/lines/2/words/0/lontara", json!("")));
    assert_error(&problems, "lines[2].words[0].lontara", "invalid_lontara");
    let problems = mutated("v2.json", |v| set(v, "/lines/2/words/0/lontara", json!("\u{1A00}".repeat(64))));
    assert_eq!(error_count(&problems), 0, "64 characters is allowed:\n{}", dump(&problems));
}

#[test]
fn rule10_null_lontara_exactly_when_unreadable() {
    let problems = mutated("v2.json", |v| set(v, "/lines/2/words/0/lontara", Value::Null));
    assert_error(&problems, "lines[2].words[0].lontara", "lontara_required");
    let problems = mutated("v2.json", |v| set(v, "/lines/1/words/2/lontara", json!("\u{1A00}")));
    assert_error(&problems, "lines[1].words[2].lontara", "lontara_not_allowed");
    let problems = mutated("v2.json", |v| set(v, "/lines/2/words/0/legibility", json!("blurry")));
    assert_error(&problems, "lines[2].words[0].legibility", "invalid_legibility");
}

#[test]
fn rule10_a_mark_is_clear_and_has_only_mark_characters() {
    let problems = mutated("v2.json", |v| set(v, "/lines/0/words/1/legibility", json!("uncertain")));
    assert_error(&problems, "lines[0].words[1].legibility", "mark_must_be_clear");
    let problems = mutated("v2.json", |v| set(v, "/lines/0/words/1/kind", json!("punctuation")));
    assert_error(&problems, "lines[0].words[1].kind", "invalid_kind");
}

// ---------------------------------------------------------------- rule 11: split pairs

#[test]
fn rule11_split_pairs_must_match() {
    // The start word is not the last word of its line.
    let problems = mutated("v2.json", |v| {
        remove(v, "/lines/0/words/2/split");
        set(v, "/lines/0/words/0/split", json!("start"));
        set(v, "/lines/0/words/0/legibility", json!("uncertain"));
    });
    assert_error(&problems, "lines[0].words[0].split", "split_pair_invalid");
    // The end word of the pair is gone.
    let problems = mutated("v2.json", |v| remove(v, "/lines/1/words/0/split"));
    assert_error(&problems, "lines[0].words[2].split", "split_pair_invalid");
    // The edition words differ.
    let problems = mutated("v2.json", |v| set(v, "/lines/1/words/0/edition_latin", json!("other")));
    assert_error(&problems, "lines[0].words[2].split", "split_pair_invalid");
    assert_error(&problems, "lines[1].words[0].split", "split_pair_invalid");
    // An end word that is not first in its line.
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/1/words/1/split", json!("end"));
        set(v, "/lines/1/words/1/legibility", json!("uncertain"));
        set(v, "/lines/1/words/1/edition_latin", json!("gaga"));
    });
    assert_error(&problems, "lines[1].words[1].split", "split_pair_invalid");
    // A start word on the last line has no next line.
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/2/words/0/split", json!("start"));
        set(v, "/lines/2/words/0/legibility", json!("uncertain"));
    });
    assert_error(&problems, "lines[2].words[0].split", "split_pair_invalid");
}

#[test]
fn rule11_split_words_are_uncertain_and_the_joined_word_fits() {
    let problems = mutated("v2.json", |v| set(v, "/lines/0/words/2/legibility", json!("clear")));
    assert_error(&problems, "lines[0].words[2].legibility", "split_must_be_uncertain");
    let problems = mutated("v2.json", |v| {
        set(v, "/lines/0/words/2/lontara", json!("\u{1A00}".repeat(40)));
        set(v, "/lines/1/words/0/lontara", json!("\u{1A00}".repeat(40)));
    });
    assert_error(&problems, "lines[0].words[2].split", "split_joined_too_long");
}

#[test]
fn rule11_pairs_follow_the_line_number_not_the_file_order() {
    let problems = mutated("v2.json", |v| {
        let lines = v["lines"].as_array_mut().unwrap();
        lines.swap(0, 1);
    });
    assert_eq!(error_count(&problems), 0, "{}", dump(&problems));
}

// ---------------------------------------------------------------- rule 12 and 13: counts, notes

fn many_lines(count: usize) -> Value {
    let mut value = fixture("v1.json");
    let lines: Vec<Value> = (1..=count)
        .map(|n| {
            json!({ "id": format!("m{n}"), "number": n, "box": [0, 0, 10, 10],
                "words": [{ "id": format!("m{n}w"), "lontara": "\u{1A00}", "box": [0, 0, 10, 10], "legibility": "clear" }] })
        })
        .collect();
    value["lines"] = Value::Array(lines);
    value
}

#[test]
fn rule12_counts() {
    let problems = check(&many_lines(60));
    assert_eq!(error_count(&problems), 0, "{}", dump(&problems));
    let problems = check(&many_lines(61));
    assert_error(&problems, "lines", "too_many_lines");

    let mut value = fixture("v1.json");
    let words: Vec<Value> = (1..=401)
        .map(|n| json!({ "id": format!("w{n}"), "lontara": "\u{1A00}", "box": [0, 0, 10, 10], "legibility": "clear" }))
        .collect();
    value["lines"] = json!([{ "id": "big", "number": 1, "box": [0, 0, 10, 10], "words": words }]);
    assert_error(&check(&value), "lines", "too_many_words");
    value["lines"][0]["words"].as_array_mut().unwrap().pop();
    let problems = check(&value);
    assert!(!has(&problems, "lines", "too_many_words"), "400 words are allowed");
}

#[test]
fn rule13_notes() {
    let problems = mutated("v2.json", |v| set(v, "/lines/0/words/0/note", json!("n".repeat(121))));
    assert_error(&problems, "lines[0].words[0].note", "too_long");
    let problems = mutated("v2.json", |v| set(v, "/lines/0/words/0/note", json!("line\nbreak")));
    assert_error(&problems, "lines[0].words[0].note", "control_character");
    let problems = mutated("v2.json", |v| set(v, "/lines/0/words/0/note", json!("n".repeat(120))));
    assert_eq!(error_count(&problems), 0, "{}", dump(&problems));
}

// ---------------------------------------------------------------- all problems together

#[test]
fn every_problem_is_reported_together() {
    let problems = mutated("v2.json", |v| {
        set(v, "/page_id", json!("BAD"));
        set(v, "/source/url", json!("http://x.invalid"));
        set(v, "/lines/0/words/0/lontara", json!("abc"));
        set(v, "/lines/2/words/0/box", json!([0, 0, 0, 0]));
        set(v, "/lines/1/words/2/id", json!("b1w1"));
        set(v, "/surprise", json!(true));
    });
    assert!(error_count(&problems) >= 6, "{}", dump(&problems));
    for (path, code) in [
        ("page_id", "invalid_id"),
        ("source.url", "url_not_https"),
        ("lines[0].words[0].lontara", "invalid_lontara"),
        ("lines[2].words[0].box", "invalid_box"),
        ("lines[1].words[2].id", "duplicate_id"),
        ("surprise", "unknown_field"),
    ] {
        assert_error(&problems, path, code);
    }
}

// ---------------------------------------------------------------- loading a folder

fn write_page(dir: &Path, name: &str, fixture_name: &str) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manuscript").join(fixture_name);
    std::fs::copy(src, dir.join(name)).unwrap();
}

#[test]
fn load_valid_absent_invalid_and_more_than_one() {
    let dir = TempDir::new("load-ok");
    write_page(&dir.0, "page.json", "v2.json");
    std::fs::write(dir.0.join("fake.png"), png_header(1000, 1500)).unwrap();
    match manuscript::load(&dir.0) {
        LoadResult::Valid(loaded) => {
            assert_eq!(loaded.page.page_id, "fake-v2");
            assert_eq!(loaded.image_sha256.len(), 64);
            assert!(loaded.warnings.is_empty());
        }
        other => panic!("expected a valid page, got {}", other.status()),
    }

    let empty = TempDir::new("load-empty");
    assert!(matches!(manuscript::load(&empty.0), LoadResult::Absent { .. }));
    assert!(matches!(manuscript::load(&empty.0.join("missing")), LoadResult::Absent { .. }));

    let bad = TempDir::new("load-bad");
    std::fs::write(bad.0.join("page.json"), b"{ \"format_version\": 2 }").unwrap();
    match manuscript::load(&bad.0) {
        LoadResult::Invalid(problems) => assert!(problems.len() >= 4, "{}", dump(&problems)),
        other => panic!("expected invalid, got {}", other.status()),
    }

    write_page(&dir.0, "page-2.json", "v1.json");
    match manuscript::load(&dir.0) {
        LoadResult::Invalid(problems) => assert_error(&problems, "", "more_than_one_page"),
        other => panic!("expected invalid, got {}", other.status()),
    }
}

#[test]
fn load_reports_the_status_words_used_by_health() {
    assert_eq!(LoadResult::Absent { reason: String::new() }.status(), "absent");
    assert_eq!(LoadResult::Invalid(vec![]).status(), "invalid");
}

// ---------------------------------------------------------------- the real Page file

fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/manuscript/vol1")
}

#[test]
fn the_real_page_file_is_accepted_and_has_the_known_numbers() {
    let loaded = match manuscript::load_file(&real_dir(), &real_dir().join("page-001.json")) {
        LoadResult::Valid(loaded) => loaded,
        LoadResult::Invalid(problems) => panic!("the real Page file is invalid:\n{}", dump(&problems)),
        LoadResult::Absent { reason } => panic!("the real Page file is absent: {reason}"),
    };
    for warning in &loaded.warnings {
        println!("warning on the real page: {warning}");
    }
    let page = &loaded.page;
    assert_eq!(page.format_version, 2);
    assert_eq!(page.page_id, "nbg188-part1-p001");
    assert_eq!(page.transcription.status, Status::EditionAligned);
    assert_eq!((page.image.width, page.image.height), (2717, 4441));
    assert_eq!(page.lines.len(), 22);
    assert_eq!(page.word_count(), 218);
    assert_eq!(page.mark_count(), 0);
    let words: Vec<_> = page.lines.iter().flat_map(|line| &line.words).collect();
    assert_eq!(words.iter().filter(|w| w.legibility == Legibility::Clear).count(), 194);
    assert_eq!(words.iter().filter(|w| w.legibility == Legibility::Uncertain).count(), 24);
    assert_eq!(words.iter().filter(|w| w.split == Some(Split::Start)).count(), 12);
    assert_eq!(words.iter().filter(|w| w.split == Some(Split::End)).count(), 12);
    assert!(words.iter().all(|w| w.box_approximate));
    assert!(words.iter().all(|w| w.edition_latin.is_some()));
    let source = page.text_source.as_ref().expect("text_source");
    assert!(source.citation.contains("2017"));
    assert!(source.licence.contains("CC BY-NC 4.0"));
}
