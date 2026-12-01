//! Tests of the verses file of the demo page: one test per rule of the validator (learning-path, Requirement 6.1),
//! the loader that must not take the verses file for a Page file, and the endpoint.
//! The mutations start from the real page and the real verses file of the project.
mod common;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use common::{TestDb, request};
use lagaligo_backend::manuscript::{self, LoadResult, Page, Problem};
use lagaligo_backend::verses::{self, VersesState};
use serde_json::{Value, json};

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("lagaligo-verses-{}-{tag}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/manuscript/vol1")
}

fn real_page() -> Page {
    let bytes = std::fs::read(real_dir().join("page-001.json")).expect("page file");
    let (page, problems) = manuscript::parse(&bytes, Some(&real_dir()));
    page.unwrap_or_else(|| panic!("the real page is invalid: {problems:?}"))
}

fn real_verses() -> Value {
    serde_json::from_str(&std::fs::read_to_string(real_dir().join("page-001.verses.json")).expect("verses file")).expect("json")
}

fn codes(problems: &[Problem]) -> Vec<&'static str> {
    problems.iter().map(|p| p.code).collect()
}

fn mutated(edit: impl FnOnce(&mut Value)) -> Vec<Problem> {
    let mut value = real_verses();
    edit(&mut value);
    verses::validate(&value, &real_page())
}

#[test]
fn the_real_verses_file_is_accepted_with_the_known_numbers() {
    let bytes = std::fs::read(real_dir().join("page-001.verses.json")).unwrap();
    let (parsed, problems) = verses::parse(&bytes, &real_page());
    let parsed = parsed.unwrap_or_else(|| panic!("the real verses file is invalid: {problems:?}"));
    assert!(problems.is_empty());
    assert_eq!(parsed.verses.len(), 43);
    assert_eq!(parsed.title.as_ref().expect("page 1 has the title").line, 1);
    // The page of volume 1 (2026-12-02) places verse 6 on lines 4 and 5. The first page file placed it on line 4 alone (25 and 18).
    assert_eq!(parsed.verses.iter().filter(|v| v.lines.len() == 1).count(), 24);
    assert_eq!(parsed.verses.iter().filter(|v| v.lines.len() == 2).count(), 19);
    assert!(parsed.text_source.citation.contains("pp. 62-65"));
}

#[test]
fn the_loader_takes_the_verses_file_for_verses_and_not_for_a_second_page() {
    match manuscript::load_file(&real_dir(), &real_dir().join("page-001.json")) {
        LoadResult::Valid(loaded) => {
            assert_eq!(loaded.page.page_id, "nbg188-part1-p001");
            assert!(matches!(loaded.verses, VersesState::Valid(_)));
        }
        other => panic!("the real folder must load: {}", other.status()),
    }
}

#[test]
fn a_wrong_format_version_a_wrong_page_and_an_unknown_field_are_errors() {
    assert!(codes(&mutated(|v| v["format_version"] = json!(2))).contains(&"unsupported_version"));
    assert!(codes(&mutated(|v| v["page_id"] = json!("other-page"))).contains(&"page_id_mismatch"));
    assert!(codes(&mutated(|v| v["extra"] = json!(1))).contains(&"unknown_field"));
    assert!(codes(&mutated(|v| v["verses"][0]["extra"] = json!(1))).contains(&"unknown_field"));
}

#[test]
fn the_title_must_name_a_line_of_the_page_and_have_text() {
    assert!(codes(&mutated(|v| v["title"]["line"] = json!(99))).contains(&"unknown_line"));
    assert!(codes(&mutated(|v| v["title"]["bugis"] = json!(""))).contains(&"empty_text"));
    assert!(codes(&mutated(|v| {
        v.as_object_mut().unwrap().remove("title");
    }))
    .contains(&"missing_field"));
}

#[test]
fn verses_are_numbered_from_one_without_a_gap_and_have_text() {
    assert!(codes(&mutated(|v| v["verses"][5]["n"] = json!(9))).contains(&"verse_number"));
    assert!(codes(&mutated(|v| {
        v["verses"].as_array_mut().unwrap().remove(3);
    }))
    .contains(&"verse_number"));
    assert!(codes(&mutated(|v| v["verses"][0]["bugis"] = json!("   "))).contains(&"empty_text"));
    assert!(codes(&mutated(|v| v["verses"][0]["id"] = json!(""))).contains(&"empty_text"));
    assert!(codes(&mutated(|v| v["verses"][0]["id"] = json!("a".repeat(700)))).contains(&"text_too_long"));
    assert!(codes(&mutated(|v| v["verses"] = json!([]))).contains(&"no_verses"));
}

#[test]
fn the_lines_of_a_verse_exist_ascend_and_are_not_empty() {
    assert!(codes(&mutated(|v| v["verses"][0]["lines"] = json!([2, 99]))).contains(&"unknown_line"));
    assert!(codes(&mutated(|v| v["verses"][0]["lines"] = json!([]))).contains(&"no_lines"));
    assert!(codes(&mutated(|v| v["verses"][0]["lines"] = json!([3, 2]))).contains(&"lines_not_ascending"));
    assert!(codes(&mutated(|v| v["verses"][0]["lines"] = json!([2, 2]))).contains(&"lines_not_ascending"));
    assert!(codes(&mutated(|v| v["verses"][0]["lines"] = json!([2, 3, 4, 5, 6]))).contains(&"too_many_lines"));
}

#[test]
fn the_text_source_must_be_the_edition_of_the_page_file() {
    assert!(codes(&mutated(|v| v["text_source"]["licence"] = json!("CC BY 4.0"))).contains(&"source_mismatch"));
    assert!(codes(&mutated(|v| v["text_source"]["url"] = json!("https://example.org/"))).contains(&"source_mismatch"));
    assert!(codes(&mutated(|v| v["text_source"]["citation"] = json!("Another book, 2001, pp. 1-2"))).contains(&"source_mismatch"));
    assert!(codes(&mutated(|v| {
        v.as_object_mut().unwrap().remove("text_source");
    }))
    .contains(&"missing_field"));
    // Other page numbers of the same edition are accepted.
    let citation = real_verses()["text_source"]["citation"].as_str().unwrap().replace("pp. 62-65", "pp. 62-70");
    assert!(mutated(|v| v["text_source"]["citation"] = json!(citation)).is_empty());
}

#[test]
fn bytes_that_are_not_json_utf8_without_a_bom_are_refused() {
    let page = real_page();
    assert_eq!(codes(&verses::parse(b"\xEF\xBB\xBF{}", &page).1), ["utf8_bom"]);
    assert_eq!(codes(&verses::parse(b"\xFF\xFE", &page).1), ["invalid_utf8"]);
    assert_eq!(codes(&verses::parse(b"{not json", &page).1), ["invalid_json"]);
}

/// A copy of the real page folder with the given verses file (or without one).
fn folder_with(verses_text: Option<&str>) -> TempDir {
    let dir = TempDir::new("copy");
    for name in ["page-001.json", "page-001.jpg"] {
        std::fs::copy(real_dir().join(name), dir.0.join(name)).unwrap();
    }
    if let Some(text) = verses_text {
        std::fs::write(dir.0.join("page-001.verses.json"), text).unwrap();
    }
    dir
}

#[test]
fn a_missing_verses_file_leaves_the_page_working_and_a_broken_one_turns_only_the_verses_off() {
    let absent = folder_with(None);
    match manuscript::load(&absent.0) {
        LoadResult::Valid(loaded) => assert!(matches!(loaded.verses, VersesState::Absent)),
        other => panic!("the page must load without verses: {}", other.status()),
    }
    let broken = folder_with(Some("{\"format_version\": 1}"));
    match manuscript::load(&broken.0) {
        LoadResult::Valid(loaded) => match &loaded.verses {
            VersesState::Invalid(problems) => assert!(!problems.is_empty()),
            other => panic!("the verses must be invalid: {}", other.status()),
        },
        other => panic!("a broken verses file must not stop the page: {}", other.status()),
    }
}

#[tokio::test]
async fn the_endpoint_serves_the_verses_as_stored_and_never_half_of_them() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    let (status, body) = request(&addr, "GET", "/api/manuscript/pages/nbg188-part1-p001/verses", None).await;
    assert_eq!(status, 200);
    assert_eq!(body["verses"], real_verses(), "served exactly as stored");
    let (status, body) = request(&addr, "GET", "/api/manuscript/pages/unknown/verses", None).await;
    assert_eq!((status, body["error"]["code"].as_str()), (404, Some("page_not_found")));

    let broken = folder_with(Some("{\"format_version\": 1}"));
    let addr = db.serve_with_manuscript(&broken.0).await;
    let (status, body) = request(&addr, "GET", "/api/manuscript/pages/nbg188-part1-p001/verses", None).await;
    assert_eq!((status, body["error"]["code"].as_str()), (503, Some("verses_unavailable")));
    assert!(body.get("verses").is_none());
    let (status, _) = request(&addr, "GET", "/api/manuscript/pages/nbg188-part1-p001/text", None).await;
    assert_eq!(status, 200, "the page itself still works");

    let absent = folder_with(None);
    let addr = db.serve_with_manuscript(&absent.0).await;
    let (status, body) = request(&addr, "GET", "/api/manuscript/pages/nbg188-part1-p001/verses", None).await;
    assert_eq!((status, body["error"]["code"].as_str()), (503, Some("verses_unavailable")));
    db.cleanup().await;
}

#[tokio::test]
async fn the_index_cites_the_pages_of_the_translation_when_the_verses_are_served() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    let (_, body) = request(&addr, "GET", "/api/manuscript", None).await;
    let citation = body["pages"][0]["text_source"]["citation"].as_str().unwrap().to_string();
    assert!(citation.ends_with("pp. 62-65"), "with verses: {citation}");

    let absent = folder_with(None);
    let addr = db.serve_with_manuscript(&absent.0).await;
    let (_, body) = request(&addr, "GET", "/api/manuscript", None).await;
    let citation = body["pages"][0]["text_source"]["citation"].as_str().unwrap().to_string();
    // The Page file of volume 1 cites the same pages as its verses file (the first page file said pp. 62-64).
    assert!(citation.ends_with("pp. 62-65"), "without verses the citation of the Page file: {citation}");
    db.cleanup().await;
}
