//! The 184 pages of volume 1 through a real socket: the index, pages with text, pages without text, the scans, the verses,
//! and the validator of the whole volume. The real folder `resources/manuscript/vol1` is read.
mod common;
use std::path::{Path, PathBuf};

use common::{TestDb, get_raw, request};
use lagaligo_backend::volume::{self, PageContent, Volume};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/manuscript/vol1")
}

fn index() -> Value {
    serde_json::from_slice(&std::fs::read(real_dir().join("index.json")).expect("index")).expect("json")
}

fn header_of(headers: &str, name: &str) -> Option<String> {
    headers.lines().find_map(|l| l.strip_prefix(&format!("{name}: ")).map(str::to_string))
}

#[test]
fn every_page_of_the_index_is_valid_and_the_counts_are_the_ones_of_the_index() {
    let loaded = volume::load(&real_dir());
    let Volume::Valid { pages, problems } = &loaded else { panic!("the volume is not valid: {:?}", loaded.status()) };
    for problem in problems {
        println!("problem: {problem}");
    }
    assert!(problems.is_empty(), "{} problems", problems.len());
    assert_eq!(pages.len(), 184);
    let (text, no_text, invalid, checked) = volume::counts(&loaded);
    println!("volume 1: {text} pages with text, {no_text} without, {invalid} invalid, {checked} checked");
    assert_eq!((text, no_text, invalid), (180, 4, 0));
    assert_eq!(checked, 10);
    // the index and the loader agree page by page
    let index = index();
    for (entry, page) in index["pages"].as_array().unwrap().iter().zip(pages) {
        assert_eq!(entry["n"].as_u64().unwrap() as u32, page.n);
        assert_eq!(entry["page_id"], page.page_id.as_str());
        assert_eq!(entry["checked"].as_bool().unwrap(), page.checked);
        let kind = match &page.content {
            PageContent::Text(_) => "ok",
            PageContent::NoText { .. } => "no_text",
            PageContent::Invalid(_) => "invalid",
        };
        assert_eq!(entry["status"], kind, "page {}", page.n);
    }
}

#[test]
fn every_scan_has_its_hash_recorded_and_every_box_is_inside_its_scan() {
    let loaded = volume::load(&real_dir());
    for page in loaded.pages() {
        match &page.content {
            PageContent::Text(p) => {
                let bytes = std::fs::read(&p.image_path).unwrap();
                let hash: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
                assert_eq!(hash, p.image_sha256, "page {}", page.n);
                let (w, h) = (p.page.image.width as f64, p.page.image.height as f64);
                for line in &p.page.lines {
                    let [x, y, bw, bh] = line.bbox;
                    assert!(x >= 0.0 && y >= 0.0 && x + bw <= w + 0.001 && y + bh <= h + 0.001, "page {} {}", page.n, line.id);
                }
                // the verses refer to lines that exist
                if let lagaligo_backend::verses::VersesState::Valid(v) = &p.verses {
                    let numbers: Vec<u32> = p.page.lines.iter().map(|l| l.number).collect();
                    for verse in &v.verses {
                        for line in &verse.lines {
                            assert!(numbers.contains(line), "page {} verse {} names line {line}", page.n, verse.n);
                        }
                    }
                }
            }
            PageContent::NoText { scan, reason } => {
                assert!(!reason.is_empty());
                let bytes = std::fs::read(&scan.path).unwrap();
                let hash: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
                assert_eq!(hash, scan.sha256);
                assert!(scan.width > 0 && scan.height > 0);
            }
            PageContent::Invalid(problems) => panic!("page {} is invalid: {problems:?}", page.n),
        }
    }
}

#[tokio::test]
async fn the_index_lists_the_184_pages_in_order_with_their_status() {
    let db = TestDb::create().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    let (status, body) = request(&addr, "GET", "/api/manuscript", None).await;
    assert_eq!(status, 200);
    let pages = body["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 184);
    for (i, page) in pages.iter().enumerate() {
        assert_eq!(page["n"], i as u64 + 1);
        assert!(page["image_url"].as_str().unwrap().starts_with(&format!("/api/manuscript/pages/{}/image?v=", page["page_id"].as_str().unwrap())));
        assert!(page["image"]["width"].as_u64().unwrap() > 0);
    }
    let page = |n: usize| &pages[n - 1];
    assert_eq!(page(1)["status"], "ok");
    assert_eq!(page(1)["checked"], true);
    assert_eq!(page(100)["checked"], false);
    for n in [47, 155, 180, 184] {
        assert_eq!(page(n)["status"], "no_text", "page {n}");
        assert!(!page(n)["reason"].as_str().unwrap().is_empty());
    }
    assert!(page(100)["text_source"]["citation"].as_str().unwrap().contains("pp. 292-297"));
    // the health check counts the pages
    let (_, health) = request(&addr, "GET", "/api/health", None).await;
    assert_eq!(health["manuscript"]["pages"], 184);
    assert_eq!(health["manuscript"]["pages_with_text"], 180);
    assert_eq!(health["manuscript"]["pages_checked"], 10);
    assert_eq!(health["manuscript"]["page_id"], "nbg188-part1-p001");
    db.cleanup().await;
}

#[tokio::test]
async fn pages_1_2_3_and_100_open_with_their_lines_their_status_and_their_verses() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    for (n, checked) in [(1, true), (2, true), (3, true), (100, false)] {
        let id = format!("nbg188-part1-p{n:03}");
        let (status, body) = request(&addr, "GET", &format!("/api/manuscript/pages/{id}"), None).await;
        assert_eq!(status, 200, "page {n}: {body}");
        assert_eq!(body["n"], n);
        assert_eq!(body["checked"], checked, "page {n}");
        assert!(!body["page"]["lines"].as_array().unwrap().is_empty());
        let (status, verses) = request(&addr, "GET", &format!("/api/manuscript/pages/{id}/verses"), None).await;
        assert_eq!(status, 200, "page {n}");
        assert!(!verses["verses"]["verses"].as_array().unwrap().is_empty(), "page {n} has verses");
    }
    db.cleanup().await;
}

#[tokio::test]
async fn pages_47_and_184_have_no_text_but_their_scan_is_served() {
    let db = TestDb::create().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    for n in [47, 184] {
        let id = format!("nbg188-part1-p{n:03}");
        let (status, body) = request(&addr, "GET", &format!("/api/manuscript/pages/{id}"), None).await;
        assert_eq!(status, 404, "page {n}");
        assert_eq!(body["error"]["code"], "page_has_no_text");
        let (status, headers, bytes) = get_raw(&addr, &format!("/api/manuscript/pages/{id}/image"), &[]).await;
        assert_eq!(status, 200, "page {n}");
        assert_eq!(header_of(&headers, "content-type").as_deref(), Some("image/webp"));
        assert_eq!(bytes, std::fs::read(real_dir().join(format!("page-{n:03}.webp"))).unwrap());
    }
    db.cleanup().await;
}

#[tokio::test]
async fn a_webp_scan_is_served_as_webp_with_its_hash_and_answers_304() {
    let db = TestDb::create().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    let path = "/api/manuscript/pages/nbg188-part1-p100/image";
    let (status, headers, bytes) = get_raw(&addr, path, &[]).await;
    assert_eq!(status, 200);
    assert_eq!(header_of(&headers, "content-type").as_deref(), Some("image/webp"));
    let hash: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(header_of(&headers, "etag"), Some(format!("\"{hash}\"")));
    let (status, _, _) = get_raw(&addr, path, &[("If-None-Match", &format!("\"{hash}\""))]).await;
    assert_eq!(status, 304);
    db.cleanup().await;
}

#[tokio::test]
async fn an_unknown_page_answers_404() {
    let db = TestDb::create().await;
    let addr = db.serve_with_manuscript(&real_dir()).await;
    for path in ["/api/manuscript/pages/nbg188-part1-p185", "/api/manuscript/pages/nbg188-part1-p185/image", "/api/manuscript/pages/x/verses"] {
        let (status, body) = request(&addr, "GET", path, None).await;
        assert_eq!(status, 404, "{path}");
        assert_eq!(body["error"]["code"], "page_not_found", "{path}");
    }
    db.cleanup().await;
}

/// A copy of three pages of the volume with their own index, so that the tests can break it.
fn small_volume(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lagaligo-volume-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for n in [1, 2] {
        for ext in ["json", "verses.json", "jpg"] {
            std::fs::copy(real_dir().join(format!("page-{n:03}.{ext}")), dir.join(format!("page-{n:03}.{ext}"))).unwrap();
        }
    }
    std::fs::copy(real_dir().join("page-047.webp"), dir.join("page-047.webp")).unwrap();
    let mut index = index();
    let pages: Vec<Value> = index["pages"].as_array().unwrap().iter().filter(|p| [1, 2, 47].contains(&p["n"].as_u64().unwrap())).cloned().collect();
    let mut pages = pages;
    pages[2]["n"] = 3.into();
    index["pages"] = Value::Array(pages);
    std::fs::write(dir.join("index.json"), serde_json::to_vec_pretty(&index).unwrap()).unwrap();
    dir
}

#[test]
fn a_small_copy_loads_and_a_broken_page_is_listed_as_invalid_without_stopping_the_others() {
    let dir = small_volume("broken");
    assert_eq!(volume::counts(&volume::load(&dir)), (2, 1, 0, 2));
    // page 2 says that it was not checked, while the index says it was
    let file = dir.join("page-002.json");
    let text = std::fs::read_to_string(&file).unwrap().replacen("\"checked\": true", "\"checked\": false", 1);
    std::fs::write(&file, text).unwrap();
    let loaded = volume::load(&dir);
    assert_eq!(volume::counts(&loaded), (1, 1, 1, 2));
    let Volume::Valid { problems, .. } = &loaded else { panic!() };
    assert!(problems.iter().any(|p| p.code == "checked_mismatch"), "{problems:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_index_with_a_path_a_gap_or_a_missing_scan_is_refused_by_name() {
    let dir = small_volume("bad");
    let index_path = dir.join("index.json");
    let original = std::fs::read_to_string(&index_path).unwrap();
    // a gap in the numbers
    std::fs::write(&index_path, original.replacen("\"n\": 2", "\"n\": 5", 1)).unwrap();
    assert!(matches!(volume::load(&dir), Volume::Invalid(p) if p.iter().any(|p| p.code == "page_out_of_order")));
    // a file name with a path
    std::fs::write(&index_path, original.replacen("\"page-047.webp\"", "\"../page-047.webp\"", 1)).unwrap();
    assert!(matches!(volume::load(&dir), Volume::Invalid(p) if p.iter().any(|p| p.code == "invalid_file_name")));
    // a scan that is not there
    std::fs::write(&index_path, &original).unwrap();
    std::fs::remove_file(dir.join("page-047.webp")).unwrap();
    let loaded = volume::load(&dir);
    assert_eq!(volume::counts(&loaded).2, 1, "the page without its scan is invalid");
    let _ = std::fs::remove_dir_all(&dir);
}
