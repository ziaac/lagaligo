//! Measurement, not a gate: how often encode(latin) reproduces the stored Lontara of agree readings.
//! The numbers are printed (run with --nocapture). Mismatches are listed, never hidden.
//! The only assertions check that every reading was counted exactly once.

use std::collections::BTreeMap;

use lagaligo_engine::{Tier, encode};

#[test]
fn encode_against_the_agree_readings_of_the_lexicon() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/lexicon/lexicon.jsonl");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let mut total = 0usize;
    let mut exact = 0usize;
    let mut via_alternative = 0usize;
    let mut mismatch: Vec<String> = Vec::new();
    let mut syllable_count_differs = 0usize;
    let mut same_count: Vec<String> = Vec::new();
    let mut out_of_scope: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut out_of_scope_examples: BTreeMap<&'static str, String> = BTreeMap::new();

    for (n, line) in text.lines().enumerate() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("line {}: {e}", n + 1));
        let Some(readings) = entry["readings"].as_array() else { continue };
        for reading in readings {
            if reading["lontara_status"] != "agree" || reading["latin_confidence"] != "high" {
                continue;
            }
            let (Some(latin), Some(stored)) = (reading["latin"].as_str(), reading["lontara"].as_str()) else { continue };
            total += 1;
            let result = encode(latin);
            match &result.lontara {
                None => {
                    let code = result.reason.as_ref().expect("out of scope carries a reason").code();
                    *out_of_scope.entry(code).or_default() += 1;
                    out_of_scope_examples.entry(code).or_insert_with(|| format!("{latin} ({})", entry["id"]));
                    assert_eq!(result.tier, Tier::OutOfScope);
                }
                Some(got) if got == stored => exact += 1,
                Some(_) if result.alternatives.iter().any(|a| a.lontara == stored) => via_alternative += 1,
                Some(got) => {
                    // A Lontara syllable has exactly one letter (U+1A00 to U+1A16). If the counts differ, the Latin
                    // and the stored Lontara do not describe the same number of syllables.
                    let letters = |s: &str| s.chars().filter(|c| ('\u{1A00}'..='\u{1A16}').contains(c)).count();
                    if letters(got) != letters(stored) {
                        syllable_count_differs += 1;
                    } else {
                        same_count.push(format!("{latin}  stored {stored}  got {got}  ({})", entry["id"]));
                    }
                    mismatch.push(format!("{latin}  stored {stored}  got {got}  ({})", entry["id"]));
                }
            }
        }
    }

    let oos: usize = out_of_scope.values().sum();
    println!("agree readings with Latin confidence high: {total}");
    println!("exact match with the stored Lontara:        {exact}");
    println!("stored Lontara is one of the alternatives:  {via_alternative}");
    println!("out of scope:                               {oos} {out_of_scope:?}");
    for (code, example) in &out_of_scope_examples {
        println!("  e.g. {code}: {example}");
    }
    println!("mismatch (neither result nor alternative):  {}", mismatch.len());
    println!("  of these, the number of syllables differs:   {syllable_count_differs}");
    println!("  of these, same number of syllables:          {}", same_count.len());
    for line in same_count.iter().take(40) {
        println!("  {line}");
    }

    assert!(total > 10_000, "the lexicon was read");
    assert_eq!(total, exact + via_alternative + oos + mismatch.len(), "every reading is counted exactly once");
}
