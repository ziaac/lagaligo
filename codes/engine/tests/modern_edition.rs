//! Measurement, not a gate: does the draft modern spelling table turn the strongest evidence reading of a word of the
//! demo page into the spelling of the 2017 edition? The numbers and every miss are printed (run with --nocapture).
//! The table is never adjusted to raise the count: a change of a rule is explained in docs/modern-spelling.md.
//! The only assertions check that every word is counted exactly once and that no candidate failed the forward check.
//!
//! Evidence is built here from the lexicon file the same way the backend builds it from the database: a reading
//! supports a word when the word is one of the Lontara outcomes of the reading (`derive_reading`).
use std::collections::BTreeMap;

use lagaligo_engine::{
    DecodeOptions, EvidenceReading, LatinConfidence, LontaraStatus, MappingTable, ModernTable, decode_with, derive_reading, to_modern,
};

fn nfc_lower(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfc().collect::<String>().to_lowercase()
}

fn without_q(s: &str) -> String {
    s.chars().filter(|&c| c != 'q').collect()
}

#[test]
fn modern_spelling_against_the_edition_of_the_demo_page() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources");
    let table = MappingTable::embedded();

    // Evidence index: Lontara outcome -> readings.
    let lexicon = std::fs::read_to_string(format!("{root}/lexicon/lexicon.jsonl")).expect("lexicon file");
    let mut index: BTreeMap<String, Vec<EvidenceReading>> = BTreeMap::new();
    for line in lexicon.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).expect("lexicon line");
        let id = entry["id"].as_str().expect("entry id");
        for (ordinal, reading) in entry["readings"].as_array().into_iter().flatten().enumerate() {
            let (Some(latin), Some(conf), Some(status)) = (
                reading["latin"].as_str(),
                reading["latin_confidence"].as_str().and_then(LatinConfidence::parse),
                reading["lontara_status"].as_str().and_then(LontaraStatus::parse),
            ) else {
                continue;
            };
            let derived = derive_reading(table, latin, reading["lontara"].as_str());
            for outcome in derived.outcomes {
                index.entry(outcome).or_default().push(EvidenceReading {
                    entry_id: id.to_string(),
                    ordinal: ordinal as u32,
                    latin: latin.to_string(),
                    latin_confidence: conf,
                    lontara_status: status,
                });
            }
        }
    }

    let page: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{root}/manuscript/vol1/page-001.json")).expect("page file"))
            .expect("page json");
    let lines = page.pointer("/lines").or_else(|| page.pointer("/page/lines")).and_then(|v| v.as_array()).expect("lines");

    let mut total = 0usize;
    let mut failures = 0usize;
    let mut buckets: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let mut put = |bucket: &'static str, text: String| buckets.entry(bucket).or_default().push(text);
    // How often each rule took part in a word whose strongest evidence reading the edition confirms. A candidate that
    // was picked because it equals the edition does not count: that would prove nothing about the rule.
    let mut confirmed: BTreeMap<String, usize> = BTreeMap::new();

    for line in lines {
        for word in line["words"].as_array().expect("words") {
            let (Some(id), Some(lontara), Some(edition)) =
                (word["id"].as_str(), word["lontara"].as_str(), word["edition_latin"].as_str())
            else {
                continue;
            };
            total += 1;
            if word["split"].is_string() {
                put("a split fragment: edition_latin is the whole word, the Lontara is only a piece", format!("{id} edition {} lontara {lontara}", nfc_lower(edition)));
                continue;
            }
            let evidence = index.get(lontara).cloned().unwrap_or_default();
            let result = decode_with(lontara, &DecodeOptions { max_candidates: 50, evidence: &evidence });
            failures += result.verification_failures;
            let want = nfc_lower(edition);
            let describe = |note: &str| format!("{id} edition {want}: {note}");
            if result.reason.is_some() {
                put("the word is out of scope for decode", describe(&format!("{:?}", result.reason)));
                continue;
            }
            // The strongest evidence reading: the highest strength, the first of equals.
            let strongest = result
                .candidates
                .iter()
                .filter(|c| c.evidence_strength > 0)
                .fold(None::<&lagaligo_engine::Candidate>, |best, c| match best {
                    Some(b) if b.evidence_strength >= c.evidence_strength => Some(b),
                    _ => Some(c),
                });
            let Some(top) = strongest else {
                put("no lexicon evidence for this word", describe(&format!("top fixed-rule reading {}", result.candidates.first().map_or("none", |c| c.latin.as_str()))));
                continue;
            };
            let modern = match to_modern(&top.latin) {
                Ok(m) => m.text,
                Err(e) => {
                    put("the table has no rule for a piece", describe(&format!("{} ({e})", top.latin)));
                    continue;
                }
            };
            let mut confirm = |latin: &str| {
                if let Ok(m) = to_modern(latin) {
                    for step in m.steps {
                        *confirmed.entry(step.rule_id).or_default() += 1;
                    }
                }
            };
            if modern == want {
                confirm(&top.latin);
                put("match", describe(&format!("{} -> {modern}", top.latin)));
            } else if without_q(&want) == modern {
                confirm(&top.latin);
                put("differs only by q (the edition marks a glottal stop that Matthes does not)", describe(&format!("{} -> {modern}", top.latin)));
            } else {
                // Is the edition one of the other candidates once converted? Then the table is fine and the
                // engine's strongest reading is a different one.
                let other = result.candidates.iter().find(|c| {
                    to_modern(&c.latin).map(|m| m.text == want || m.text == without_q(&want)).unwrap_or(false)
                });
                match other {
                    Some(c) => {
                        put(
                        "the engine's strongest evidence reading differs, another candidate matches",
                        describe(&format!("strongest {} -> {modern}; matching candidate {} (evidence {})", top.latin, c.latin, c.evidence_strength)),
                    )}
                    None => put(
                        "no candidate matches (to classify by hand)",
                        describe(&format!("strongest {} -> {modern}", top.latin)),
                    ),
                }
            }
        }
    }

    println!("words of the demo page: {total}");
    for (name, items) in &buckets {
        println!("{name}: {}", items.len());
    }
    for (name, items) in &buckets {
        if *name == "match" {
            continue;
        }
        println!("--- {name} ({})", items.len());
        for item in items {
            println!("  {item}");
        }
    }
    println!("--- rules confirmed by the edition (a rule took part in a word that matches)");
    for rule in ModernTable::embedded().rules() {
        println!("  {} {} -> {}: {}", rule.rule_id, rule.from, rule.to, confirmed.get(&rule.rule_id).copied().unwrap_or(0));
    }
    println!("candidates that failed the forward check: {failures}");
    let counted: usize = buckets.values().map(Vec::len).sum();
    assert_eq!(total, 218, "the demo page has 218 words");
    assert_eq!(total, counted, "every word is counted exactly once");
    assert_eq!(failures, 0, "no candidate may fail the forward check");
}
