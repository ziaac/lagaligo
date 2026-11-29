//! Measurement, not a gate: for agree readings of the lexicon, is the stored Latin among the candidates that
//! `decode` gives for the stored Lontara, and at which rank, WITHOUT evidence?
//! The numbers are printed (run with --nocapture). Misses are listed, never hidden. The only assertions check that
//! every reading is counted once and that no candidate failed the forward check.

use std::collections::BTreeMap;

use lagaligo_engine::{canonical_latin, decode};

#[test]
fn decode_against_the_agree_readings_of_the_lexicon() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/lexicon/lexicon.jsonl");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let mut total = 0usize;
    let mut buckets: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut out_of_scope: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut absent: Vec<String> = Vec::new();
    let mut truncated_words = 0usize;
    let mut failures = 0usize;
    let mut candidate_counts: Vec<usize> = Vec::new();

    for (n, line) in text.lines().enumerate() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("line {}: {e}", n + 1));
        let Some(readings) = entry["readings"].as_array() else { continue };
        for reading in readings {
            if reading["lontara_status"] != "agree" || reading["latin_confidence"] != "high" {
                continue;
            }
            let (Some(latin), Some(stored)) = (reading["latin"].as_str(), reading["lontara"].as_str()) else { continue };
            total += 1;
            let result = decode(stored);
            failures += result.verification_failures;
            if let Some(reason) = &result.reason {
                *out_of_scope.entry(reason.code()).or_default() += 1;
                continue;
            }
            if result.truncated {
                truncated_words += 1;
            }
            candidate_counts.push(result.total_candidates as usize);
            let Ok(canonical) = canonical_latin(latin) else {
                *buckets.entry("the stored Latin has no normalized form (out of scope)").or_default() += 1;
                continue;
            };
            match result.candidates.iter().position(|c| c.latin == canonical) {
                Some(0) => *buckets.entry("rank 1").or_default() += 1,
                Some(1..=2) => *buckets.entry("rank 2 to 3").or_default() += 1,
                Some(3..=9) => *buckets.entry("rank 4 to 10").or_default() += 1,
                Some(_) => *buckets.entry("rank 11 to 50").or_default() += 1,
                None => {
                    let cause = if result.truncated {
                        "absent: cut by the cap of 50 candidates"
                    } else if lagaligo_engine::reproduces(&canonical, stored) {
                        "absent: a valid reading that is not generated (a variable vowel spelling)"
                    } else {
                        "absent: the stored Latin and Lontara are not consistent under the table"
                    };
                    *buckets.entry(cause).or_default() += 1;
                    absent.push(format!("{cause}: {latin} -> {canonical} from {stored} ({})", entry["id"]));
                }
            }
        }
    }

    candidate_counts.sort_unstable();
    let oos: usize = out_of_scope.values().sum();
    println!("agree readings with Latin confidence high: {total}");
    println!("decode out of scope:                       {oos} {out_of_scope:?}");
    for (name, n) in &buckets {
        println!("{name}: {n}");
    }
    if !candidate_counts.is_empty() {
        let len = candidate_counts.len();
        println!(
            "candidates per word (all readings): median {}, 90th percentile {}, maximum {}",
            candidate_counts[len / 2],
            candidate_counts[len * 9 / 10],
            candidate_counts[len - 1]
        );
    }
    println!("words with more candidates than the cap of 50: {truncated_words}");
    println!("candidates that failed the forward check: {failures}");
    for line in absent.iter().take(25) {
        println!("  missing: {line}");
    }

    let counted: usize = buckets.values().sum::<usize>() + oos;
    assert!(total > 10_000, "the lexicon was read");
    assert_eq!(total, counted, "every reading is counted exactly once");
    assert_eq!(failures, 0, "no candidate may fail the forward check");
}
