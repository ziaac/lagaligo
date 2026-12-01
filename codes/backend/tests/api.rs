//! The HTTP API through a real socket, against a real PostgreSQL with the small lexicon fixture.

mod common;

use common::{TestDb, post_json, request};
use serde_json::{Value, json};

const LENRONG: &str = "\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"; // lêñroñg (Aal)
const BOENE: &str = "\u{1a05}\u{1a18}\u{1a0a}\u{1a19}"; // bôene (Aalbes)
const TANNI: &str = "\u{1a08}\u{1a1b}\u{1a0a}\u{1a17}"; // tånni (Aangrijpen), its Lontara was not read

fn word(body: &Value) -> &Value {
    &body["words"][0]
}

fn assert_error(result: (u16, Value), code: &str) {
    assert_eq!(result.0, 400, "{:?}", result.1);
    assert_eq!(result.1["error"]["code"], code);
    assert_eq!(result.1["error"]["message_key"], format!("error.api.{code}"));
}

// ---------------------------------------------------------------- encode

#[tokio::test]
async fn encode_returns_the_lontara_the_omitted_consonants_and_the_tier() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, body) = post_json(&addr, "/api/encode", &json!({ "text": "l\u{ea}\u{f1}ro\u{f1}g" })).await;
    assert_eq!(status, 200);
    let w = word(&body);
    assert_eq!(w["lontara"], LENRONG);
    assert_eq!(w["tier"], "flagged", "words in Matthes spelling use derived rules");
    assert_eq!(w["omitted"][0]["kind"], "final");
    assert_eq!(w["omitted"][0]["text"], "ng");
    assert!(w["reason"].is_null());
    assert_eq!(w["syllables"][0]["letter"], "LA");
    db.cleanup().await;
}

#[tokio::test]
async fn encode_reports_words_without_a_rule_as_out_of_scope_and_names_the_piece() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, body) = post_json(&addr, "/api/encode", &json!({ "text": "fa pas loe-loe ka" })).await;
    assert_eq!(status, 200);
    let words = body["words"].as_array().unwrap();
    assert_eq!(words.len(), 4, "every word is answered, none is dropped");
    assert_eq!(words[0]["tier"], "out_of_scope");
    assert_eq!(words[0]["reason"]["code"], "unmapped_symbol");
    assert_eq!(words[0]["reason"]["symbol"], "f");
    assert!(words[0]["lontara"].is_null());
    assert_eq!(words[1]["reason"]["code"], "unmapped_final", "a final s has no support");
    assert_eq!(words[2]["reason"]["code"], "non_letter");
    assert_eq!(words[2]["reason"]["symbol"], "-");
    assert_eq!(words[3]["tier"], "flagged");
    assert!(words[3]["lontara"].is_string(), "the valid word still gets its result");
    db.cleanup().await;
}

#[tokio::test]
async fn encode_rejects_bad_input_with_codes() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    assert_error(request(&addr, "POST", "/api/encode", Some(b"not json")).await, "invalid_json");
    assert_error(post_json(&addr, "/api/encode", &json!({ "text": 5 })).await, "invalid_json");
    assert_error(post_json(&addr, "/api/encode", &json!({})).await, "invalid_json");
    assert_error(post_json(&addr, "/api/encode", &json!({ "text": "ka", "extra": 1 })).await, "invalid_json");
    assert_error(post_json(&addr, "/api/encode", &json!({ "text": "   " })).await, "empty_text");
    assert_error(post_json(&addr, "/api/encode", &json!({ "text": "ka ".repeat(33) })).await, "too_many_words");
    assert_error(post_json(&addr, "/api/encode", &json!({ "text": "a".repeat(2049) })).await, "input_too_large");
    let huge = vec![b' '; 5000];
    assert_error(request(&addr, "POST", "/api/encode", Some(&huge)).await, "input_too_large");
    // exactly 32 words are accepted
    let (status, body) = post_json(&addr, "/api/encode", &json!({ "text": "ka ".repeat(32) })).await;
    assert_eq!(status, 200);
    assert_eq!(body["words"].as_array().unwrap().len(), 32);
    db.cleanup().await;
}

#[tokio::test]
async fn encode_answers_an_over_long_word_as_out_of_scope_not_as_an_error() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, body) = post_json(&addr, "/api/encode", &json!({ "text": "a".repeat(65) })).await;
    assert_eq!(status, 200);
    assert_eq!(word(&body)["reason"]["code"], "too_long");
    assert_eq!(word(&body)["reason"]["max"], 64);
    db.cleanup().await;
}

// ---------------------------------------------------------------- decode

#[tokio::test]
async fn decode_puts_the_candidate_with_lexicon_evidence_first_and_gives_both_glosses() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, body) = post_json(&addr, "/api/decode", &json!({ "text": LENRONG })).await;
    assert_eq!(status, 200);
    let w = word(&body);
    assert!(w["reason"].is_null());
    let first = &w["candidates"][0];
    assert_eq!(first["latin"], "l\u{ea}nr\u{f4}ng");
    assert_eq!(first["order_reason"], "lexicon_evidence");
    assert_eq!(first["evidence_strength"], 4, "one agree reading with a high Latin confidence");
    assert_eq!(first["tier"], "flagged", "evidence never raises the tier");
    assert_eq!(first["modern"], "l\u{e9}nrong", "modern spelling from the engine table, next to the Matthes spelling");
    assert_eq!(w["candidates"][1]["modern"], "l\u{e9}nro");
    let evidence = &first["evidence"][0];
    assert_eq!(evidence["entry_id"], "kb_0002_L_001");
    assert_eq!(evidence["tier"], "flagged");
    assert_eq!(evidence["lontara_status"], "agree");
    assert_eq!(evidence["latin_raw"], "l\u{ea}\u{f1}ro\u{f1}g");
    let entry = &w["entries"]["kb_0002_L_001"];
    assert_eq!(entry["headword_nl"], "Aal");
    assert_eq!(entry["printed_page"], 914);
    assert_eq!(entry["gloss_en"], "eel");
    assert_eq!(entry["gloss_id"], "belut");
    assert_eq!(entry["gloss_unsure"], false);
    // the other candidate has no evidence, and the response says why it stands where it stands
    let second = &w["candidates"][1];
    assert_eq!(second["order_reason"], "fixed_rule");
    assert_eq!(w["order_is_fixed_rule_only"], false);
    assert_eq!(w["evidence"]["status"], "ok");
    assert_eq!(w["evidence"]["readings_found"], 1);
    assert_eq!(w["total_candidates"], 2);
    assert_eq!(w["truncated"], false);
    assert_eq!(w["verification_failures"], 0);
    db.cleanup().await;
}

#[tokio::test]
async fn decode_says_so_when_the_order_is_only_the_fixed_rule() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    // KA + i, TA + i: no entry of the fixture has this Lontara
    let (_, body) = post_json(&addr, "/api/decode", &json!({ "text": "\u{1a00}\u{1a17}\u{1a08}\u{1a17}" })).await;
    let w = word(&body);
    assert_eq!(w["order_is_fixed_rule_only"], true);
    assert_eq!(w["evidence"]["readings_found"], 0);
    assert!(w["candidates"].as_array().unwrap().iter().all(|c| c["order_reason"] == "fixed_rule"));
    assert_eq!(w["letter_tier"], "proven", "ki and ti are proven syllable rows");
    assert_eq!(w["tier"], "flagged", "the Latin candidates are derived rules");
    assert_eq!(w["syllables"][0]["roman_draft"], "ki");
    assert_eq!(w["syllables"][0]["roman"], "ki");
    assert_eq!(w["syllables"][0]["roman_unconfirmed"], false);
    db.cleanup().await;
}

#[tokio::test]
async fn decode_gives_a_romanization_for_display_without_the_note_of_the_data() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    // lêñroñg: the first syllable is LA + e, whose romanization letters.csv marks "(to confirm)".
    let (_, body) = post_json(&addr, "/api/decode", &json!({ "text": LENRONG })).await;
    let first = &word(&body)["syllables"][0];
    assert_eq!(first["roman_draft"], "le (to confirm)", "the stored value is kept for the API");
    assert_eq!(first["roman"], "le");
    assert_eq!(first["roman_unconfirmed"], true);
    // Every letter row of the table, read as single syllables: no display romanization carries a note.
    let all: String = lagaligo_engine::letters::LETTERS
        .iter()
        .filter(|row| row.kind == "syllable")
        .map(|row| row.text)
        .collect::<Vec<_>>()
        .chunks(30)
        .map(|chunk| chunk.join(" "))
        .collect::<Vec<_>>()
        .join("\n");
    let mut seen = 0;
    for batch in all.lines() {
        let (status, body) = post_json(&addr, "/api/decode", &json!({ "text": batch })).await;
        assert_eq!(status, 200);
        for w in body["words"].as_array().unwrap() {
            for s in w["syllables"].as_array().unwrap() {
                seen += 1;
                let roman = s["roman"].as_str().unwrap();
                assert!(!roman.contains('(') && !roman.contains(' '), "{roman}");
            }
        }
    }
    assert!(seen >= 100, "most syllable rows were read: {seen}");
    db.cleanup().await;
}

#[tokio::test]
async fn decode_finds_evidence_through_the_latin_of_a_reading_whose_lontara_was_not_read() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (_, body) = post_json(&addr, "/api/decode", &json!({ "text": TANNI })).await;
    let w = word(&body);
    let with_evidence: Vec<&Value> = w["candidates"].as_array().unwrap().iter().filter(|c| c["evidence_strength"].as_u64().unwrap() > 0).collect();
    assert!(!with_evidence.is_empty(), "{w}");
    let evidence = &with_evidence[0]["evidence"][0];
    assert_eq!(evidence["entry_id"], "kb_0003_L_007");
    assert_eq!(evidence["lontara_status"], "missing");
    assert!(evidence["stored_lontara"].is_null(), "no Lontara is invented for it");
    assert_eq!(evidence["weight"], 1);
    db.cleanup().await;
}

#[tokio::test]
async fn decode_returns_an_entry_without_gloss_with_empty_glosses_and_not_invented_ones() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    // A+ae, PA+ae: the reading of "Aflo open", an entry that has no gloss
    let (_, body) = post_json(&addr, "/api/decode", &json!({ "text": "\u{1a15}\u{1a1b}\u{1a04}\u{1a1b}" })).await;
    let w = word(&body);
    let entry = &w["entries"]["kb_0008_R_003"];
    assert_eq!(entry["headword_nl"], "Aflo open");
    assert!(entry["gloss_en"].is_null());
    assert!(entry["gloss_id"].is_null());
    db.cleanup().await;
}

#[tokio::test]
async fn decode_names_out_of_scope_words_and_keeps_the_rest() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let text = format!("abc {LENRONG} \u{1a0b}\u{1a1a} {}", "\u{1a04}".repeat(14));
    let (status, body) = post_json(&addr, "/api/decode", &json!({ "text": text })).await;
    assert_eq!(status, 200);
    let words = body["words"].as_array().unwrap();
    assert_eq!(words.len(), 4);
    assert_eq!(words[0]["tier"], "out_of_scope");
    assert_eq!(words[0]["reason"]["code"], "non_lontara");
    assert_eq!(words[0]["reason"]["symbol"], "a");
    assert!(words[0]["candidates"].as_array().unwrap().is_empty());
    assert_eq!(words[0]["evidence"]["status"], "not_applicable");
    assert!(words[1]["reason"].is_null());
    assert_eq!(words[2]["reason"]["code"], "no_reading_for_letter");
    assert_eq!(words[2]["reason"]["letter"], "NRA");
    assert_eq!(words[2]["reason"]["position"], "initial");
    assert_eq!(words[3]["reason"]["code"], "too_many_readings");
    db.cleanup().await;
}

#[tokio::test]
async fn decode_limits_the_candidates_and_says_how_many_exist() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let text = "\u{1a04}\u{1a04}\u{1a04}";
    let (_, full) = post_json(&addr, "/api/decode", &json!({ "text": text, "max_candidates": 100 })).await;
    let total = word(&full)["total_candidates"].as_u64().unwrap();
    assert!(total > 5);
    let (_, cut) = post_json(&addr, "/api/decode", &json!({ "text": text, "max_candidates": 5 })).await;
    let w = word(&cut);
    assert_eq!(w["candidates"].as_array().unwrap().len(), 5);
    assert_eq!(w["truncated"], true);
    assert_eq!(w["total_candidates"].as_u64().unwrap(), total);
    assert_eq!(w["candidates"], json!(word(&full)["candidates"].as_array().unwrap()[..5]), "a prefix of the full list");
    db.cleanup().await;
}

#[tokio::test]
async fn decode_rejects_bad_input_with_codes() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    assert_error(post_json(&addr, "/api/decode", &json!({ "text": LENRONG, "max_candidates": 0 })).await, "invalid_max_candidates");
    assert_error(post_json(&addr, "/api/decode", &json!({ "text": LENRONG, "max_candidates": 101 })).await, "invalid_max_candidates");
    assert_error(post_json(&addr, "/api/decode", &json!({ "text": LENRONG, "max_candidates": -3 })).await, "invalid_max_candidates");
    assert_error(post_json(&addr, "/api/decode", &json!({ "text": "" })).await, "empty_text");
    assert_error(post_json(&addr, "/api/decode", &json!({ "text": "\u{1a1e} \u{1a1f}" })).await, "empty_text");
    assert_error(request(&addr, "POST", "/api/decode", Some(b"{")).await, "invalid_json");
    let many = vec!["\u{1a00}"; 33].join(" ");
    assert_error(post_json(&addr, "/api/decode", &json!({ "text": many })).await, "too_many_words");
    db.cleanup().await;
}

#[tokio::test]
async fn decode_still_answers_without_evidence_when_the_lexicon_cannot_be_read() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    sqlx::query("ALTER TABLE lexicon_readings RENAME TO lexicon_readings_gone").execute(&db.pool).await.unwrap();
    let (status, body) = post_json(&addr, "/api/decode", &json!({ "text": LENRONG })).await;
    assert_eq!(status, 200);
    let w = word(&body);
    assert_eq!(w["evidence"]["status"], "unavailable", "the response says that evidence was not available");
    assert!(w["reason"].is_null());
    assert!(!w["candidates"].as_array().unwrap().is_empty(), "the engine still answers");
    assert_eq!(w["order_is_fixed_rule_only"], true);
    db.cleanup().await;
}

#[tokio::test]
async fn decode_reads_several_words_independently_and_in_order() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (_, body) = post_json(&addr, "/api/decode", &json!({ "text": format!("{LENRONG}\u{1a1e}{BOENE}") })).await;
    let words = body["words"].as_array().unwrap();
    assert_eq!(words.len(), 2);
    assert_eq!(words[0]["input"], LENRONG);
    assert_eq!(words[1]["input"], BOENE);
    assert_eq!(words[0]["candidates"][0]["evidence"][0]["entry_id"], "kb_0002_L_001");
    assert_eq!(words[1]["candidates"][0]["evidence"][0]["entry_id"], "kb_0002_L_002");
    db.cleanup().await;
}

// ---------------------------------------------------------------- health and routes

#[tokio::test]
async fn health_reports_the_lexicon_counts() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, body) = request(&addr, "GET", "/api/health", None).await;
    assert_eq!(status, 200);
    assert_eq!(body["lexicon"]["entries"], 10);
    assert_eq!(body["lexicon"]["readings"], 17);
    db.cleanup().await;
}

#[tokio::test]
async fn an_unknown_route_and_a_wrong_method_are_not_answered_with_data() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, _) = request(&addr, "GET", "/api/encode", None).await;
    assert_eq!(status, 405);
    let (status, _) = request(&addr, "GET", "/api/nothing", None).await;
    assert_eq!(status, 404);
    db.cleanup().await;
}
// ---------------------------------------------------------------- what a typed Latin word means
async fn lookup_of(addr: &str, text: &str) -> Value {
    let (status, body) = post_json(addr, "/api/encode", &json!({ "text": text })).await;
    assert_eq!(status, 200);
    word(&body)["lookup"].clone()
}

#[tokio::test]
async fn a_typed_matthes_spelling_finds_its_entry_as_it_stands_and_the_encoding_is_still_given() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (_, body) = post_json(&addr, "/api/encode", &json!({ "text": "l\u{ea}\u{f1}ro\u{f1}g" })).await;
    assert_eq!(word(&body)["lontara"], LENRONG);
    let lookup = &word(&body)["lookup"];
    assert_eq!(lookup["status"], "ok");
    assert_eq!(lookup["level"], "matthes");
    let first = &lookup["candidates"][0];
    assert_eq!(first["evidence"][0]["entry_id"], "kb_0002_L_001");
    assert_eq!(first["tier"], "flagged", "a lexicon finding is always flagged");
    assert_eq!(first["modern"], "l\u{e9}nrong", "the modern spelling of the dictionary reading, next to the Matthes spelling");
    assert_eq!(lookup["entries"]["kb_0002_L_001"]["headword_nl"], "Aal");
    assert_eq!(lookup["entries"]["kb_0002_L_001"]["printed_page"], 914);
    assert_eq!(lookup["splits_status"], "not_needed");
    db.cleanup().await;
}

#[tokio::test]
async fn the_modern_spelling_with_a_q_or_a_plain_e_finds_the_entry_and_the_level_says_how() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    // bôene is bune in the modern spelling (the table writes the sign e as e with an acute: buné). q does not count.
    for (typed, levels) in [("bunéq", ["modern"]), ("buneq", ["modern_loose"]), ("bune", ["modern_loose"])] {
        let lookup = lookup_of(&addr, typed).await;
        assert_eq!(lookup["candidates"][0]["evidence"][0]["entry_id"], "kb_0002_L_002", "{typed}");
        assert!(levels.contains(&lookup["level"].as_str().unwrap()), "{typed}: {}", lookup["level"]);
    }
    // A spelling of Matthes with other marks is found through the folded form.
    let lookup = lookup_of(&addr, "boene").await;
    assert!(["matthes_folded", "matthes"].contains(&lookup["level"].as_str().unwrap()), "{}", lookup["level"]);
    db.cleanup().await;
}

#[tokio::test]
async fn a_word_without_an_entry_is_cut_into_a_prefix_a_stem_and_clitics_with_flagged_meanings() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    // ma + bune: the stem bune is in the fixture (Aalbes), the word as a whole is not.
    let lookup = lookup_of(&addr, "mabune").await;
    assert!(lookup["level"].is_null());
    assert!(lookup["candidates"].as_array().unwrap().is_empty());
    assert_eq!(lookup["splits_status"], "ok");
    let split = &lookup["splits"][0];
    assert_eq!(split["stem"], "bune");
    assert_eq!(split["carrier"], false);
    assert_eq!(split["tier"], "flagged");
    assert_eq!(split["pieces"][0]["position"], "prefix");
    assert_eq!(split["pieces"][0]["form"], "ma");
    assert_eq!(split["pieces"][0]["rules"][0]["status"], "flagged");
    assert_eq!(split["pieces"][0]["rules"][0]["source"], "convention");
    assert!(split["pieces"][0]["rules"][0]["meaning_id"].as_str().unwrap().len() > 3);
    assert_eq!(split["candidates"][0]["evidence"][0]["entry_id"], "kb_0002_L_002");
    assert_eq!(lookup["entries"]["kb_0002_L_002"]["headword_nl"], "Aalbes");
    // a clitic after the stem
    let lookup = lookup_of(&addr, "bunena").await;
    let pieces: Vec<String> = lookup["splits"][0]["pieces"].as_array().unwrap().iter().map(|p| p["form"].as_str().unwrap().to_string()).collect();
    assert_eq!(pieces, ["na"]);
    assert_eq!(lookup["splits"][0]["pieces"][0]["position"], "tail");
    db.cleanup().await;
}

#[tokio::test]
async fn a_word_that_is_found_as_it_is_is_not_split() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let lookup = lookup_of(&addr, "bune").await;
    assert!(lookup["splits"].as_array().unwrap().is_empty());
    assert_eq!(lookup["splits_status"], "not_needed");
    db.cleanup().await;
}

#[tokio::test]
async fn an_unknown_word_says_that_nothing_was_found_and_never_makes_up_a_meaning() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let lookup = lookup_of(&addr, "zzzz").await;
    assert_eq!(lookup["status"], "ok");
    assert!(lookup["level"].is_null());
    assert!(lookup["candidates"].as_array().unwrap().is_empty());
    assert!(lookup["splits"].as_array().unwrap().is_empty());
    assert_eq!(lookup["entries"], json!({}));
    db.cleanup().await;
}

#[tokio::test]
async fn the_encoding_is_still_given_when_the_lexicon_cannot_be_read() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    sqlx::query("ALTER TABLE lexicon_readings RENAME TO lexicon_readings_gone").execute(&db.pool).await.unwrap();
    let (status, body) = post_json(&addr, "/api/encode", &json!({ "text": "l\u{ea}\u{f1}ro\u{f1}g" })).await;
    assert_eq!(status, 200);
    assert_eq!(word(&body)["lontara"], LENRONG);
    assert_eq!(word(&body)["lookup"]["status"], "unavailable");
    db.cleanup().await;
}

// ---------------------------------------------------------------- search by meaning
async fn search_of(addr: &str, lang: &str, text: &str) -> Value {
    let (status, body) = post_json(addr, "/api/search", &json!({ "text": text, "lang": lang })).await;
    assert_eq!(status, 200, "{body:?}");
    body
}

#[tokio::test]
async fn a_meaning_in_english_finds_the_bugis_word_with_its_lontara_and_reference() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let body = search_of(&addr, "en", "eel").await;
    let w = word(&body);
    assert_eq!(w["input"], "eel");
    assert_eq!(w["match"], "whole");
    assert_eq!(w["tier"], "flagged");
    let first = &w["candidates"][0];
    assert_eq!(first["lontara"], LENRONG);
    assert_eq!(first["tier"], "flagged");
    let entry_id = first["evidence"][0]["entry_id"].as_str().unwrap();
    assert_eq!(w["entries"][entry_id]["headword_nl"], "Aal");
    assert_eq!(w["entries"][entry_id]["printed_page"], 914);
    db.cleanup().await;
}

#[tokio::test]
async fn a_meaning_in_indonesian_matches_the_indonesian_gloss_only() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let id = search_of(&addr, "id", "kismis").await;
    assert_eq!(word(&id)["match"], "whole");
    assert_eq!(word(&id)["candidates"][0]["lontara"], BOENE);
    // the same word searched as English does not match the Indonesian gloss
    let en = search_of(&addr, "en", "kismis").await;
    assert_eq!(word(&en)["match"], "none");
    db.cleanup().await;
}

#[tokio::test]
async fn a_word_is_matched_whole_and_a_piece_only_when_nothing_matches_whole() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let whole = search_of(&addr, "en", "seize").await;
    assert_eq!(word(&whole)["match"], "whole");
    // "seiz" is not a word of any gloss, only a piece of "seize"
    let partial = search_of(&addr, "en", "seiz").await;
    assert_eq!(word(&partial)["match"], "partial");
    assert!(!word(&partial)["candidates"].as_array().unwrap().is_empty());
    // "alms" is a whole word, so "alm" must not be used when "alms" is asked for
    let alms = search_of(&addr, "en", "alms").await;
    assert_eq!(word(&alms)["match"], "whole");
    assert_eq!(word(&alms)["entries_found"], 2);
    db.cleanup().await;
}

#[tokio::test]
async fn every_word_of_the_text_gets_its_own_answer_in_the_order_typed() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let body = search_of(&addr, "id", "belut, kismis zzzz").await;
    let words = body["words"].as_array().unwrap();
    assert_eq!(words.len(), 3);
    assert_eq!(words[0]["input"], "belut");
    assert_eq!(words[1]["input"], "kismis");
    assert_eq!(words[2]["input"], "zzzz");
    assert_eq!(words[2]["match"], "none");
    assert!(words[2]["candidates"].as_array().unwrap().is_empty());
    assert_eq!(words[2]["entries"], json!({}));
    db.cleanup().await;
}

#[tokio::test]
async fn a_spelling_that_the_engine_cannot_write_is_kept_without_lontara() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let body = search_of(&addr, "en", "synthetic").await;
    let first = &word(&body)["candidates"][0];
    assert_eq!(first["latin"], "fa");
    assert!(first["lontara"].is_null());
    db.cleanup().await;
}

#[tokio::test]
async fn the_search_rejects_bad_input_with_codes() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    assert_error(post_json(&addr, "/api/search", &json!({ "text": "makan", "lang": "de" })).await, "invalid_json");
    assert_error(post_json(&addr, "/api/search", &json!({ "text": "makan" })).await, "invalid_json");
    assert_error(post_json(&addr, "/api/search", &json!({ "text": "   ", "lang": "id" })).await, "empty_text");
    assert_error(post_json(&addr, "/api/search", &json!({ "text": "a ".repeat(33), "lang": "id" })).await, "too_many_words");
    assert_error(post_json(&addr, "/api/search", &json!({ "text": "a".repeat(2049), "lang": "id" })).await, "input_too_large");
    db.cleanup().await;
}

#[tokio::test]
async fn a_plain_u_is_written_in_lontara_through_the_api() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    let (status, body) = post_json(&addr, "/api/encode", &json!({ "text": "mau" })).await;
    assert_eq!(status, 200);
    assert_eq!(word(&body)["lontara"], "\u{1a06}\u{1a15}\u{1a18}");
    assert!(word(&body)["reason"].is_null());
    db.cleanup().await;
}

#[tokio::test]
async fn a_meaning_that_is_the_whole_gloss_item_comes_before_one_that_is_only_inside_a_phrase() {
    let db = TestDb::with_fixture().await;
    let addr = db.serve().await;
    // "alms" is the whole gloss of kb_0002_L_003 and only a word of the phrase "end-of-Ramadan alms" of kb_0002_L_004.
    let body = search_of(&addr, "en", "alms").await;
    let candidates = word(&body)["candidates"].as_array().unwrap();
    let entry_of = |c: &Value| c["evidence"][0]["entry_id"].as_str().unwrap().to_string();
    let order: Vec<String> = candidates.iter().map(entry_of).collect();
    assert_eq!(order.last().unwrap(), "kb_0002_L_004", "the phrase comes last: {order:?}");
    assert!(order[..order.len() - 1].iter().all(|e| e == "kb_0002_L_003"), "{order:?}");
    // the gloss of the entry is sent, so that the page can show the meaning
    assert_eq!(word(&body)["entries"]["kb_0002_L_004"]["gloss_en"], "end-of-Ramadan alms");
    db.cleanup().await;
}