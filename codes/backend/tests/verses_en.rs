//! Tests of the English of the verses: every English file of the project matches the verses that its page serves, a
//! file whose Indonesian, numbers, title or text are wrong is not used at all, and the endpoint serves the English beside
//! the verses, or null.
mod common;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use common::{TestDb, request};
use lagaligo_backend::manuscript;
use lagaligo_backend::verses::{self, Verses};
use lagaligo_backend::verses_en::{self, SUFFIX};
use serde_json::Value;
static COUNTER: AtomicU32 = AtomicU32::new(0);
struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("lagaligo-verses-en-{}-{tag}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const PAGE_1: &str = "nbg188-part1-p001";
fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/manuscript/vol1")
}
fn english_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data/verses-en")
}
fn page_1_verses() -> Verses {
    let page_bytes = std::fs::read(real_dir().join("page-001.json")).expect("page file");
    let (page, problems) = manuscript::parse(&page_bytes, Some(&real_dir()));
    let page = page.unwrap_or_else(|| panic!("the real page is invalid: {problems:?}"));
    let bytes = std::fs::read(real_dir().join("page-001.verses.json")).expect("verses file");
    verses::parse(&bytes, &page).0.expect("the real verses file is valid")
}
fn page_1_english() -> Value {
    serde_json::from_str(&std::fs::read_to_string(english_dir().join(format!("{PAGE_1}{SUFFIX}"))).expect("English file")).expect("json")
}
fn problems_of(edit: impl FnOnce(&mut Value)) -> Vec<String> {
    let mut value = page_1_english();
    edit(&mut value);
    match verses_en::parse(&serde_json::to_vec(&value).unwrap(), PAGE_1, &page_1_verses()) {
        Ok(_) => Vec::new(),
        Err(problems) => problems,
    }
}
#[test]
fn the_english_of_page_1_is_accepted_with_its_title_and_43_verses() {
    let english = verses_en::parse(&serde_json::to_vec(&page_1_english()).unwrap(), PAGE_1, &page_1_verses()).expect("the English of page 1 is valid");
    assert_eq!(english.verses.len(), 43);
    assert_eq!(english.title.as_deref(), Some("THIS IS THE BEGINNING OF THE BOOK OF GALIGO"));
    assert!(english.method.contains("Machine translation") && english.method.contains("Not checked by a person"));
    assert!(english.verses.iter().enumerate().all(|(i, v)| v.n == i as u32 + 1));
}
#[test]
fn every_english_file_of_the_project_matches_the_verses_of_its_page() {
    let files = std::fs::read_dir(english_dir()).expect("English folder").filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().ends_with(SUFFIX)).count();
    let volume = lagaligo_backend::volume::load(&real_dir());
    let state = verses_en::load(&english_dir(), &volume);
    assert!(state.problems.is_empty(), "problems: {:#?}", state.problems);
    assert_eq!(state.pages.len(), files, "every file is used");
    assert!(files >= 1);
}
#[test]
fn an_indonesian_text_that_is_not_the_served_verse_rejects_the_whole_file() {
    let problems = problems_of(|v| v["verses"][4]["id"] = Value::from("dikuakkan kelambu"));
    assert_eq!(problems, vec!["verse 5: the Indonesian is not the verse that the page serves".to_string()]);
}
#[test]
fn a_missing_or_extra_verse_or_a_wrong_number_is_rejected() {
    assert!(problems_of(|v| {
        v["verses"].as_array_mut().unwrap().pop();
    })
    .contains(&"42 verses, the page serves 43".to_string()));
    assert!(problems_of(|v| v["verses"][2]["n"] = Value::from(7)).iter().any(|p| p.starts_with("verses[2]: number 7")));
}
#[test]
fn a_title_that_does_not_match_the_page_is_rejected() {
    assert!(problems_of(|v| v["title"] = Value::Null).contains(&"title: the page has a title, and the file has none".to_string()));
    assert!(problems_of(|v| v["title"]["id"] = Value::from("JUDUL LAIN")).contains(&"title: the Indonesian is not the title that the page serves".to_string()));
}
#[test]
fn an_empty_text_an_em_dash_or_a_control_character_is_rejected() {
    assert_eq!(problems_of(|v| v["verses"][0]["en"] = Value::from(" ")), vec!["verse 1: the text is empty".to_string()]);
    assert_eq!(problems_of(|v| v["verses"][0]["en"] = Value::from("The sun \u{2014} risen")), vec!["verse 1: the text has an em dash".to_string()]);
    assert_eq!(problems_of(|v| v["verses"][0]["en"] = Value::from("The sun\u{7}")), vec!["verse 1: the text has a control character".to_string()]);
    assert_eq!(problems_of(|v| v["method"] = Value::from("")), vec!["method: the text is empty".to_string()]);
}
#[test]
fn a_file_of_another_page_an_unknown_field_or_a_bom_is_rejected() {
    assert!(problems_of(|v| v["page_id"] = Value::from("nbg188-part1-p002")).iter().any(|p| p.starts_with("page id nbg188-part1-p002")));
    assert!(problems_of(|v| v["extra"] = Value::from(1)).iter().any(|p| p.contains("unknown field")));
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend(serde_json::to_vec(&page_1_english()).unwrap());
    assert!(verses_en::parse(&bytes, PAGE_1, &page_1_verses()).is_err());
}
#[test]
fn a_file_without_a_page_with_verses_is_named_and_not_used() {
    let dir = TempDir::new("orphan");
    std::fs::write(dir.0.join(format!("nbg188-part1-p999{SUFFIX}")), serde_json::to_vec(&page_1_english()).unwrap()).unwrap();
    let state = verses_en::load(&dir.0, &lagaligo_backend::volume::load(&real_dir()));
    assert!(state.pages.is_empty());
    assert_eq!(state.problems, vec![format!("nbg188-part1-p999{SUFFIX}: no page with text has the id nbg188-part1-p999")]);
    let missing = verses_en::load(&dir.0.join("absent"), &lagaligo_backend::volume::load(&real_dir()));
    assert!(missing.pages.is_empty() && missing.problems.len() == 1);
}
#[tokio::test]
async fn the_endpoint_serves_the_english_beside_the_verses_or_null() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve_with_english(&real_dir(), &english_dir()).await;
    let (status, body) = request(&addr, "GET", &format!("/api/manuscript/pages/{PAGE_1}/verses"), None).await;
    assert_eq!(status, 200);
    assert_eq!(body["english"]["title"], "THIS IS THE BEGINNING OF THE BOOK OF GALIGO");
    assert_eq!(body["english"]["verses"].as_array().unwrap().len(), 43);
    assert_eq!(body["english"]["verses"][0], serde_json::json!({ "n": 1, "en": "The sun had only just risen in Boting Langiq," }));
    assert_eq!(body["verses"]["verses"][0]["id"], "Baru saja matahari terbit di Boting Langiq,", "the Indonesian is served unchanged");
    let empty = TempDir::new("none");
    let addr = db.serve_with_english(&real_dir(), &empty.0).await;
    let (status, body) = request(&addr, "GET", &format!("/api/manuscript/pages/{PAGE_1}/verses"), None).await;
    assert_eq!(status, 200);
    assert!(body["english"].is_null());
}
