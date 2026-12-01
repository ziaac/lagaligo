//! Looking up a typed Latin word in the lexicon (learning-path, Requirements 1 and 5). The lexicon is read from
//! `lexicon.jsonl`, and the index is built with the same `reading_keys` that the backend uses.
//!
//! The mandatory words are asserted. The measurement over the 218 words of the demo page (typed as the edition spells
//! them, in lower case) prints its numbers and every finding, and asserts nothing about them (run with --nocapture).
use std::collections::{BTreeMap, HashMap};

use lagaligo_engine::{
    AffixTable, EvidenceReading, LatinConfidence, LontaraStatus, MatchLevel, WordLookup, loose_key, lookup_word, reading_keys, to_modern,
};

struct Index {
    maps: HashMap<MatchLevel, HashMap<String, Vec<EvidenceReading>>>,
    /// entry id -> (headword, printed page)
    entries: HashMap<String, (String, i64)>,
}

impl Index {
    fn load() -> Index {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/lexicon/lexicon.jsonl");
        let text = std::fs::read_to_string(path).expect("lexicon file");
        let mut maps: HashMap<MatchLevel, HashMap<String, Vec<EvidenceReading>>> = HashMap::new();
        let mut entries = HashMap::new();
        for line in text.lines() {
            let entry: serde_json::Value = serde_json::from_str(line).expect("lexicon line");
            let id = entry["id"].as_str().unwrap().to_string();
            entries.insert(id.clone(), (entry["headword_nl"].as_str().unwrap_or("").to_string(), entry["printed_page"].as_i64().unwrap_or(0)));
            for (ordinal, reading) in entry["readings"].as_array().into_iter().flatten().enumerate() {
                let (Some(latin), Some(conf), Some(status)) = (
                    reading["latin"].as_str(),
                    reading["latin_confidence"].as_str().and_then(LatinConfidence::parse),
                    reading["lontara_status"].as_str().and_then(LontaraStatus::parse),
                ) else {
                    continue;
                };
                let keys = reading_keys(latin);
                let row = EvidenceReading { entry_id: id.clone(), ordinal: ordinal as u32, latin: latin.to_string(), latin_confidence: conf, lontara_status: status };
                let mut put = |level: MatchLevel, key: Option<String>| {
                    if let Some(key) = key.filter(|k| !k.is_empty()) {
                        maps.entry(level).or_default().entry(key).or_default().push(row.clone());
                    }
                };
                put(MatchLevel::Matthes, Some(keys.exact));
                put(MatchLevel::MatthesFolded, keys.norm);
                put(MatchLevel::Modern, keys.modern.map(|m| m.chars().filter(|&c| c != 'q').collect()));
                put(MatchLevel::ModernLoose, keys.loose);
            }
        }
        Index { maps, entries }
    }

    fn lookup(&self, word: &str) -> WordLookup {
        lookup_word(AffixTable::embedded(), word, &|level, key| self.maps.get(&level).and_then(|m| m.get(key)).cloned().unwrap_or_default())
    }

    fn heads(&self, readings: &[EvidenceReading]) -> String {
        let mut seen: Vec<String> = Vec::new();
        for r in readings {
            let (h, p) = &self.entries[&r.entry_id];
            let s = format!("{h} h.{p}");
            if !seen.contains(&s) {
                seen.push(s);
            }
        }
        seen.join("; ")
    }

    fn has_entry(&self, readings: &[EvidenceReading], headword: &str, page: i64) -> bool {
        readings.iter().any(|r| self.entries[&r.entry_id] == (headword.to_string(), page))
    }
}

#[test]
fn the_four_spellings_of_matthes_that_were_typed_before_find_their_entries() {
    let index = Index::load();
    for word in ["lêñroñg", "bôene", "wårroeñg", "gâm\u{303}på"] {
        let found = index.lookup(word).whole.unwrap_or_else(|| panic!("{word} has no entry"));
        println!("{word}: level {}, {}", found.level.code(), index.heads(&found.readings));
        assert_eq!(found.level, MatchLevel::Matthes, "{word} is the spelling of the dictionary as it stands");
    }
    assert!(index.has_entry(&index.lookup("lêñroñg").whole.unwrap().readings, "Aal", 914));
}

#[test]
fn a_spelling_with_other_marks_is_found_through_the_folded_form() {
    let index = Index::load();
    // The marks of the vowels differ from the dictionary, the normalized forms are equal.
    let found = index.lookup("lenroñg").whole.expect("found");
    assert!(matches!(found.level, MatchLevel::MatthesFolded | MatchLevel::Matthes), "{:?}", found.level);
}

#[test]
fn manre_finds_anre_through_ma_and_the_vowel_that_ma_took() {
    let index = Index::load();
    let result = index.lookup("manre");
    println!("manre: whole {:?}", result.whole.as_ref().map(|f| (f.level.code(), index.heads(&f.readings))));
    for s in &result.splits {
        println!(
            "  split: {} + {} + {} (carrier {}) level {} -> {}",
            s.proposal.prefix.as_ref().map_or("-", |p| p.form.as_str()),
            s.proposal.stem,
            s.proposal.tails.iter().map(|t| t.form.as_str()).collect::<Vec<_>>().join("+"),
            s.proposal.carrier,
            s.found.level.code(),
            index.heads(&s.found.readings)
        );
    }
    let hit = if let Some(whole) = &result.whole {
        // The word is itself in the dictionary: then the finder does not split it (decision of the spec).
        index.has_entry(&whole.readings, "Spijs", 1061).then_some("whole")
    } else {
        result
            .splits
            .iter()
            .find(|s| {
                s.proposal.prefix.as_ref().is_some_and(|p| p.form == "ma") && s.proposal.carrier && s.proposal.stem == "anre" && index.has_entry(&s.found.readings, "Spijs", 1061)
            })
            .map(|_| "split")
    };
    assert!(hit.is_some(), "manre must find ânre (Spijs, p. 1061) through ma- + anre");
}

#[test]
fn meloka_manre_finds_lo_and_anre() {
    let index = Index::load();
    let meloka = index.lookup("meloka");
    println!("meloka: whole {:?}", meloka.whole.as_ref().map(|f| index.heads(&f.readings)));
    for s in &meloka.splits {
        println!(
            "  split: {} + {} + {} -> {}",
            s.proposal.prefix.as_ref().map_or("-", |p| p.form.as_str()),
            s.proposal.stem,
            s.proposal.tails.iter().map(|t| t.form.as_str()).collect::<Vec<_>>().join("+"),
            index.heads(&s.found.readings)
        );
    }
    assert!(
        meloka.splits.iter().any(|s| s.proposal.stem == "lo" && index.has_entry(&s.found.readings, "Willen", 1110)),
        "meloka must find ló (Willen, p. 1110)"
    );
}

#[test]
fn every_latin_example_of_the_reader_has_a_meaning_in_the_lexicon() {
    // The examples of the Latin direction in codes/frontend/app/components/ReaderForm.tsx (a frontend test pins the list).
    let index = Index::load();
    for word in ["manre", "meloka", "mata", "lalo"] {
        let result = index.lookup(word);
        assert!(result.whole.is_some() || !result.splits.is_empty(), "{word} has no meaning in the lexicon");
    }
}

#[test]
fn a_typed_word_with_q_finds_the_entry_without_the_q_and_never_with_it() {
    let index = Index::load();
    // Matthes does not mark the glottal stop, so no dictionary spelling has a q: only the levels that drop q can match.
    let found = index.lookup("sureq").whole.expect("sureq is found");
    assert!(matches!(found.level, MatchLevel::Modern | MatchLevel::ModernLoose), "{:?}", found.level);
    assert!(index.has_entry(&found.readings, "Brief", 942));
    for level in [MatchLevel::Matthes, MatchLevel::MatthesFolded] {
        assert!(index.maps.get(&level).and_then(|m| m.get("sureq")).is_none());
    }
}
#[test]
fn a_split_rebuilds_the_word_and_never_has_an_empty_stem() {
    let index = Index::load();
    for word in ["meloka", "manre", "napappaq", "ritanrereang", "makkeda", "sikkureng", "natokkong", "pajaneng", "ronnang"] {
        let result = index.lookup(word);
        for s in &result.splits {
            assert!(!s.proposal.stem.is_empty());
            assert_eq!(s.proposal.rebuilt(), loose_key(word), "{word}");
            assert!(s.proposal.pieces() <= 3);
            assert!(s.proposal.tails.len() <= 2);
        }
    }
}

#[test]
fn a_short_stem_needs_evidence_of_weight_three_or_more() {
    let index = Index::load();
    let table = AffixTable::embedded();
    for word in ["meloka", "napappaq", "tikkaqé", "mawajiq", "pajaneng", "alawa", "sikkureng"] {
        for s in &index.lookup(word).splits {
            if lagaligo_engine::vowel_groups(&s.proposal.stem) <= 1 {
                assert!(s.found.best_weight() >= table.settings.short_stem_min_weight, "{word}: {}", s.proposal.stem);
            }
        }
    }
}

/// Measurement over the demo page, not a gate.
#[test]
fn the_words_of_the_demo_page_typed_as_the_edition_spells_them() {
    let index = Index::load();
    let page: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/manuscript/vol1/page-001.json")).unwrap()).unwrap();
    let words: Vec<(String, String)> = page["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["words"].as_array().unwrap().iter())
        .filter_map(|w| Some((w["id"].as_str()?.to_string(), w["edition_latin"].as_str()?.to_string())))
        .collect();
    assert_eq!(words.len(), 218);
    // A word with a split Lontara in the page file still has its whole edition word, which is what a person types.
    let mut by_level: BTreeMap<&'static str, usize> = BTreeMap::new();
    let (mut via_split, mut none, mut with_q, mut q_found) = (0usize, 0usize, 0usize, 0usize);
    let mut conflicts: Vec<String> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    let table = AffixTable::embedded();
    for (id, edition) in &words {
        let typed = edition.to_lowercase();
        let result = index.lookup(&typed);
        let has_q = typed.contains('q');
        if has_q {
            with_q += 1;
        }
        let kind;
        if let Some(found) = &result.whole {
            *by_level.entry(found.level.code()).or_default() += 1;
            kind = format!("whole {} {}", found.level.code(), index.heads(&found.readings));
            // Does another level also have entries, with other headwords?
            for level in [MatchLevel::Modern, MatchLevel::ModernLoose] {
                if level == found.level {
                    continue;
                }
                let key = if level == MatchLevel::Modern { typed.chars().filter(|&c| c != 'q').collect::<String>() } else { loose_key(&typed) };
                if let Some(other) = index.maps.get(&level).and_then(|m| m.get(&key)) {
                    if found.level < level && other.iter().any(|r| !found.readings.iter().any(|f| f.entry_id == r.entry_id)) {
                        conflicts.push(format!("{id} {typed}: {} found {} but {} also has {}", found.level.code(), index.heads(&found.readings), level.code(), index.heads(other)));
                    }
                }
            }
            if has_q {
                q_found += 1;
            }
        } else if let Some(first) = result.splits.first() {
            via_split += 1;
            kind = format!(
                "split {} + {} + {} -> {}",
                first.proposal.prefix.as_ref().map_or("-", |p| p.form.as_str()),
                first.proposal.stem,
                first.proposal.tails.iter().map(|t| t.form.as_str()).collect::<Vec<_>>().join("+"),
                index.heads(&first.found.readings)
            );
            if has_q {
                q_found += 1;
            }
        } else {
            none += 1;
            kind = "none".to_string();
        }
        rows.push(format!("{id} {typed}: {kind}"));
    }
    let whole: usize = by_level.values().sum();
    println!("words of the demo page, typed as the edition spells them: {}", words.len());
    println!("found as a whole word: {whole} {by_level:?}");
    println!("found only through a stem: {via_split}");
    println!("nothing found: {none}");
    println!("words with a q in the edition spelling: {with_q}, of which found (q is ignored when matching): {q_found}");
    println!("settings: {:?}", table.settings);
    println!("--- findings of the Matthes level that another level contradicts ({})", conflicts.len());
    for c in &conflicts {
        println!("  {c}");
    }
    println!("--- every word");
    for r in &rows {
        println!("  {r}");
    }
    assert_eq!(whole + via_split + none, words.len(), "every word is counted once");
    let _ = to_modern("a");
}
