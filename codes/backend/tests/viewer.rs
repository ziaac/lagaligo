//! The manuscript endpoints through a real socket, against a real PostgreSQL with the small lexicon fixture.
//! The fixture pages hold invented data. The last test serves the real page of the project.
mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use common::{TestDb, get_raw, post_json, request};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("lagaligo-viewer-{}-{tag}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Signature and IHDR chunk of a PNG. Enough for the size check. It is not a complete image.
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

/// A folder with a page file and the fake image of the fixtures (1000 x 1500).
fn folder_with(page: &Value) -> TempDir {
    let dir = TempDir::new("page");
    std::fs::write(dir.0.join("page.json"), serde_json::to_vec_pretty(page).unwrap()).unwrap();
    std::fs::write(dir.0.join("fake.png"), png_header(1000, 1500)).unwrap();
    dir
}

fn words(page: &Value) -> Vec<&Value> {
    page["page"]["lines"].as_array().unwrap().iter().flat_map(|l| l["words"].as_array().unwrap().iter()).collect()
}

async fn get(addr: &str, path: &str) -> (u16, Value) {
    request(addr, "GET", path, None).await
}

fn by_id<'a>(page: &'a Value, id: &str) -> &'a Value {
    words(page).into_iter().find(|w| w["id"] == id).unwrap_or_else(|| panic!("no word {id}"))
}

const PAGE: &str = "/api/manuscript/pages/fake-v2";

// ---------------------------------------------------------------- index and errors

#[tokio::test]
async fn index_lists_the_page_with_its_counts() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (status, body) = get(&addr, "/api/manuscript").await;
    assert_eq!(status, 200);
    let entry = &body["pages"][0];
    assert_eq!(body["pages"].as_array().unwrap().len(), 1);
    assert_eq!(
        (&entry["page_id"], &entry["line_count"], &entry["word_count"], &entry["mark_count"]),
        (&json!("fake-v2"), &json!(3), &json!(7), &json!(1))
    );
    // The provenance is returned as the Page file states it.
    let file = fixture("v2.json");
    assert_eq!(entry["source"], file["source"]);
    assert_eq!(entry["transcription"], file["transcription"]);
    assert_eq!(entry["text_source"], file["text_source"]);
    let (status, body) = get(&addr, "/api/manuscript/pages/other").await;
    assert_eq!((status, &body["error"]["code"]), (404, &json!("page_not_found")));
    assert_eq!(body["error"]["message_key"], "error.api.page_not_found");
    db.cleanup().await;
}

#[tokio::test]
async fn an_absent_page_answers_503_and_health_says_absent() {
    let db = TestDb::with_fixture().await;
    let empty = TempDir::new("empty");
    let addr = db.serve_with_manuscript(&empty.0).await;
    for path in ["/api/manuscript", PAGE, "/api/manuscript/pages/fake-v2/image"] {
        let (status, body) = get(&addr, path).await;
        assert_eq!(status, 503, "{path}");
        assert_eq!(body["error"]["code"], "manuscript_absent", "{path}");
    }
    let (status, health) = get(&addr, "/api/health").await;
    assert_eq!(status, 200, "a missing page does not make the service unhealthy");
    assert_eq!(health["manuscript"]["status"], "absent");
    assert!(health["manuscript"]["page_id"].is_null());
    db.cleanup().await;
}

#[tokio::test]
async fn an_invalid_page_answers_503_and_health_says_invalid() {
    let db = TestDb::with_fixture().await;
    let mut page = fixture("v2.json");
    page["lines"][0]["words"][0]["lontara"] = json!("not lontara");
    let dir = folder_with(&page);
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (status, body) = get(&addr, PAGE).await;
    assert_eq!((status, &body["error"]["code"]), (503, &json!("manuscript_invalid")));
    let (_, health) = get(&addr, "/api/health").await;
    assert_eq!(health["manuscript"]["status"], "invalid");
    assert!(!health.to_string().contains("not lontara"), "the problems are in the log, not in the health answer");
    db.cleanup().await;
}

#[tokio::test]
async fn a_valid_page_shows_ok_and_its_id_in_health() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (_, health) = get(&addr, "/api/health").await;
    assert_eq!(health["manuscript"], json!({ "status": "ok", "page_id": "fake-v2", "pages": 1, "pages_with_text": 1, "pages_checked": 0 }));
    db.cleanup().await;
}

// ---------------------------------------------------------------- the page and its markers

#[tokio::test]
async fn the_page_carries_the_file_data_as_stored_and_a_reading_for_each_word() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (status, body) = get(&addr, PAGE).await;
    assert_eq!(status, 200, "{body}");
    let page = &body["page"];
    assert_eq!(page["transcription"]["status"], "edition_aligned");
    assert_eq!(page["text_source"]["licence"], "none, invented");
    // The Edition Latin is returned as stored, not changed in any way.
    assert_eq!(by_id(&body, "b1w1")["edition_latin"], "ki");
    assert_eq!(by_id(&body, "b2w2")["edition_latin"], "mpa");
    assert_eq!(by_id(&body, "b1w1")["box_approximate"], true);

    for word in words(&body) {
        match word["kind"].as_str().unwrap_or("word") {
            "mark" => assert!(word.get("reading").is_none(), "a mark has no reading: {word}"),
            _ => {
                let reading = &word["reading"];
                assert!(reading["marker_tier"].is_string(), "{word}");
                assert!(reading["marker_reason"].is_string(), "{word}");
                assert_ne!(reading["marker_tier"], "proven", "an edition-aligned page never shows proven: {word}");
            }
        }
    }
    assert!(body["image_url"].as_str().unwrap().starts_with("/api/manuscript/pages/fake-v2/image?v="));
    assert_eq!(body["image_url"].as_str().unwrap().split("?v=").nth(1).unwrap(), &body["image_sha256"].as_str().unwrap()[..12]);
    db.cleanup().await;
}

#[tokio::test]
async fn marker_counts_equal_the_listed_words() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (_, body) = get(&addr, PAGE).await;
    let mut listed = [0u64; 3];
    for word in words(&body).into_iter().filter(|w| w["kind"] != "mark") {
        match word["reading"]["marker_tier"].as_str().unwrap() {
            "proven" => listed[0] += 1,
            "flagged" => listed[1] += 1,
            "out_of_scope" => listed[2] += 1,
            other => panic!("unknown tier {other}"),
        }
    }
    let counts = &body["marker_counts"];
    assert_eq!(counts["proven"], listed[0]);
    assert_eq!(counts["flagged"], listed[1]);
    assert_eq!(counts["out_of_scope"], listed[2]);
    assert_eq!(counts["words"], listed.iter().sum::<u64>());
    assert_eq!(counts["marks"], 1);
    // The unreadable word is out of scope and it is counted.
    assert!(listed[2] >= 1);
    db.cleanup().await;
}

#[tokio::test]
async fn unreadable_words_and_marks_are_handled_as_designed() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (_, body) = get(&addr, PAGE).await;
    let unreadable = &by_id(&body, "b2w3")["reading"];
    assert_eq!(unreadable, &json!({ "marker_tier": "out_of_scope", "marker_reason": "not_transcribed" }));
    assert!(by_id(&body, "b1m1").get("reading").is_none());
    db.cleanup().await;
}

#[tokio::test]
async fn a_reading_equals_what_decode_answers_and_ignores_the_edition_latin() {
    let db = TestDb::with_fixture().await;
    let original = fixture("v2.json");
    let mut changed = original.clone();
    // Other Latin words everywhere. If the Edition Latin reached the Engine, some reading would change.
    for line in changed["lines"].as_array_mut().unwrap() {
        for word in line["words"].as_array_mut().unwrap() {
            if word.get("edition_latin").is_some() && word["split"].is_null() {
                word["edition_latin"] = json!("zzzzzz");
            }
        }
    }
    // Split pairs must keep matching Latin words, so both fragments are changed together.
    changed["lines"][0]["words"][2]["edition_latin"] = json!("qqqq");
    changed["lines"][1]["words"][0]["edition_latin"] = json!("qqqq");

    let dir_a = folder_with(&original);
    let dir_b = folder_with(&changed);
    let addr_a = db.serve_with_manuscript(&dir_a.0).await;
    let addr_b = db.serve_with_manuscript(&dir_b.0).await;
    let (_, a) = get(&addr_a, PAGE).await;
    let (_, b) = get(&addr_b, PAGE).await;
    assert_ne!(by_id(&a, "b1w1")["edition_latin"], by_id(&b, "b1w1")["edition_latin"], "the change is in the answer");
    for word in words(&a).into_iter().filter(|w| w["kind"] != "mark") {
        let id = word["id"].as_str().unwrap();
        assert_eq!(word["reading"], by_id(&b, id)["reading"], "reading of {id} must not depend on the Edition Latin");
    }

    // The summary equals the answer of /api/decode for the same text.
    for word in words(&a).into_iter().filter(|w| w["reading"]["decoded_text"].is_string()) {
        let reading = &word["reading"];
        let (status, decoded) = post_json(&addr_a, "/api/decode", &json!({ "text": reading["decoded_text"] })).await;
        assert_eq!(status, 200);
        let w = &decoded["words"][0];
        assert_eq!(reading["engine_tier"], w["tier"], "{}", word["id"]);
        assert_eq!(reading["candidate_count"], w["total_candidates"], "{}", word["id"]);
        assert_eq!(reading["truncated"], w["truncated"], "{}", word["id"]);
        assert_eq!(reading["out_of_scope_reason"], if w["reason"].is_null() { Value::Null } else { w["reason"].clone() });
    }
    db.cleanup().await;
}

#[tokio::test]
async fn both_fragments_of_a_split_word_show_the_candidates_of_the_whole_word() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (_, body) = get(&addr, PAGE).await;
    let start = by_id(&body, "b1w2");
    let end = by_id(&body, "b2w1");
    let joined = format!("{}{}", start["lontara"].as_str().unwrap(), end["lontara"].as_str().unwrap());
    assert_eq!(start["split"], "start");
    assert_eq!(end["split"], "end");

    for (fragment, partner) in [(start, "b2w1"), (end, "b1w2")] {
        let reading = &fragment["reading"];
        assert_eq!(reading["decoded_text"], joined, "the joined word is decoded, not the fragment");
        assert_eq!(reading["joined_with"], partner);
        assert_eq!(reading["marker_reason"], "uncertain_word");
        assert_ne!(reading["marker_tier"], "proven");
    }
    assert_eq!(start["reading"]["engine_tier"], end["reading"]["engine_tier"]);
    assert_eq!(start["reading"]["candidate_count"], end["reading"]["candidate_count"]);
    assert_eq!(start["reading"]["order_basis"], end["reading"]["order_basis"]);

    // Same candidates as /api/decode of the joined Lontara.
    let (_, decoded) = post_json(&addr, "/api/decode", &json!({ "text": joined })).await;
    assert_eq!(start["reading"]["candidate_count"], decoded["words"][0]["total_candidates"]);
    // A fragment alone gives another result, so the joining is visible in the numbers.
    let (_, alone) = post_json(&addr, "/api/decode", &json!({ "text": start["lontara"] })).await;
    assert_ne!(alone["words"][0]["input"], decoded["words"][0]["input"]);
    db.cleanup().await;
}

#[tokio::test]
async fn the_marker_reason_follows_the_status_of_the_page() {
    let db = TestDb::with_fixture().await;
    // Model draft: a clear word is capped and the reason is draft_text.
    let dir = folder_with(&fixture("v1.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (status, body) = get(&addr, "/api/manuscript/pages/fake-v1").await;
    assert_eq!(status, 200, "{body}");
    let clear = &by_id(&body, "a1w1")["reading"];
    assert_ne!(clear["marker_tier"], "proven");
    if clear["engine_tier"] != "out_of_scope" {
        assert_eq!(clear["marker_reason"], "draft_text");
    }
    assert_eq!(by_id(&body, "a1w2")["reading"]["marker_reason"], "uncertain_word", "uncertain stays uncertain");
    assert_eq!(by_id(&body, "a1w3")["reading"]["marker_reason"], "not_transcribed");

    // Reviewed by a reader: no status cap, the marker equals the Engine tier of a clear word.
    let mut reviewed = fixture("v1.json");
    reviewed["transcription"]["status"] = json!("reader_reviewed");
    reviewed["transcription"]["reviewed_by"] = json!("A. Reader");
    reviewed["transcription"]["reviewed_on"] = json!("2026-03-04");
    let dir = folder_with(&reviewed);
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (_, body) = get(&addr, "/api/manuscript/pages/fake-v1").await;
    for id in ["a1w1", "a2w1"] {
        let reading = &by_id(&body, id)["reading"];
        assert_eq!(reading["marker_tier"], reading["engine_tier"], "{id}: no cap for a reviewed page");
        assert_eq!(reading["marker_reason"], "engine");
    }
    db.cleanup().await;
}

#[tokio::test]
async fn the_text_endpoint_returns_the_stored_page_without_readings() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let (status, body) = get(&addr, "/api/manuscript/pages/fake-v2/text").await;
    assert_eq!(status, 200);
    let file = fixture("v2.json");
    assert_eq!(body["page"]["lines"].as_array().unwrap().len(), file["lines"].as_array().unwrap().len());
    assert!(!body.to_string().contains("\"reading\""), "no Engine reading in the text answer");
    assert_eq!(body["page"]["lines"][0]["words"][2]["edition_latin"], "gaga");
    let (status, body) = get(&addr, "/api/manuscript/pages/other/text").await;
    assert_eq!((status, &body["error"]["code"]), (404, &json!("page_not_found")));
    db.cleanup().await;
}

// ---------------------------------------------------------------- the image

#[tokio::test]
async fn the_image_is_served_with_its_hash_and_answers_304_for_the_same_etag() {
    let db = TestDb::with_fixture().await;
    let dir = folder_with(&fixture("v2.json"));
    let addr = db.serve_with_manuscript(&dir.0).await;
    let on_disk = std::fs::read(dir.0.join("fake.png")).unwrap();
    let sha: String = Sha256::digest(&on_disk).iter().map(|b| format!("{b:02x}")).collect();

    let (status, headers, bytes) = get_raw(&addr, "/api/manuscript/pages/fake-v2/image", &[]).await;
    assert_eq!(status, 200);
    assert_eq!(bytes, on_disk, "the bytes that were validated are served");
    assert!(headers.contains("content-type: image/png"), "{headers}");
    assert!(headers.contains(&format!("etag: \"{sha}\"")), "{headers}");
    assert!(headers.contains("cache-control: public, max-age=86400"), "{headers}");

    let (status, _, bytes) = get_raw(&addr, "/api/manuscript/pages/fake-v2/image", &[("If-None-Match", &format!("\"{sha}\""))]).await;
    assert_eq!(status, 304);
    assert!(bytes.is_empty());
    let (status, _, bytes) = get_raw(&addr, "/api/manuscript/pages/fake-v2/image", &[("If-None-Match", "\"other\"")]).await;
    assert_eq!(status, 200);
    assert_eq!(bytes.len(), on_disk.len());

    // The file on disk changes after the start: a scan is read when it is asked for, and bytes that are not the validated ones are
    // never served. The answer says that the page cannot be used.
    std::fs::write(dir.0.join("fake.png"), b"changed after start").unwrap();
    let (status, _, bytes) = get_raw(&addr, "/api/manuscript/pages/fake-v2/image", &[]).await;
    assert_eq!(status, 503);
    assert_ne!(bytes, b"changed after start".to_vec());
    assert!(String::from_utf8_lossy(&bytes).contains("page_invalid"));
    db.cleanup().await;
}

// ---------------------------------------------------------------- the real page

#[tokio::test]
async fn the_real_page_is_served_with_a_marker_on_every_word() {
    let db = TestDb::with_fixture().await;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/manuscript/vol1");
    let addr = db.serve_with_manuscript(&dir).await;
    let (status, body) = get(&addr, "/api/manuscript/pages/nbg188-part1-p001").await;
    assert_eq!(status, 200, "{body}");
    let all = words(&body);
    assert_eq!(all.len(), 218);
    assert!(all.iter().all(|w| w["reading"]["marker_tier"].is_string()));
    assert!(all.iter().all(|w| w["reading"]["marker_tier"] != "proven"), "an edition-aligned page never shows proven");
    assert_eq!(body["marker_counts"]["words"], 218);
    assert_eq!(body["marker_counts"]["marks"], 0);

    // The 24 fragments of the 12 split words are decoded as joined words.
    let split: Vec<_> = all.iter().filter(|w| w["split"].is_string()).collect();
    assert_eq!(split.len(), 24);
    for fragment in &split {
        let reading = &fragment["reading"];
        let partner = by_id(&body, reading["joined_with"].as_str().expect("a split word has a partner"));
        assert_eq!(partner["reading"]["joined_with"], fragment["id"]);
        assert_eq!(partner["reading"]["decoded_text"], reading["decoded_text"]);
        assert_eq!(reading["marker_reason"], "uncertain_word");
        let lontara = |w: &Value| w["lontara"].as_str().unwrap().to_string();
        let (first, second) = if fragment["split"] == "start" { (lontara(fragment), lontara(partner)) } else { (lontara(partner), lontara(fragment)) };
        assert_eq!(reading["decoded_text"].as_str().unwrap(), format!("{first}{second}"));
    }

    // The image that is served is the file of the owner.
    let on_disk = std::fs::read(dir.join("page-001.jpg")).unwrap();
    let (status, headers, bytes) = get_raw(&addr, "/api/manuscript/pages/nbg188-part1-p001/image", &[]).await;
    assert_eq!(status, 200);
    assert!(headers.contains("content-type: image/jpeg"), "{headers}");
    assert_eq!(bytes, on_disk);
    let tiers = &body["marker_counts"];
    println!("real page against the fixture lexicon: {tiers}");
    db.cleanup().await;
}
