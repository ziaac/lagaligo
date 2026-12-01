//! Searching the lexicon by the meaning of a word in Indonesian or English (the third mode of the Lontara reader). The
//! lexicon is read from `lexicon.jsonl`. The words that must be found are asserted. The position of each is printed (run
//! with --nocapture), and nothing orders the results by a special rule: the order is the strength of the evidence.
use std::collections::HashSet;

use lagaligo_engine::{
    Candidate, EvidenceReading, GlossIndex, GlossMatch, LatinConfidence, LontaraStatus, canonical_latin, group_by_spelling, prefer_exact, words_of,
};

struct Entry {
    id: String,
    headword: String,
    page: i64,
    gloss_en: Option<String>,
    gloss_id: Option<String>,
    /// (reading, grouping key)
    readings: Vec<(EvidenceReading, String)>,
}

struct Lexicon {
    entries: Vec<Entry>,
    en: GlossIndex,
    id: GlossIndex,
}

struct Found {
    kind: GlossMatch,
    entries: usize,
    candidates: Vec<Candidate>,
}

fn text(v: &serde_json::Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

impl Lexicon {
    fn load() -> Lexicon {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/lexicon/lexicon.jsonl");
        let source = std::fs::read_to_string(path).expect("lexicon file");
        let mut entries = Vec::new();
        for line in source.lines() {
            let value: serde_json::Value = serde_json::from_str(line).expect("lexicon line");
            let id = value["id"].as_str().unwrap().to_string();
            let mut readings = Vec::new();
            for (ordinal, r) in value["readings"].as_array().into_iter().flatten().enumerate() {
                let (Some(latin), Some(conf), Some(status)) = (
                    r["latin"].as_str(),
                    r["latin_confidence"].as_str().and_then(LatinConfidence::parse),
                    r["lontara_status"].as_str().and_then(LontaraStatus::parse),
                ) else {
                    continue;
                };
                let key = canonical_latin(latin).unwrap_or_else(|_| latin.to_string());
                readings.push((
                    EvidenceReading { entry_id: id.clone(), ordinal: ordinal as u32, latin: latin.to_string(), latin_confidence: conf, lontara_status: status },
                    key,
                ));
            }
            entries.push(Entry {
                id,
                headword: value["headword_nl"].as_str().unwrap_or("").to_string(),
                page: value["printed_page"].as_i64().unwrap_or(0),
                gloss_en: text(&value["gloss_en"]),
                gloss_id: text(&value["gloss_id"]),
                readings,
            });
        }
        let en = GlossIndex::build(entries.iter().enumerate().filter_map(|(i, e)| e.gloss_en.as_deref().map(|g| (i, g))));
        let id = GlossIndex::build(entries.iter().enumerate().filter_map(|(i, e)| e.gloss_id.as_deref().map(|g| (i, g))));
        Lexicon { entries, en, id }
    }

    fn search(&self, lang: &str, word: &str) -> Found {
        let hits = if lang == "id" { self.id.find(word) } else { self.en.find(word) };
        let pairs: Vec<(&EvidenceReading, String)> =
            hits.entries.iter().flat_map(|&i| self.entries[i].readings.iter().map(|(r, k)| (r, k.clone()))).collect();
        let exact: HashSet<&str> = hits.exact.iter().map(|&i| self.entries[i].id.as_str()).collect();
        let candidates = prefer_exact(group_by_spelling(&pairs), |id| exact.contains(id));
        Found { kind: hits.kind, entries: hits.entries.len(), candidates }
    }

    fn entry_of(&self, entry_id: &str) -> &Entry {
        // ids look like kb_0149_L_003, and the entries are in file order, so look the id up by its readings
        self.entries.iter().find(|e| e.readings.first().is_some_and(|(r, _)| r.entry_id == entry_id)).expect("entry")
    }

    /// The 1-based position of the group of a Latin spelling that has an entry with this headword on this page.
    fn position(&self, found: &Found, latin: &str, headword: &str, page: i64) -> Option<usize> {
        let key = canonical_latin(latin).unwrap_or_else(|_| latin.to_string());
        let at = found.candidates.iter().position(|c| {
            c.latin == key && c.evidence.iter().any(|e| {
                let entry = self.entry_of(&e.entry_id);
                entry.headword == headword && entry.page == page
            })
        })?;
        Some(at + 1)
    }
}

fn report(lex: &Lexicon, lang: &str, word: &str, found: &Found, latin: &str, headword: &str, page: i64) -> Option<usize> {
    let position = lex.position(found, latin, headword, page);
    println!(
        "{lang} {word:>8}: {} match, {} entries, {} Bugis words, {latin} ({headword}, p. {page}) at position {}",
        found.kind.code(),
        found.entries,
        found.candidates.len(),
        position.map_or("none".to_string(), |p| p.to_string()),
    );
    let top: Vec<String> = found.candidates.iter().take(6).map(|c| format!("{}({})", c.latin, c.evidence_strength)).collect();
    println!("    top: {}", top.join(" "));
    position
}

#[test]
fn indonesian_words_find_the_bugis_words_that_the_lexicon_gives() {
    let lex = Lexicon::load();
    let makan = lex.search("id", "makan");
    assert_eq!(makan.kind, GlossMatch::Whole);
    // The entry Spijs has the gloss "makanan", which is not the word "makan". The entry Spijzigen (memberi makan) is on the
    // same page 1061 and has the same Bugis word.
    assert!(report(&lex, "id", "makan", &makan, "\u{e2}nre", "Spijzigen", 1061).is_some(), "makan finds ânre through Spijzigen");
    assert!(lex.position(&makan, "\u{e2}nre", "Spijs", 1061).is_none(), "Spijs is not a whole-word match of makan");

    let makanan = lex.search("id", "makanan");
    assert_eq!(makanan.kind, GlossMatch::Whole);
    assert!(report(&lex, "id", "makanan", &makanan, "\u{e2}nre", "Spijs", 1061).is_some(), "makanan finds ânre through Spijs");

    let mau = lex.search("id", "mau");
    assert_eq!(mau.kind, GlossMatch::Whole);
    assert!(report(&lex, "id", "mau", &mau, "l\u{f3}", "Willen", 1110).is_some(), "mau finds ló through Willen");
}

#[test]
fn a_sentence_is_searched_word_by_word() {
    let lex = Lexicon::load();
    let words = words_of("mau makan");
    assert_eq!(words, vec!["mau", "makan"]);
    let groups: Vec<Found> = words.iter().map(|w| lex.search("id", w)).collect();
    assert_eq!(groups.len(), 2, "one group of results per word");
    assert!(groups.iter().all(|g| g.kind == GlossMatch::Whole && !g.candidates.is_empty()));
    println!("mau makan: {} Bugis words for mau, {} for makan", groups[0].candidates.len(), groups[1].candidates.len());
}

#[test]
fn english_words_find_the_bugis_words_that_the_lexicon_gives() {
    let lex = Lexicon::load();
    let food = lex.search("en", "food");
    assert_eq!(food.kind, GlossMatch::Whole);
    let food_at = report(&lex, "en", "food", &food, "\u{e2}nre", "Spijs", 1061);
    let eat = lex.search("en", "eat");
    assert_eq!(eat.kind, GlossMatch::Whole);
    let eat_at = lex.position(&eat, "\u{e2}nre", "Spijs", 1061).or_else(|| lex.position(&eat, "\u{e2}nre", "Spijzigen", 1061));
    println!("en      eat: {} match, {} entries, {} Bugis words, ânre at position {}", eat.kind.code(), eat.entries, eat.candidates.len(), eat_at.map_or("none".to_string(), |p| p.to_string()));
    assert!(food_at.is_some() || eat_at.is_some(), "eat or food finds ânre (Spijs, p. 1061)");
    assert!(food_at.is_some(), "food finds ânre through Spijs");

    let want = lex.search("en", "want");
    assert_eq!(want.kind, GlossMatch::Whole);
    assert!(report(&lex, "en", "want", &want, "l\u{f3}", "Willen", 1110).is_some(), "want finds ló through Willen");
}

#[test]
fn the_examples_of_the_search_have_a_whole_word_meaning_and_results() {
    let lex = Lexicon::load();
    for (lang, word) in [("id", "mau"), ("id", "makan"), ("en", "want"), ("en", "food")] {
        let found = lex.search(lang, word);
        assert_eq!(found.kind, GlossMatch::Whole, "{lang} {word}");
        assert!(!found.candidates.is_empty(), "{lang} {word}");
    }
}

#[test]
fn a_whole_word_never_matches_inside_a_longer_word_in_the_real_lexicon() {
    let lex = Lexicon::load();
    // Every entry that "makan" finds has the word makan as a whole word of its gloss.
    let hits = lex.id.find("makan");
    assert_eq!(hits.kind, GlossMatch::Whole);
    for entry in hits.entries {
        let gloss = lex.entries[entry].gloss_id.as_deref().unwrap();
        assert!(words_of(gloss).iter().any(|w| w == "makan"), "{gloss}");
    }
    let hits = lex.en.find("eat");
    for entry in hits.entries {
        let gloss = lex.entries[entry].gloss_en.as_deref().unwrap();
        assert!(words_of(gloss).iter().any(|w| w == "eat"), "{gloss}");
    }
}

/// The Bugis word at a position, by its normalized spelling.
fn at(found: &Found, latin: &str) -> Option<usize> {
    let key = canonical_latin(latin).unwrap_or_else(|_| latin.to_string());
    found.candidates.iter().position(|c| c.latin == key).map(|p| p + 1)
}

#[test]
fn a_meaning_that_is_the_whole_item_comes_before_one_inside_a_phrase() {
    let lex = Lexicon::load();
    let mau = lex.search("id", "mau");
    let lo = at(&mau, "l\u{f3}");
    let teya = at(&mau, "t\u{ea}ya");
    println!("id mau: ló at {lo:?}, têya at {teya:?}");
    assert_eq!(lo, Some(1), "mau finds ló first");
    assert!(teya.is_some_and(|t| t > 1), "têya (tidak mau) is not above ló: {teya:?}");

    let want = lex.search("en", "want");
    assert_eq!(at(&want, "l\u{f3}"), Some(1), "want finds ló first");

    let makan = lex.search("id", "makan");
    assert_eq!(at(&makan, "\u{e2}nre"), Some(1), "makan finds ânre first");

    let eat = lex.search("en", "eat");
    println!("en eat: ânre at {:?} of {}", at(&eat, "\u{e2}nre"), eat.candidates.len());
    let food = lex.search("en", "food");
    println!("en food: ânre at {:?} of {}", at(&food, "\u{e2}nre"), food.candidates.len());
}

#[test]
fn every_exact_word_is_above_every_phrase_word_in_the_real_lexicon() {
    let lex = Lexicon::load();
    for (lang, word) in [("id", "mau"), ("id", "makan"), ("en", "want"), ("en", "eat"), ("en", "food")] {
        let hits = if lang == "id" { lex.id.find(word) } else { lex.en.find(word) };
        let exact: HashSet<&str> = hits.exact.iter().map(|&i| lex.entries[i].id.as_str()).collect();
        let found = lex.search(lang, word);
        let flags: Vec<bool> = found.candidates.iter().map(|c| c.evidence.iter().any(|e| exact.contains(e.entry_id.as_str()))).collect();
        let first_phrase = flags.iter().position(|f| !f).unwrap_or(flags.len());
        assert!(flags[first_phrase..].iter().all(|f| !f), "{lang} {word}: an exact word below a phrase word");
        println!("{lang} {word}: {} exact words, then {} phrase words", first_phrase, flags.len() - first_phrase);
    }
}