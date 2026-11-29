//! The normalized Latin spelling of a reading, the form in which candidates are written and compared.
//!
//! Rules: marks on consonants are folded; each vowel nucleus is written with the most frequent Matthes spelling of
//! the vowel sign that the table gives it; a final `ng` is written `ng`. An `o` followed by an `e` that is not part
//! of the pair `oe` would merge into one nucleus, so the `e` is written with a diaeresis (the data has `ë`).

use crate::mapping::MappingTable;
use crate::segment::analyze;
use crate::types::{OutOfScopeReason, SymbolKind};

/// The spelling of the vowel with sign `sign`. `prev_sign` is the sign of the syllable before. `run_empty` tells
/// whether no consonant stands between the two vowels.
pub(crate) fn nucleus_spelling<'t>(
    table: &'t MappingTable,
    prev_sign: Option<&str>,
    run_empty: bool,
    sign: &str,
) -> Result<&'t str, OutOfScopeReason> {
    let missing = |s: &str| OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Vowel, symbol: s.to_string() };
    if run_empty && prev_sign == Some("o") && sign == "e" {
        return table.hiatus_nucleus(sign).ok_or_else(|| missing("\u{eb}"));
    }
    table.canonical_nucleus(sign).ok_or_else(|| missing(sign))
}

pub fn canonical_latin(input: &str) -> Result<String, OutOfScopeReason> {
    canonical_latin_with(MappingTable::embedded(), input)
}

/// Normalizes a reading. A reading with a piece that has no rule is out of scope, with the piece named, so the
/// caller can store "no normalized form" and not a guess.
pub fn canonical_latin_with(table: &MappingTable, input: &str) -> Result<String, OutOfScopeReason> {
    let analysis = analyze(table, input)?;
    let mut out = String::new();
    let mut prev_sign: Option<&str> = None;
    for syllable in &analysis.syllables {
        let sign = syllable.vowel_rules[0].sign.as_str();
        out.push_str(&syllable.run_folded);
        out.push_str(nucleus_spelling(table, prev_sign, syllable.run_folded.is_empty(), sign)?);
        prev_sign = Some(sign);
    }
    out.push_str(&analysis.final_folded);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_folded_and_vowels_take_the_normalized_spelling() {
        // lêñroñg: the tilde on the n is folded, the final ñg is written ng
        assert_eq!(canonical_latin("l\u{ea}\u{f1}ro\u{f1}g").unwrap(), "l\u{ea}nr\u{f4}ng");
    }

    #[test]
    fn spelling_variants_of_the_same_reading_give_the_same_form() {
        let a = canonical_latin("b\u{f4}ene").unwrap();
        let b = canonical_latin("b\u{f3}en\u{e9}").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn it_is_idempotent() {
        let once = canonical_latin("w\u{e5}rroe\u{f1}g").unwrap();
        assert_eq!(canonical_latin(&once).unwrap(), once);
    }

    #[test]
    fn a_piece_without_a_rule_is_named_not_guessed() {
        assert!(matches!(
            canonical_latin("fa"),
            Err(OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Run, .. })
        ));
    }
}
