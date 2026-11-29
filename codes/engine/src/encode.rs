//! Latin (Matthes spelling) to Lontara. Pure and deterministic: the same input gives the same output.
//!
//! Method: split the word at its vowel nuclei, then look up each consonant run and each nucleus in the Mapping
//! table. A piece with no rule makes the whole word out of scope. Nothing is guessed. Where the data shows more
//! than one Lontara outcome, the one with the highest support is used, ties are broken by rule id, and the other
//! outcomes are returned as alternatives.

use unicode_normalization::UnicodeNormalization;

use crate::letters::syllable_text;
use crate::mapping::{ClusterRule, MappingTable, Position, VowelRule};
use crate::types::{
    Alternative, AlternativeSource, EncodeResult, Omitted, OmittedKind, OutOfScopeReason, SymbolKind, SyllableOut, Tier,
};

pub const MAX_WORD_CHARS: usize = 64;

#[derive(Debug, Clone)]
struct Unit {
    base: char,
    marks: Vec<char>,
}

fn is_combining(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn unit_nfc(unit: &Unit) -> String {
    std::iter::once(unit.base).chain(unit.marks.iter().copied()).nfc().collect()
}

fn run_nfc(run: &[Unit]) -> String {
    run.iter().flat_map(|u| std::iter::once(u.base).chain(u.marks.iter().copied())).nfc().collect()
}

/// Lowercase NFD text into letter units. Anything that is not a Latin letter or a combining mark is rejected.
fn units_of(text: &str) -> Result<Vec<Unit>, OutOfScopeReason> {
    let mut out: Vec<Unit> = Vec::new();
    for c in text.nfd() {
        if is_combining(c) {
            match out.last_mut() {
                Some(unit) => unit.marks.push(c),
                None => return Err(OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Mark, symbol: c.to_string() }),
            }
        } else if c.is_ascii_lowercase() {
            out.push(Unit { base: c, marks: Vec::new() });
        } else {
            return Err(OutOfScopeReason::NonLetter(c));
        }
    }
    Ok(out)
}

struct Segmented {
    /// runs[i] is the consonant run before nucleus i. The last item is the run after the last nucleus.
    runs: Vec<Vec<Unit>>,
    /// Nuclei in NFC. The pair o + e (marks on either, no diaeresis on e) is one nucleus: the table shows it as sign u.
    nuclei: Vec<String>,
}

fn segment(units: &[Unit]) -> Segmented {
    let mut runs = Vec::new();
    let mut nuclei = Vec::new();
    let mut current: Vec<Unit> = Vec::new();
    let mut i = 0;
    while i < units.len() {
        let unit = &units[i];
        if is_vowel(unit.base) {
            let mut raw: Vec<char> = std::iter::once(unit.base).chain(unit.marks.iter().copied()).collect();
            let next_is_e = i + 1 < units.len() && units[i + 1].base == 'e' && !units[i + 1].marks.contains(&'\u{0308}');
            if unit.base == 'o' && next_is_e {
                raw.push('e');
                raw.extend(units[i + 1].marks.iter().copied());
                i += 1;
            }
            nuclei.push(raw.into_iter().nfc().collect());
            runs.push(std::mem::take(&mut current));
        } else {
            current.push(unit.clone());
        }
        i += 1;
    }
    runs.push(current);
    Segmented { runs, nuclei }
}

/// The run with marks folded. A mark the table does not fold makes the word out of scope, with the unit named.
fn fold_run(table: &MappingTable, run: &[Unit]) -> Result<String, OutOfScopeReason> {
    let mut folded = String::new();
    for unit in run {
        if unit.marks.iter().any(|m| !table.folds_mark(*m)) {
            return Err(OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Mark, symbol: unit_nfc(unit) });
        }
        folded.push(unit.base);
    }
    Ok(folded)
}

fn omitted_kind(coda: &str, onset: &str) -> OmittedKind {
    if coda == onset {
        OmittedKind::Geminate
    } else if matches!(coda, "m" | "n" | "ng" | "nj") {
        OmittedKind::Nasal
    } else {
        OmittedKind::Other
    }
}

pub fn encode(input: &str) -> EncodeResult {
    encode_with(MappingTable::embedded(), input)
}

pub fn encode_with(table: &MappingTable, input: &str) -> EncodeResult {
    match try_encode(table, input) {
        Ok(result) => result,
        Err(reason) => EncodeResult::out_of_scope(input, reason),
    }
}

fn try_encode(table: &MappingTable, input: &str) -> Result<EncodeResult, OutOfScopeReason> {
    let count = input.chars().count();
    if count == 0 {
        return Err(OutOfScopeReason::EmptyInput);
    }
    if count > MAX_WORD_CHARS {
        return Err(OutOfScopeReason::TooLong { max: MAX_WORD_CHARS, found: count });
    }
    let units = units_of(&input.to_lowercase())?;
    let seg = segment(&units);
    if seg.nuclei.is_empty() {
        return Err(OutOfScopeReason::NoVowel);
    }

    let mut syllables: Vec<SyllableOut> = Vec::new();
    let mut omitted: Vec<Omitted> = Vec::new();
    let mut statuses = Vec::new();
    // Rules per syllable, kept for the alternatives.
    let mut choices: Vec<(&[ClusterRule], &[VowelRule])> = Vec::new();

    for (index, nucleus) in seg.nuclei.iter().enumerate() {
        let position = if index == 0 { Position::Initial } else { Position::Medial };
        let folded = fold_run(table, &seg.runs[index])?;
        let run_rules = table.cluster_rules(position, &folded).ok_or_else(|| OutOfScopeReason::UnmappedSymbol {
            kind: SymbolKind::Run,
            symbol: run_nfc(&seg.runs[index]),
        })?;
        let vowel_rules = table
            .vowel_rules(nucleus)
            .ok_or_else(|| OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Vowel, symbol: nucleus.clone() })?;
        let (run_rule, vowel_rule) = (&run_rules[0], &vowel_rules[0]);

        let key = format!("{}_{}", run_rule.letter.to_lowercase(), vowel_rule.sign);
        let lontara = syllable_text(&run_rule.letter, &vowel_rule.sign)
            .ok_or_else(|| OutOfScopeReason::MissingLetterData { key: key.clone() })?;
        let syllable_status = table.syllable_rule(&key).map(|r| r.status);

        statuses.push(run_rule.status);
        statuses.push(vowel_rule.status);
        // A syllable row missing from the table counts as flagged, never as proven.
        statuses.push(syllable_status.unwrap_or(crate::mapping::RuleStatus::Flagged));

        if !run_rule.coda.is_empty() {
            omitted.push(Omitted {
                kind: omitted_kind(&run_rule.coda, &run_rule.onset),
                text: run_rule.coda.clone(),
                before_syllable: Some(index),
            });
        }
        syllables.push(SyllableOut {
            index,
            run: run_nfc(&seg.runs[index]),
            nucleus: nucleus.clone(),
            letter: run_rule.letter.clone(),
            sign: vowel_rule.sign.clone(),
            lontara: lontara.to_string(),
            run_rule: run_rule.rule_id.clone(),
            vowel_rule: vowel_rule.rule_id.clone(),
            run_variable: run_rule.variable,
            vowel_variable: vowel_rule.variable,
            letter_tier: Tier::from_statuses(syllable_status),
        });
        choices.push((run_rules, vowel_rules));
    }

    // The run after the last vowel. Only final consonants with support in the table are allowed (currently ng).
    let last_run = seg.runs.last().expect("segment always returns at least one run");
    let final_folded = fold_run(table, last_run)?;
    if !final_folded.is_empty() {
        let rule = table.final_rule(&final_folded).ok_or_else(|| OutOfScopeReason::UnmappedSymbol {
            kind: SymbolKind::Final,
            symbol: run_nfc(last_run),
        })?;
        statuses.push(rule.status);
        omitted.push(Omitted { kind: OmittedKind::Final, text: final_folded, before_syllable: None });
    }

    let texts: Vec<String> = syllables.iter().map(|s| s.lontara.clone()).collect();
    let mut alternatives = Vec::new();
    for (index, (run_rules, vowel_rules)) in choices.iter().enumerate() {
        let chosen_sign = &syllables[index].sign;
        let chosen_letter = &syllables[index].letter;
        for rule in run_rules.iter().skip(1) {
            let key = format!("{}_{}", rule.letter.to_lowercase(), chosen_sign);
            let text = syllable_text(&rule.letter, chosen_sign).ok_or(OutOfScopeReason::MissingLetterData { key })?;
            alternatives.push(Alternative {
                syllable: index,
                source: AlternativeSource::Run,
                rule_id: rule.rule_id.clone(),
                lontara: replace_one(&texts, index, text),
                support: rule.support,
                total: rule.total,
                share: rule.share,
            });
        }
        for rule in vowel_rules.iter().skip(1) {
            let key = format!("{}_{}", chosen_letter.to_lowercase(), rule.sign);
            let text = syllable_text(chosen_letter, &rule.sign).ok_or(OutOfScopeReason::MissingLetterData { key })?;
            alternatives.push(Alternative {
                syllable: index,
                source: AlternativeSource::Vowel,
                rule_id: rule.rule_id.clone(),
                lontara: replace_one(&texts, index, text),
                support: rule.support,
                total: rule.total,
                share: rule.share,
            });
        }
    }

    Ok(EncodeResult {
        input: input.to_string(),
        tier: Tier::from_statuses(statuses),
        lontara: Some(texts.concat()),
        syllables,
        omitted,
        alternatives,
        reason: None,
    })
}

fn replace_one(texts: &[String], index: usize, replacement: &str) -> String {
    texts
        .iter()
        .enumerate()
        .map(|(i, t)| if i == index { replacement } else { t.as_str() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::OutOfScopeReason as R;

    fn lontara(input: &str) -> String {
        let result = encode(input);
        assert!(result.reason.is_none(), "{input:?} is out of scope: {:?}", result.reason);
        result.lontara.expect("lontara present when in scope")
    }

    // The five readings of design section 2.2. They hold with the derived table.
    #[test]
    fn the_five_design_examples_encode_to_the_stored_lontara() {
        assert_eq!(lontara("l\u{ea}\u{f1}ro\u{f1}g"), "\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"); // lêñroñg
        assert_eq!(lontara("b\u{f4}ene"), "\u{1a05}\u{1a18}\u{1a0a}\u{1a19}"); // bôene
        assert_eq!(lontara("w\u{e5}rroe\u{f1}g"), "\u{1a13}\u{1a1b}\u{1a11}\u{1a18}"); // wårroeñg
        assert_eq!(lontara("r\u{e2}pp\u{e5}"), "\u{1a11}\u{1a04}\u{1a1b}"); // râppå
        assert_eq!(lontara("g\u{e5}tt\u{e5}\u{f1}g"), "\u{1a01}\u{1a1b}\u{1a08}\u{1a1b}"); // gåttåñg
    }

    #[test]
    fn omitted_consonants_are_listed() {
        let result = encode("w\u{e5}rroe\u{f1}g");
        assert_eq!(
            result.omitted,
            vec![
                Omitted { kind: OmittedKind::Geminate, text: "r".into(), before_syllable: Some(1) },
                Omitted { kind: OmittedKind::Final, text: "ng".into(), before_syllable: None },
            ]
        );
    }

    #[test]
    fn nasal_before_consonant_is_listed_as_nasal() {
        let result = encode("ant\u{ee}moe"); // antîmoe: the n before t is written in Latin, not in Lontara
        assert!(result.omitted.iter().any(|o| o.kind == OmittedKind::Nasal && o.text == "n"));
    }

    #[test]
    fn composed_and_decomposed_input_give_the_same_result() {
        let composed = encode("l\u{ea}\u{f1}ro\u{f1}g");
        let decomposed = encode("le\u{302}n\u{303}ron\u{303}g");
        assert_eq!(composed.lontara, decomposed.lontara);
        assert_eq!(composed.syllables, decomposed.syllables);
        assert_eq!(composed.omitted, decomposed.omitted);
        assert_eq!(composed.tier, decomposed.tier);
    }

    #[test]
    fn upper_case_is_accepted() {
        assert_eq!(lontara("Haroe\u{ea}na"), lontara("haroe\u{ea}na"));
    }

    #[test]
    fn same_input_same_output() {
        assert_eq!(encode("g\u{e2}m\u{303}p\u{e5}"), encode("g\u{e2}m\u{303}p\u{e5}"));
    }

    #[test]
    fn output_uses_only_the_buginese_block() {
        for word in ["l\u{ea}\u{f1}ro\u{f1}g", "b\u{f4}ene", "t\u{e2}pp\u{f3}", "sid\u{e5}kka"] {
            for c in lontara(word).chars() {
                assert!(('\u{1A00}'..='\u{1A1F}').contains(&c), "{c:?} in {word:?}");
            }
        }
    }

    #[test]
    fn variable_run_returns_alternatives_with_support() {
        // m with a tilde before p: MPA (149) is the best outcome, PA (35) is shown as an alternative.
        let result = encode("g\u{e2}m\u{303}p\u{e5}");
        assert_eq!(result.lontara.as_deref(), Some("\u{1a01}\u{1a07}\u{1a1b}")); // GA, MPA + ae
        assert!(result.syllables[1].run_variable);
        let alt = result.alternatives.iter().find(|a| a.source == AlternativeSource::Run).expect("run alternative");
        assert_eq!(alt.lontara, "\u{1a01}\u{1a04}\u{1a1b}"); // GA, PA + ae
        assert!(alt.support > 0 && alt.support < alt.total);
        assert!(alt.share > 0.0 && alt.share < 0.5);
    }

    #[test]
    fn variable_vowel_returns_the_sign_alternative() {
        // â is the sign a in 93.1 percent and the sign ae in 6.9 percent of the data.
        let result = encode("k\u{e2}");
        assert_eq!(result.lontara.as_deref(), Some("\u{1a00}"));
        assert!(result.alternatives.iter().any(|a| a.source == AlternativeSource::Vowel && a.lontara == "\u{1a00}\u{1a1b}"));
    }

    #[test]
    fn every_derived_word_is_flagged_not_proven() {
        assert_eq!(encode("ka").tier, Tier::Flagged);
        assert_eq!(encode("l\u{ea}\u{f1}ro\u{f1}g").tier, Tier::Flagged);
    }

    #[test]
    fn syllable_rows_keep_their_own_tier() {
        let ka = encode("ka");
        assert_eq!(ka.syllables[0].letter_tier, Tier::Proven, "KA + a is a proven row");
        let wa = encode("wa");
        assert_eq!(wa.syllables[0].letter_tier, Tier::Flagged, "VA rows stay flagged (name_mismatch)");
        let ke = encode("k\u{ea}");
        assert_eq!(ke.syllables[0].letter_tier, Tier::Flagged, "the sign e is unconfirmed");
    }

    #[test]
    fn empty_input_is_out_of_scope() {
        assert_eq!(encode("").reason, Some(R::EmptyInput));
        assert_eq!(encode("").tier, Tier::OutOfScope);
        assert_eq!(encode("").lontara, None);
    }

    #[test]
    fn over_64_characters_is_out_of_scope() {
        let long = "a".repeat(65);
        assert_eq!(encode(&long).reason, Some(R::TooLong { max: 64, found: 65 }));
        assert!(encode(&"a".repeat(64)).reason.is_none());
    }

    #[test]
    fn hyphen_space_and_digits_are_out_of_scope() {
        assert_eq!(encode("loe-loe").reason, Some(R::NonLetter('-')));
        assert_eq!(encode("a b").reason, Some(R::NonLetter(' ')));
        assert_eq!(encode("a1").reason, Some(R::NonLetter('1')));
    }

    #[test]
    fn a_final_glottal_or_other_final_is_out_of_scope_not_wrong() {
        for word in ["pas", "tek"] {
            let result = encode(word);
            assert_eq!(result.tier, Tier::OutOfScope, "{word}");
            assert!(
                matches!(result.reason, Some(R::UnmappedSymbol { kind: SymbolKind::Final, .. })),
                "{word}: {:?}",
                result.reason
            );
        }
    }

    #[test]
    fn unmapped_pieces_are_named() {
        assert_eq!(
            encode("fa").reason,
            Some(R::UnmappedSymbol { kind: SymbolKind::Run, symbol: "f".into() })
        );
        // plain u has no rule (the data writes the sign u as oe)
        assert_eq!(
            encode("ku").reason,
            Some(R::UnmappedSymbol { kind: SymbolKind::Vowel, symbol: "u".into() })
        );
        // a mark on a consonant that the table does not fold
        assert!(matches!(
            encode("k\u{326}a").reason,
            Some(R::UnmappedSymbol { kind: SymbolKind::Mark, .. })
        ));
    }

    #[test]
    fn a_word_without_a_vowel_is_out_of_scope() {
        assert_eq!(encode("g").reason, Some(R::NoVowel));
    }

    #[test]
    fn out_of_scope_results_carry_no_lontara_and_no_syllables() {
        let result = encode("fa");
        assert!(result.lontara.is_none() && result.syllables.is_empty() && result.alternatives.is_empty());
    }
}
