//! Lontara to ranked Latin candidates. Pure and deterministic. No model, no guessing.
//!
//! Method:
//! 1. Read the Lontara word into syllables (letter plus vowel sign). An unknown character, a letter with no rule at
//!    its position, more than 24 syllables, or more than 100,000 possible readings is out of scope.
//! 2. Every rule of the Mapping table for a letter at its position is a possible reading of that syllable: the run
//!    of consonants Latin writes (it may contain a coda that Lontara drops, such as a geminate or a nasal), and the
//!    normalized spelling of the vowel sign. A final `ng` is optional.
//! 3. Lexicon evidence, given as plain data, is normalized and checked in the forward direction. Evidence that is
//!    not a reading of this Lontara is listed as skipped, not dropped.
//! 4. Every candidate is verified in the forward direction before it is returned.
//! 5. Ranking key, in this order: more evidence strength, fewer inserted consonants, Latin string ascending.
//!    The key is a fixed rule. It is not a probability.
//! 6. At most `max_candidates` are returned. `truncated` and `total_candidates` say how many exist.

use std::collections::{BTreeMap, HashMap};

use crate::canonical::{canonical_latin_with, nucleus_spelling};
use crate::evidence::{EvidenceReading, EvidenceRef, SkipReason, SkippedEvidence, evidence_weight};
use crate::encode::omitted_kind_of;
use crate::lontara::{LontaraSyllable, MAX_SYLLABLES, parse_word, split_words};
use crate::mapping::{MappingTable, Position, RuleStatus};
use crate::segment::analyze;
use crate::types::{Omitted, OmittedKind, OutOfScopeReason, Tier};

pub const DEFAULT_MAX_CANDIDATES: usize = 50;
/// More possible readings than this is out of scope. The engine does not sample.
pub const MAX_READINGS: u64 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reencode {
    /// Encoding the candidate gives exactly the input.
    Exact,
    /// The input is one of the outcomes that the table lists for the candidate, not the best-supported one.
    ViaAlternative,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// The normalized Latin spelling.
    pub latin: String,
    /// `Flagged` while any rule used is derived from data. Never raised by evidence.
    pub tier: Tier,
    /// Consonants that Latin writes and Lontara does not: dropped codas plus a final consonant.
    pub inserted_codas: u8,
    pub reencode: Reencode,
    pub omitted: Vec<Omitted>,
    pub evidence: Vec<EvidenceRef>,
    /// Sum, over distinct lexicon entries, of the best weight of each. Zero when there is no evidence.
    pub evidence_strength: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecodeResult {
    pub input: String,
    pub tier: Tier,
    /// Tier of the letter-level reading of the input: `Proven` only if every syllable row is proven.
    pub letter_tier: Tier,
    pub syllables: Vec<LontaraSyllable>,
    pub candidates: Vec<Candidate>,
    /// Distinct candidates that exist (before the cap).
    pub total_candidates: u64,
    pub truncated: bool,
    pub skipped_evidence: Vec<SkippedEvidence>,
    /// Candidates that failed the forward check. It must be zero. A non-zero value is a defect, and is reported.
    pub verification_failures: usize,
    pub reason: Option<OutOfScopeReason>,
}

impl DecodeResult {
    fn out_of_scope(input: &str, reason: OutOfScopeReason) -> DecodeResult {
        DecodeResult {
            input: input.to_string(),
            tier: Tier::OutOfScope,
            letter_tier: Tier::OutOfScope,
            syllables: Vec::new(),
            candidates: Vec::new(),
            total_candidates: 0,
            truncated: false,
            skipped_evidence: Vec::new(),
            verification_failures: 0,
            reason: Some(reason),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DecodeOptions<'a> {
    pub max_candidates: usize,
    pub evidence: &'a [EvidenceReading],
}

impl Default for DecodeOptions<'_> {
    fn default() -> Self {
        DecodeOptions { max_candidates: DEFAULT_MAX_CANDIDATES, evidence: &[] }
    }
}

pub fn decode(input: &str) -> DecodeResult {
    decode_word(MappingTable::embedded(), input, &DecodeOptions::default())
}

pub fn decode_with(input: &str, options: &DecodeOptions<'_>) -> DecodeResult {
    decode_word(MappingTable::embedded(), input, options)
}

/// Reads several words, each independently and in order. `evidence_for` gives the evidence of one word.
pub fn decode_text(
    table: &MappingTable,
    text: &str,
    max_candidates: usize,
    evidence_for: &dyn Fn(&str) -> Vec<EvidenceReading>,
) -> Vec<DecodeResult> {
    split_words(text)
        .iter()
        .map(|word| {
            let evidence = evidence_for(word);
            decode_word(table, word, &DecodeOptions { max_candidates, evidence: &evidence })
        })
        .collect()
}

pub fn decode_word(table: &MappingTable, input: &str, options: &DecodeOptions<'_>) -> DecodeResult {
    match try_decode(table, input, options) {
        Ok(result) => result,
        Err(reason) => DecodeResult::out_of_scope(input, reason),
    }
}

/// Whether `latin` is a reading of `lontara` according to the Mapping table (the forward check).
pub fn reproduces(latin: &str, lontara: &str) -> bool {
    let table = MappingTable::embedded();
    match parse_word(table, lontara) {
        Ok(syllables) => match_latin(table, latin, &syllables).is_some(),
        Err(_) => false,
    }
}

struct Matched {
    inserted_codas: u8,
    omitted: Vec<Omitted>,
    statuses: Vec<RuleStatus>,
    exact: bool,
}

/// The forward check. The word must have as many syllables as the target, and each syllable must have a run rule
/// whose letter and a vowel rule whose sign equal those of the target syllable.
fn match_latin(table: &MappingTable, latin: &str, target: &[LontaraSyllable]) -> Option<Matched> {
    let analysis = analyze(table, latin).ok()?;
    if analysis.syllables.len() != target.len() {
        return None;
    }
    let mut exact = true;
    let mut omitted = Vec::new();
    let mut statuses = Vec::new();
    let mut inserted_codas = 0u8;
    for (index, (s, t)) in analysis.syllables.iter().zip(target).enumerate() {
        let run_at = s.run_rules.iter().position(|r| r.letter == t.letter)?;
        let vowel_at = s.vowel_rules.iter().position(|v| v.sign == t.sign)?;
        if run_at != 0 || vowel_at != 0 {
            exact = false;
        }
        let (run_rule, vowel_rule) = (&s.run_rules[run_at], &s.vowel_rules[vowel_at]);
        statuses.push(run_rule.status);
        statuses.push(vowel_rule.status);
        statuses.push(table.syllable_rule(&t.key).map(|r| r.status).unwrap_or(RuleStatus::Flagged));
        if !run_rule.coda.is_empty() {
            inserted_codas = inserted_codas.saturating_add(1);
            omitted.push(Omitted {
                kind: omitted_kind_of(&run_rule.coda, &run_rule.onset),
                text: run_rule.coda.clone(),
                before_syllable: Some(index),
            });
        }
    }
    if let Some(rule) = analysis.final_rule {
        inserted_codas = inserted_codas.saturating_add(1);
        statuses.push(rule.status);
        omitted.push(Omitted { kind: OmittedKind::Final, text: analysis.final_folded.clone(), before_syllable: None });
    }
    Some(Matched { inserted_codas, omitted, statuses, exact })
}

struct Piece {
    text: String,
    has_coda: bool,
}

struct Row {
    latin: String,
    codas: u8,
    strength: u32,
}

fn try_decode(table: &MappingTable, input: &str, options: &DecodeOptions<'_>) -> Result<DecodeResult, OutOfScopeReason> {
    let syllables = parse_word(table, input)?;
    if syllables.len() > MAX_SYLLABLES {
        return Err(OutOfScopeReason::NoSegmentation { syllables: syllables.len(), max: MAX_SYLLABLES });
    }

    // The possible spellings of each syllable.
    let mut pieces: Vec<Vec<Piece>> = Vec::with_capacity(syllables.len());
    for (index, syllable) in syllables.iter().enumerate() {
        let (position, position_name) =
            if index == 0 { (Position::Initial, "initial") } else { (Position::Medial, "medial") };
        let rules = table.cluster_rules_for_letter(position, &syllable.letter);
        if rules.is_empty() {
            return Err(OutOfScopeReason::NoReadingForLetter {
                letter: syllable.letter.clone(),
                position: position_name,
            });
        }
        let prev_sign = index.checked_sub(1).map(|p| syllables[p].sign.as_str());
        let mut options_here = Vec::with_capacity(rules.len());
        for rule in rules {
            let nucleus = nucleus_spelling(table, prev_sign, rule.run.is_empty(), &syllable.sign)?;
            options_here.push(Piece { text: format!("{}{}", rule.run, nucleus), has_coda: !rule.coda.is_empty() });
        }
        pieces.push(options_here);
    }
    let finals = table.final_rules();

    let mut radices: Vec<u64> = pieces.iter().map(|p| p.len() as u64).collect();
    radices.push(1 + finals.len() as u64);
    let total = radices.iter().fold(1u64, |acc, r| acc.saturating_mul(*r));
    if total > MAX_READINGS {
        return Err(OutOfScopeReason::TooManyReadings { count: total, max: MAX_READINGS });
    }

    // Every reading the table allows.
    let mut rows: Vec<Row> = Vec::with_capacity(total as usize);
    for combo in 0..total {
        let mut rest = combo;
        let mut latin = String::new();
        let mut codas = 0u8;
        for (i, options_here) in pieces.iter().enumerate() {
            let choice = &options_here[(rest % radices[i]) as usize];
            rest /= radices[i];
            latin.push_str(&choice.text);
            if choice.has_coda {
                codas += 1;
            }
        }
        let final_choice = (rest % radices[pieces.len()]) as usize;
        if final_choice > 0 {
            latin.push_str(&finals[final_choice - 1].run);
            codas += 1;
        }
        rows.push(Row { latin, codas, strength: 0 });
    }

    // Evidence: normalize, check forward, group by candidate.
    let mut skipped: Vec<SkippedEvidence> = Vec::new();
    let mut evidence_by_latin: BTreeMap<String, Vec<(&EvidenceReading, u32)>> = BTreeMap::new();
    for reading in options.evidence {
        let skip = |reason: SkipReason| SkippedEvidence {
            entry_id: reading.entry_id.clone(),
            ordinal: reading.ordinal,
            latin: reading.latin.clone(),
            reason,
        };
        match canonical_latin_with(table, &reading.latin) {
            Err(reason) => skipped.push(skip(SkipReason::OutOfScope(reason))),
            Ok(canonical) => {
                if match_latin(table, &canonical, &syllables).is_some() {
                    let weight = evidence_weight(reading.lontara_status, reading.latin_confidence);
                    evidence_by_latin.entry(canonical).or_default().push((reading, weight));
                } else {
                    skipped.push(skip(SkipReason::NotAReading));
                }
            }
        }
    }

    let mut index_of: HashMap<String, usize> =
        rows.iter().enumerate().map(|(i, row)| (row.latin.clone(), i)).collect();
    let mut evidence_refs: HashMap<String, (Vec<EvidenceRef>, u32)> = HashMap::new();
    for (latin, readings) in &evidence_by_latin {
        let mut refs: Vec<EvidenceRef> = readings
            .iter()
            .map(|(r, w)| EvidenceRef { entry_id: r.entry_id.clone(), ordinal: r.ordinal, weight: *w })
            .collect();
        refs.sort_by(|a, b| a.entry_id.cmp(&b.entry_id).then(a.ordinal.cmp(&b.ordinal)));
        let mut best_per_entry: BTreeMap<&str, u32> = BTreeMap::new();
        for r in &refs {
            let slot = best_per_entry.entry(r.entry_id.as_str()).or_insert(0);
            *slot = (*slot).max(r.weight);
        }
        let strength: u32 = best_per_entry.values().sum();
        match index_of.get(latin) {
            Some(&i) => rows[i].strength = strength,
            None => {
                // A reading that the lexicon has and the enumeration did not list (for example a different vowel
                // spelling). It passed the forward check above, so it is a candidate.
                let codas = match_latin(table, latin, &syllables).map(|m| m.inserted_codas).unwrap_or(u8::MAX);
                index_of.insert(latin.clone(), rows.len());
                rows.push(Row { latin: latin.clone(), codas, strength });
            }
        }
        evidence_refs.insert(latin.clone(), (refs, strength));
    }

    // Fixed ranking key.
    rows.sort_by(|a, b| {
        b.strength
            .cmp(&a.strength)
            .then_with(|| a.codas.cmp(&b.codas))
            .then_with(|| a.latin.cmp(&b.latin))
    });
    let total_candidates = rows.len() as u64;
    let truncated = rows.len() > options.max_candidates;

    let mut candidates = Vec::new();
    let mut verification_failures = 0usize;
    for row in rows.iter().take(options.max_candidates) {
        match match_latin(table, &row.latin, &syllables) {
            Some(m) => {
                let (evidence, strength) = evidence_refs.get(&row.latin).cloned().unwrap_or((Vec::new(), 0));
                candidates.push(Candidate {
                    latin: row.latin.clone(),
                    tier: Tier::from_statuses(m.statuses),
                    inserted_codas: m.inserted_codas,
                    reencode: if m.exact { Reencode::Exact } else { Reencode::ViaAlternative },
                    omitted: m.omitted,
                    evidence,
                    evidence_strength: strength,
                });
            }
            None => verification_failures += 1,
        }
    }

    let letter_tier = if syllables.iter().all(|s| s.tier == Tier::Proven) { Tier::Proven } else { Tier::Flagged };
    let tier = if !candidates.is_empty() && candidates.iter().all(|c| c.tier == Tier::Proven) {
        Tier::Proven
    } else {
        Tier::Flagged
    };
    Ok(DecodeResult {
        input: input.to_string(),
        tier,
        letter_tier,
        syllables,
        candidates,
        total_candidates,
        truncated,
        skipped_evidence: skipped,
        verification_failures,
        reason: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::{LatinConfidence, LontaraStatus};
    use crate::types::OutOfScopeReason as R;

    const LENRONG: &str = "\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"; // LA+e, NRA+o  (lêñroñg)

    fn evidence(entry: &str, latin: &str, status: LontaraStatus, conf: LatinConfidence) -> EvidenceReading {
        EvidenceReading {
            entry_id: entry.into(),
            ordinal: 0,
            latin: latin.into(),
            latin_confidence: conf,
            lontara_status: status,
        }
    }

    fn latins(result: &DecodeResult) -> Vec<&str> {
        result.candidates.iter().map(|c| c.latin.as_str()).collect()
    }

    #[test]
    fn a_word_without_evidence_lists_the_readings_with_fewer_inserted_consonants_first() {
        let result = decode(LENRONG);
        assert!(result.reason.is_none());
        assert_eq!(latins(&result), vec!["l\u{ea}nr\u{f4}", "l\u{ea}nr\u{f4}ng"]);
        assert_eq!(result.candidates[0].inserted_codas, 0);
        assert_eq!(result.candidates[1].inserted_codas, 1);
        assert_eq!(result.total_candidates, 2);
        assert!(!result.truncated);
        assert!(result.candidates.iter().all(|c| c.evidence.is_empty() && c.evidence_strength == 0));
    }

    #[test]
    fn evidence_lifts_a_candidate_to_the_top_and_stays_flagged() {
        let ev = [evidence("kb_0002_L_001", "l\u{ea}\u{f1}ro\u{f1}g", LontaraStatus::Agree, LatinConfidence::High)];
        let result = decode_with(LENRONG, &DecodeOptions { max_candidates: 50, evidence: &ev });
        assert_eq!(result.candidates[0].latin, "l\u{ea}nr\u{f4}ng", "the candidate with evidence comes first");
        assert_eq!(result.candidates[0].evidence_strength, 4);
        assert_eq!(result.candidates[0].evidence[0].entry_id, "kb_0002_L_001");
        assert_eq!(result.candidates[0].evidence[0].tier(), Tier::Flagged);
        assert_eq!(result.candidates[0].tier, Tier::Flagged, "evidence never raises the tier");
        assert_eq!(result.candidates[1].evidence_strength, 0);
    }

    #[test]
    fn evidence_strength_counts_each_entry_once_with_its_best_weight() {
        let mut second = evidence("kb_0002_L_001", "l\u{ea}nro\u{f1}g", LontaraStatus::OneModel, LatinConfidence::High);
        second.ordinal = 1;
        let ev = [
            evidence("kb_0002_L_001", "l\u{ea}\u{f1}ro\u{f1}g", LontaraStatus::Agree, LatinConfidence::High),
            second,
            evidence("kb_0009_L_001", "l\u{ea}\u{f1}ro\u{f1}g", LontaraStatus::Resolved, LatinConfidence::High),
        ];
        let result = decode_with(LENRONG, &DecodeOptions { max_candidates: 50, evidence: &ev });
        assert_eq!(result.candidates[0].evidence_strength, 4 + 3, "entry one counts 4 (not 4 + 1), entry two counts 3");
        assert_eq!(result.candidates[0].evidence.len(), 3);
    }

    #[test]
    fn evidence_that_is_not_a_reading_is_listed_as_skipped_not_dropped() {
        let ev = [
            evidence("kb_a", "sid\u{e5}kka", LontaraStatus::Agree, LatinConfidence::High),
            evidence("kb_b", "fa", LontaraStatus::Agree, LatinConfidence::High),
        ];
        let result = decode_with(LENRONG, &DecodeOptions { max_candidates: 50, evidence: &ev });
        assert_eq!(result.skipped_evidence.len(), 2);
        assert_eq!(result.skipped_evidence[0].reason, SkipReason::NotAReading);
        assert!(matches!(result.skipped_evidence[1].reason, SkipReason::OutOfScope(_)));
        assert!(result.candidates.iter().all(|c| c.evidence.is_empty()));
    }

    #[test]
    fn a_candidate_reached_through_a_variable_run_is_marked_via_alternative() {
        // GA, then PA with the sign ae. Latin `mp` is mostly written with MPA, so reading PA as `mp` is an alternative.
        let result = decode("\u{1a01}\u{1a04}\u{1a1b}");
        let find = |latin: &str| result.candidates.iter().find(|c| c.latin == latin).unwrap_or_else(|| panic!("{latin} missing"));
        assert_eq!(find("gap\u{e5}").reencode, Reencode::Exact);
        assert_eq!(find("gamp\u{e5}").reencode, Reencode::ViaAlternative);
        assert!(find("gamp\u{e5}").omitted.iter().any(|o| o.text == "m"));
        assert_eq!(result.verification_failures, 0);
    }

    #[test]
    fn an_o_followed_by_an_e_is_written_with_a_diaeresis_so_it_does_not_merge() {
        // A+o, A+e
        let result = decode("\u{1a15}\u{1a1a}\u{1a15}\u{1a19}");
        assert!(latins(&result).contains(&"\u{f4}\u{eb}"), "{:?}", latins(&result));
        assert_eq!(result.verification_failures, 0);
        for candidate in &result.candidates {
            assert!(reproduces(&candidate.latin, "\u{1a15}\u{1a1a}\u{1a15}\u{1a19}"), "{}", candidate.latin);
        }
    }

    #[test]
    fn the_cap_is_reported_and_never_silent() {
        let table = MappingTable::embedded();
        let word = "\u{1a04}\u{1a04}\u{1a04}"; // PA, PA, PA
        let medial = table.cluster_rules_for_letter(Position::Medial, "PA").len() as u64;
        let initial = table.cluster_rules_for_letter(Position::Initial, "PA").len() as u64;
        let finals = 1 + table.final_rules().len() as u64;
        let expected = initial * medial * medial * finals;
        let full = decode_with(word, &DecodeOptions { max_candidates: 1000, evidence: &[] });
        assert_eq!(full.total_candidates, expected);
        assert!(!full.truncated);
        let cut = decode_with(word, &DecodeOptions { max_candidates: 5, evidence: &[] });
        assert!(cut.truncated);
        assert_eq!(cut.candidates.len(), 5);
        assert_eq!(cut.total_candidates, expected);
        assert_eq!(cut.candidates, full.candidates[..5].to_vec(), "the cut list is a prefix of the full ranked list");
    }

    #[test]
    fn candidates_have_no_duplicates() {
        let result = decode_with("\u{1a04}\u{1a04}\u{1a04}", &DecodeOptions { max_candidates: 1000, evidence: &[] });
        let mut seen = std::collections::HashSet::new();
        assert!(result.candidates.iter().all(|c| seen.insert(c.latin.clone())));
    }

    #[test]
    fn out_of_scope_cases_are_named() {
        assert_eq!(decode("").reason, Some(R::EmptyInput));
        assert_eq!(decode("abc").reason, Some(R::NonLontara('a')));
        // 25 syllables
        let long = "\u{1a00}".repeat(25);
        assert_eq!(decode(&long).reason, Some(R::NoSegmentation { syllables: 25, max: 24 }));
        // NRA at the start of a word: the data has no such word
        assert_eq!(
            decode("\u{1a0b}\u{1a1a}").reason,
            Some(R::NoReadingForLetter { letter: "NRA".into(), position: "initial" })
        );
        // too many readings
        let many = "\u{1a04}".repeat(14);
        assert!(matches!(decode(&many).reason, Some(R::TooManyReadings { .. })));
        for text in ["", "abc", long.as_str(), many.as_str()] {
            let r = decode(text);
            assert_eq!(r.tier, Tier::OutOfScope);
            assert!(r.candidates.is_empty() && !r.truncated);
        }
    }

    #[test]
    fn the_letter_level_reading_can_be_proven_but_candidates_stay_flagged() {
        // KA + i, TA + i: plain rows with the signs i
        let result = decode("\u{1a00}\u{1a17}\u{1a08}\u{1a17}");
        assert_eq!(result.letter_tier, Tier::Proven);
        assert_eq!(result.tier, Tier::Flagged);
        assert!(result.candidates.iter().all(|c| c.tier == Tier::Flagged));
        assert_eq!(result.syllables[0].roman_draft, "ki");
    }

    #[test]
    fn words_are_read_independently_and_in_order() {
        let none = |_: &str| Vec::new();
        let both = decode_text(MappingTable::embedded(), &format!("{LENRONG} \u{1a00}\u{1a17}\u{1a1e}\u{1a08}"), 50, &none);
        assert_eq!(both.len(), 3);
        assert_eq!(both[0], decode(LENRONG));
        assert_eq!(both[1], decode("\u{1a00}\u{1a17}"));
        assert_eq!(both[2], decode("\u{1a08}"));
    }

    #[test]
    fn reproduces_matches_the_forward_check() {
        assert!(reproduces("l\u{ea}nr\u{f4}ng", LENRONG));
        assert!(reproduces("l\u{ea}\u{f1}ro\u{f1}g", LENRONG), "raw Matthes spelling is accepted too");
        assert!(!reproduces("l\u{ea}nr\u{f4}k", LENRONG), "a final k has no support");
        assert!(!reproduces("lenro", "\u{1a00}"), "different number of syllables");
    }
}
