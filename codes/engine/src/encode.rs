//! Latin (Matthes spelling) to Lontara. Pure and deterministic: the same input gives the same output.
//!
//! Method: split the word at its vowel nuclei, then look up each consonant run and each nucleus in the Mapping
//! table. A piece with no rule makes the whole word out of scope. Nothing is guessed. Where the data shows more
//! than one Lontara outcome, the one with the highest support is used, ties are broken by rule id, and the other
//! outcomes are returned as alternatives.

use crate::letters::syllable_text;
use crate::mapping::{MappingTable, RuleStatus};
use crate::segment::analyze_with;
use crate::types::{
    Alternative, AlternativeSource, EncodeResult, Omitted, OmittedKind, OutOfScopeReason, SyllableOut, Tier,
};

pub use crate::segment::MAX_WORD_CHARS;

fn omitted_kind(coda: &str, onset: &str) -> OmittedKind {
    if coda == onset {
        OmittedKind::Geminate
    } else if matches!(coda, "m" | "n" | "ng" | "nj") {
        OmittedKind::Nasal
    } else {
        OmittedKind::Other
    }
}

pub(crate) fn omitted_kind_of(coda: &str, onset: &str) -> OmittedKind {
    omitted_kind(coda, onset)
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

fn syllable_key(letter: &str, sign: &str) -> String {
    format!("{}_{}", letter.to_lowercase(), sign)
}

fn try_encode(table: &MappingTable, input: &str) -> Result<EncodeResult, OutOfScopeReason> {
    // A person types the vowel u as u. Matthes writes it oe, and that still works.
    let analysis = analyze_with(table, input, true)?;

    let mut syllables: Vec<SyllableOut> = Vec::new();
    let mut omitted: Vec<Omitted> = Vec::new();
    let mut statuses = Vec::new();

    for (index, s) in analysis.syllables.iter().enumerate() {
        let (run_rule, vowel_rule) = (&s.run_rules[0], &s.vowel_rules[0]);
        let key = syllable_key(&run_rule.letter, &vowel_rule.sign);
        let lontara = syllable_text(&run_rule.letter, &vowel_rule.sign)
            .ok_or_else(|| OutOfScopeReason::MissingLetterData { key: key.clone() })?;
        let syllable_status = table.syllable_rule(&key).map(|r| r.status);

        statuses.push(run_rule.status);
        statuses.push(vowel_rule.status);
        // A syllable row missing from the table counts as flagged, never as proven.
        statuses.push(syllable_status.unwrap_or(RuleStatus::Flagged));

        if !run_rule.coda.is_empty() {
            omitted.push(Omitted {
                kind: omitted_kind(&run_rule.coda, &run_rule.onset),
                text: run_rule.coda.clone(),
                before_syllable: Some(index),
            });
        }
        syllables.push(SyllableOut {
            index,
            run: s.run_text.clone(),
            nucleus: s.nucleus.clone(),
            letter: run_rule.letter.clone(),
            sign: vowel_rule.sign.clone(),
            lontara: lontara.to_string(),
            run_rule: run_rule.rule_id.clone(),
            vowel_rule: vowel_rule.rule_id.clone(),
            run_variable: run_rule.variable,
            vowel_variable: vowel_rule.variable,
            letter_tier: Tier::from_statuses(syllable_status),
        });
    }

    if let Some(rule) = analysis.final_rule {
        statuses.push(rule.status);
        omitted.push(Omitted { kind: OmittedKind::Final, text: analysis.final_folded.clone(), before_syllable: None });
    }

    let texts: Vec<String> = syllables.iter().map(|s| s.lontara.clone()).collect();
    let mut alternatives = Vec::new();
    for (index, s) in analysis.syllables.iter().enumerate() {
        let chosen_sign = &syllables[index].sign;
        let chosen_letter = &syllables[index].letter;
        for rule in s.run_rules.iter().skip(1) {
            let key = syllable_key(&rule.letter, chosen_sign);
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
        for rule in s.vowel_rules.iter().skip(1) {
            let key = syllable_key(chosen_letter, &rule.sign);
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

/// Every Lontara string that the table gives for this Latin word, over all combinations of the choices at each
/// run and each vowel. It is an independent way to enumerate the outcomes (a product, not a per-syllable check)
/// and serves as the oracle for the forward check of candidates. None when the word is out of scope or when there
/// are more than `limit` outcomes.
pub fn encode_all(table: &MappingTable, input: &str, limit: usize) -> Option<Vec<String>> {
    let analysis = analyze_with(table, input, true).ok()?;
    let mut results: Vec<String> = vec![String::new()];
    for s in &analysis.syllables {
        let mut options: Vec<&str> = Vec::new();
        for run_rule in s.run_rules {
            for vowel_rule in s.vowel_rules {
                options.push(syllable_text(&run_rule.letter, &vowel_rule.sign)?);
            }
        }
        options.sort_unstable();
        options.dedup();
        let mut next = Vec::with_capacity(results.len() * options.len());
        for prefix in &results {
            for option in &options {
                next.push(format!("{prefix}{option}"));
            }
        }
        if next.len() > limit {
            return None;
        }
        results = next;
    }
    results.sort();
    results.dedup();
    Some(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{OutOfScopeReason as R, SymbolKind};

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
        assert_eq!(encode("fa").reason, Some(R::UnmappedSymbol { kind: SymbolKind::Run, symbol: "f".into() }));
        // a mark on a consonant that the table does not fold
        assert!(matches!(encode("k\u{326}a").reason, Some(R::UnmappedSymbol { kind: SymbolKind::Mark, .. })));
    }

    // A vowel that stands alone, at the start of a word or after another vowel, is written with the letter A and a sign.
    const A: &str = "\u{1a15}";
    const MA: &str = "\u{1a06}";
    const SIGN_I: &str = "\u{1a17}";
    const SIGN_U: &str = "\u{1a18}";
    const SIGN_E: &str = "\u{1a19}";
    const SIGN_O: &str = "\u{1a1a}";

    #[test]
    fn a_plain_u_is_the_sign_u_as_people_type_it() {
        assert_eq!(lontara("mau"), format!("{MA}{A}{SIGN_U}"));
        assert_eq!(lontara("ku"), "\u{1a00}\u{1a18}");
        // the spelling of Matthes still works and gives the same Lontara
        assert_eq!(lontara("soera"), lontara("sura"));
        assert_eq!(lontara("mao\u{e8}"), lontara("mau"));
    }

    #[test]
    fn a_vowel_at_the_start_or_after_another_vowel_takes_the_letter_a() {
        assert_eq!(lontara("ai"), format!("{A}{A}{SIGN_I}"));
        assert_eq!(lontara("mai"), format!("{MA}{A}{SIGN_I}"));
        assert_eq!(lontara("mao"), format!("{MA}{A}{SIGN_O}"));
        assert_eq!(lontara("mae"), format!("{MA}{A}{SIGN_E}"));
        assert_eq!(lontara("mua"), format!("{MA}{SIGN_U}{A}"));
        assert_eq!(lontara("mia"), format!("{MA}{SIGN_I}{A}"));
        assert_eq!(lontara("ua"), format!("{A}{SIGN_U}{A}"));
        assert_eq!(lontara("ia"), format!("{A}{SIGN_I}{A}"));
        assert_eq!(lontara("ao"), format!("{A}{A}{SIGN_O}"));
        assert_eq!(lontara("ae"), format!("{A}{A}{SIGN_E}"));
    }

    #[test]
    fn the_sign_u_through_a_plain_u_is_flagged_like_the_sign_u_of_matthes() {
        assert_eq!(encode("mau").tier, encode("maoe").tier);
        assert_eq!(encode("mau").syllables.len(), 2, "ma and A with the sign u");
        assert_eq!(encode("mau").syllables[1].vowel_rule, encode("maoe").syllables[1].vowel_rule);
        assert_eq!(encode("mau").syllables[1].nucleus, "u");
        assert_eq!(encode("mau").syllables[1].letter, "A");
    }

    #[test]
    fn a_plain_u_is_not_trusted_in_the_lexicon_normal_form() {
        // The lexicon is read without the typed-u rule: Matthes never writes u.
        assert!(crate::canonical_latin("k\u{e2}unass\u{e1}").is_err());
        assert!(crate::canonical_latin("mau").is_err());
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

    #[test]
    fn encode_all_lists_every_outcome_and_contains_the_result() {
        let table = MappingTable::embedded();
        let word = "g\u{e2}m\u{303}p\u{e5}";
        let all = encode_all(table, word, 1000).expect("small word");
        let best = encode(word).lontara.unwrap();
        assert!(all.contains(&best));
        assert!(all.len() >= 4, "two runs and two vowels give at least four outcomes: {all:?}");
    }

    #[test]
    fn encode_all_gives_up_beyond_its_limit() {
        assert_eq!(encode_all(MappingTable::embedded(), "g\u{e2}m\u{303}p\u{e5}", 1), None);
    }
}
