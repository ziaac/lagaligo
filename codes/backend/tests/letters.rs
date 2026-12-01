//! Letters and sounds through a real socket: the 138 syllables, their tier from the engine, and the clips with their hash.
//! The real folder `resources/lontara-letters` is read, and folders with a wrong clip, a wrong manifest and no manifest are
//! built in a temporary directory.
mod common;
use std::path::{Path, PathBuf};

use common::{TestDb, get_raw, request};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/lontara-letters")
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The keys and the hashes of the manifest, read here with a plain split so that the test does not use the code under test.
fn manifest() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(real_dir().join("audio_manifest.csv")).expect("manifest");
    let text = text.trim_start_matches('\u{feff}').to_string();
    let header: Vec<&str> = text.lines().next().unwrap().split(',').collect();
    let key = header.iter().position(|h| *h == "key").unwrap();
    let sha = header.iter().position(|h| *h == "sha256").unwrap();
    // the note column holds a comma, but the key and the hash come before it
    text.lines().skip(1).filter(|l| !l.is_empty()).map(|l| {
        let fields: Vec<&str> = l.split(',').collect();
        (fields[key].to_string(), fields[sha].to_string())
    }).collect()
}

fn header_of(headers: &str, name: &str) -> Option<String> {
    headers.lines().find_map(|l| l.strip_prefix(&format!("{name}: ")).map(str::to_string))
}

#[tokio::test]
async fn the_page_has_the_138_syllables_in_a_table_of_23_letters_and_6_vowels() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(&real_dir()).await;
    let (status, body) = request(&addr, "GET", "/api/letters", None).await;
    assert_eq!(status, 200);
    assert_eq!(body["vowels"], serde_json::json!(["a", "i", "u", "e", "o", "ae"]));
    assert_eq!(body["consonants"].as_array().unwrap().len(), 23);
    let cells = body["syllables"].as_array().unwrap();
    assert_eq!(cells.len(), 138);
    let mut keys: Vec<&str> = cells.iter().map(|c| c["key"].as_str().unwrap()).collect();
    let mut expected: Vec<String> = manifest().into_iter().map(|(k, _)| k).collect();
    keys.sort_unstable();
    expected.sort_unstable();
    assert_eq!(keys, expected, "the keys of the page are the keys of the manifest");
    for cell in cells {
        assert_eq!(cell["audio"], true, "{}", cell["key"]);
        assert!(cell["text"].as_str().unwrap().chars().all(|c| ('\u{1a00}'..='\u{1a1f}').contains(&c)));
    }
    // every consonant has every vowel exactly once
    for consonant in body["consonants"].as_array().unwrap() {
        for vowel in body["vowels"].as_array().unwrap() {
            let n = cells.iter().filter(|c| c["consonant"] == *consonant && c["vowel"] == *vowel).count();
            assert_eq!(n, 1, "{consonant} {vowel}");
        }
    }
    db.cleanup().await;
}

#[tokio::test]
async fn the_tier_is_the_one_of_the_engine_and_the_sign_e_and_ae_are_flagged_and_unconfirmed() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(&real_dir()).await;
    let (_, body) = request(&addr, "GET", "/api/letters", None).await;
    let cell = |key: &str| body["syllables"].as_array().unwrap().iter().find(|c| c["key"] == key).cloned().expect(key);
    assert_eq!(cell("ka_a")["tier"], "proven", "KA + a is a proven row");
    assert_eq!(cell("ka_a")["roman"], "ka");
    for sign in ["e", "ae"] {
        for row in body["consonants"].as_array().unwrap() {
            let key = format!("{}_{}", row.as_str().unwrap().to_lowercase(), sign);
            let c = cell(&key);
            assert_eq!(c["tier"], "flagged", "{key}");
            assert_eq!(c["roman_unconfirmed"], true, "{key}");
            assert!(!c["roman"].as_str().unwrap().contains("to confirm"), "{key}: the note is not part of the text");
        }
    }
    assert_eq!(cell("va_a")["tier"], "flagged", "VA stays flagged");
    // no cell is out of scope: every syllable of the table is a syllable the engine reads
    assert!(body["syllables"].as_array().unwrap().iter().all(|c| c["tier"] != "out_of_scope"));
    db.cleanup().await;
}

#[tokio::test]
async fn the_page_says_who_spoke_and_that_the_speaker_listened_to_every_clip() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(&real_dir()).await;
    let (_, body) = request(&addr, "GET", "/api/letters", None).await;
    let speakers = body["speakers"].as_array().unwrap();
    assert_eq!(speakers.len(), 1);
    assert_eq!(speakers[0]["speaker_code"], "A");
    assert_eq!(speakers[0]["audio_source"], "human");
    assert_eq!(speakers[0]["reviewed"], true);
    assert_eq!(speakers[0]["clips"], 138);
    assert!(speakers[0]["review_note"].as_str().unwrap().contains("138 clips"));
    assert_eq!(body["clips"], 138);
    assert_eq!(body["clipped"], 114);
    db.cleanup().await;
}

#[tokio::test]
async fn every_clip_is_audio_wav_with_the_bytes_of_the_manifest() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(&real_dir()).await;
    for (key, sha) in manifest() {
        let (status, headers, bytes) = get_raw(&addr, &format!("/api/letters/audio/{key}"), &[]).await;
        assert_eq!(status, 200, "{key}");
        assert_eq!(header_of(&headers, "content-type").as_deref(), Some("audio/wav"), "{key}");
        assert_eq!(sha256_hex(&bytes), sha, "{key}");
        assert_eq!(header_of(&headers, "etag"), Some(format!("\"{sha}\"")), "{key}");
        assert!(header_of(&headers, "cache-control").unwrap().contains("max-age=86400"));
    }
    db.cleanup().await;
}

#[tokio::test]
async fn a_key_outside_the_list_answers_404_and_never_reads_a_file() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(&real_dir()).await;
    for bad in [
        "unknown", "ka_x", "KA_A", "ka_a.wav", "..", "...", "../audio_manifest.csv", "..%2faudio_manifest.csv", "%2e%2e%2faudio_manifest.csv",
        "ka_a%2f..%2f..%2fletters.csv", "ka%2fa", "ka_a%00", "ka_a%20", "%2fetc%2fpasswd", "ka_a%5c..%5cletters.csv", "\u{1a00}",
    ] {
        let path = format!("/api/letters/audio/{}", bad.replace('\u{1a00}', "%E1%A8%80"));
        let (status, headers, bytes) = get_raw(&addr, &path, &[]).await;
        assert_eq!(status, 404, "{bad}");
        assert!(!headers.contains("audio/wav"), "{bad}");
        // a real slash makes another path, which no route has. The router answers it, not the handler.
        if !bad.contains('/') {
            assert!(String::from_utf8_lossy(&bytes).contains("letters_audio_not_found"), "{bad}");
        }
    }
    // a slash makes another path
    let (status, _, _) = get_raw(&addr, "/api/letters/audio/ka_a/extra", &[]).await;
    assert_eq!(status, 404);
    db.cleanup().await;
}

#[tokio::test]
async fn the_same_etag_answers_304_and_a_range_answers_206() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(&real_dir()).await;
    let (key, sha) = manifest().remove(0);
    let path = format!("/api/letters/audio/{key}");
    let (status, _, bytes) = get_raw(&addr, &path, &[("If-None-Match", &format!("\"{sha}\""))]).await;
    assert_eq!(status, 304);
    assert!(bytes.is_empty());
    let (_, _, whole) = get_raw(&addr, &path, &[]).await;
    let (status, headers, part) = get_raw(&addr, &path, &[("Range", "bytes=0-99")]).await;
    assert_eq!(status, 206);
    assert_eq!(part, whole[..100]);
    assert_eq!(header_of(&headers, "content-range"), Some(format!("bytes 0-99/{}", whole.len())));
    let (status, headers, _) = get_raw(&addr, &path, &[("Range", "bytes=99999999-")]).await;
    assert_eq!(status, 416);
    assert_eq!(header_of(&headers, "content-range"), Some(format!("bytes */{}", whole.len())));
    db.cleanup().await;
}

/// A copy of the real folder with a few clips, so that the tests can break it.
fn copy_folder(name: &str, keys: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lagaligo-letters-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("audio")).unwrap();
    std::fs::copy(real_dir().join("audio_manifest.csv"), dir.join("audio_manifest.csv")).unwrap();
    for key in keys {
        std::fs::copy(real_dir().join(format!("audio/{key}.wav")), dir.join(format!("audio/{key}.wav"))).unwrap();
    }
    dir
}

#[tokio::test]
async fn a_clip_that_is_missing_or_wrong_is_shown_without_sound_and_the_others_still_play() {
    let db = TestDb::create().await;
    let keys: Vec<String> = manifest().into_iter().map(|(k, _)| k).collect();
    let all: Vec<&str> = keys.iter().map(String::as_str).collect();
    // ka_a is missing, ka_i has other bytes than the manifest says
    let dir = copy_folder("broken", &all.iter().copied().filter(|k| *k != "ka_a").collect::<Vec<_>>());
    std::fs::write(dir.join("audio/ka_i.wav"), b"not the recorded clip").unwrap();
    let addr = db.serve_with_letters(&dir).await;
    let (status, body) = request(&addr, "GET", "/api/letters", None).await;
    assert_eq!(status, 200);
    let cells = body["syllables"].as_array().unwrap();
    assert_eq!(cells.len(), 138, "no syllable is dropped");
    let without: Vec<&str> = cells.iter().filter(|c| c["audio"] == false).map(|c| c["key"].as_str().unwrap()).collect();
    assert_eq!(without, vec!["ka_a", "ka_i"]);
    assert_eq!(request(&addr, "GET", "/api/letters/audio/ka_a", None).await.0, 404);
    assert_eq!(request(&addr, "GET", "/api/letters/audio/ka_i", None).await.0, 404);
    assert_eq!(get_raw(&addr, "/api/letters/audio/ka_u", &[]).await.0, 200);
    let _ = std::fs::remove_dir_all(&dir);
    db.cleanup().await;
}

#[tokio::test]
async fn a_manifest_that_does_not_fit_the_letter_table_turns_the_page_off() {
    let db = TestDb::create().await;
    let dir = copy_folder("invalid", &[]);
    let manifest_path = dir.join("audio_manifest.csv");
    let text = std::fs::read_to_string(&manifest_path).unwrap();
    // a key that is not a syllable
    std::fs::write(&manifest_path, text.replacen("\nka_a,", "\nzz_a,", 1)).unwrap();
    let addr = db.serve_with_letters(&dir).await;
    let (status, body) = request(&addr, "GET", "/api/letters", None).await;
    assert_eq!(status, 503);
    assert_eq!(body["error"]["code"], "letters_unavailable");
    assert_eq!(request(&addr, "GET", "/api/letters/audio/ka_i", None).await.0, 503);
    let _ = std::fs::remove_dir_all(&dir);
    db.cleanup().await;
}

#[tokio::test]
async fn without_a_manifest_the_page_is_unavailable_and_says_so() {
    let db = TestDb::create().await;
    let addr = db.serve_with_letters(Path::new("/nonexistent/letters")).await;
    let (status, body): (u16, Value) = request(&addr, "GET", "/api/letters", None).await;
    assert_eq!(status, 503);
    assert_eq!(body["error"]["code"], "letters_unavailable");
    db.cleanup().await;
}
