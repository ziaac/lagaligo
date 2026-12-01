//! Splitting a Latin word (Matthes spelling) into consonant runs and vowel nuclei, and looking each piece up in the
//! Mapping table. One implementation serves `encode`, `canonical_latin` and the checking of candidates.

use unicode_normalization::UnicodeNormalization;

use crate::mapping::{ClusterRule, FinalRule, MappingTable, Position, VowelRule};
use crate::types::{OutOfScopeReason, SymbolKind};

pub const MAX_WORD_CHARS: usize = 64;

#[derive(Debug, Clone)]
pub(crate) struct Unit {
    pub base: char,
    pub marks: Vec<char>,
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

pub(crate) fn run_nfc(run: &[Unit]) -> String {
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

pub(crate) struct SyllableAnalysis<'t> {
    /// The consonant run as typed, NFC.
    pub run_text: String,
    pub run_folded: String,
    /// The vowel nucleus, NFC.
    pub nucleus: String,
    /// Rules for this run at this position, best first.
    pub run_rules: &'t [ClusterRule],
    /// Rules for this nucleus, best first.
    pub vowel_rules: &'t [VowelRule],
}

pub(crate) struct Analysis<'t> {
    pub syllables: Vec<SyllableAnalysis<'t>>,
    /// The run after the last vowel, folded. Empty when there is none.
    pub final_folded: String,
    pub final_rule: Option<&'t FinalRule>,
}

/// The spelling of Matthes. The vowel u is written oe there, so a plain u has no rule in the table.
pub(crate) fn analyze<'t>(table: &'t MappingTable, input: &str) -> Result<Analysis<'t>, OutOfScopeReason> {
    analyze_with(table, input, false)
}

/// The vowel nucleus that a plain `u` stands for: the spelling of the sign u in the table.
const SIGN_U_NUCLEUS: &str = "oe";

/// Validates a Latin word against the Mapping table. The first piece without a rule is named in the error.
/// With `typed_u` a plain `u` is read as the sign u (it takes the rules of `oe`), which is how a person types the vowel today.
/// The lexicon is read without it: Matthes never writes u, so a `u` in a dictionary reading is not a spelling to trust.
pub(crate) fn analyze_with<'t>(table: &'t MappingTable, input: &str, typed_u: bool) -> Result<Analysis<'t>, OutOfScopeReason> {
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

    let mut syllables = Vec::with_capacity(seg.nuclei.len());
    for (index, nucleus) in seg.nuclei.iter().enumerate() {
        let position = if index == 0 { Position::Initial } else { Position::Medial };
        let run_folded = fold_run(table, &seg.runs[index])?;
        let run_text = run_nfc(&seg.runs[index]);
        let run_rules = table
            .cluster_rules(position, &run_folded)
            .ok_or_else(|| OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Run, symbol: run_text.clone() })?;
        let vowel_key = if typed_u && nucleus == "u" { SIGN_U_NUCLEUS } else { nucleus.as_str() };
        let vowel_rules = table
            .vowel_rules(vowel_key)
            .ok_or_else(|| OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Vowel, symbol: nucleus.clone() })?;
        syllables.push(SyllableAnalysis { run_text, run_folded, nucleus: nucleus.clone(), run_rules, vowel_rules });
    }

    let last = seg.runs.last().expect("segment always returns at least one run");
    let final_folded = fold_run(table, last)?;
    let final_text = run_nfc(last);
    let final_rule = if final_folded.is_empty() {
        None
    } else {
        Some(table.final_rule(&final_folded).ok_or_else(|| OutOfScopeReason::UnmappedSymbol {
            kind: SymbolKind::Final,
            symbol: final_text.clone(),
        })?)
    };
    Ok(Analysis { syllables, final_folded, final_rule })
}
