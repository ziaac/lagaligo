//! Finding lexicon entries by the meaning of a word in the language of the person (Indonesian or English). Pure: the
//! engine gets the glosses as plain data and answers which entries match.
//!
//! A word matches a gloss as a whole word, never as a piece of a word: "makan" matches "memberi makan" and does not match
//! "makanan". Only when no entry matches as a whole word, the entries whose gloss has the word inside a longer word are
//! returned, and the answer says it is a partial match. The glosses are machine translations of the Dutch headword, so a
//! match is a match of words, not a translation. Everything found here is flagged.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use unicode_normalization::UnicodeNormalization;

use crate::decode::{Candidate, Reencode};
use crate::evidence::{EvidenceReading, EvidenceRef, evidence_weight};
use crate::types::Tier;

/// A word shorter than this is never matched as a piece of a longer word.
pub const MIN_PARTIAL_CHARS: usize = 3;

/// Lower case with the marks removed, so that "Café" and "cafe" are the same word.
fn fold(text: &str) -> String {
    text.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).collect::<String>().to_lowercase()
}

/// The words of a text: folded, cut at every character that is not a letter or a digit.
pub fn words_of(text: &str) -> Vec<String> {
    fold(text).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlossMatch {
    /// The word is a whole word of the gloss.
    Whole,
    /// No gloss has the word as a whole word. These glosses have it inside a longer word.
    Partial,
    /// Nothing matches.
    None,
}

impl GlossMatch {
    pub fn code(self) -> &'static str {
        match self {
            GlossMatch::Whole => "whole",
            GlossMatch::Partial => "partial",
            GlossMatch::None => "none",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossHits {
    pub kind: GlossMatch,
    /// The ids of the matching entries, in ascending order, each once.
    pub entries: Vec<usize>,
}

/// The words of the glosses of one language, each with the entries that have it.
#[derive(Debug, Default)]
pub struct GlossIndex {
    words: BTreeMap<String, BTreeSet<usize>>,
}

impl GlossIndex {
    /// `glosses` pairs an entry id with its gloss in one language. An entry without a gloss is simply not given.
    pub fn build<'a>(glosses: impl IntoIterator<Item = (usize, &'a str)>) -> GlossIndex {
        let mut words: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for (entry, gloss) in glosses {
            for word in words_of(gloss) {
                words.entry(word).or_default().insert(entry);
            }
        }
        GlossIndex { words }
    }

    /// The entries for one word of the person. The whole word first, a piece of a longer word only when there is none.
    pub fn find(&self, word: &str) -> GlossHits {
        let word = fold(word.trim());
        if word.is_empty() {
            return GlossHits { kind: GlossMatch::None, entries: Vec::new() };
        }
        if let Some(entries) = self.words.get(&word) {
            return GlossHits { kind: GlossMatch::Whole, entries: entries.iter().copied().collect() };
        }
        if word.chars().count() >= MIN_PARTIAL_CHARS {
            let partial: BTreeSet<usize> =
                self.words.iter().filter(|(token, _)| token.contains(word.as_str())).flat_map(|(_, entries)| entries.iter().copied()).collect();
            if !partial.is_empty() {
                return GlossHits { kind: GlossMatch::Partial, entries: partial.into_iter().collect() };
            }
        }
        GlossHits { kind: GlossMatch::None, entries: Vec::new() }
    }
}

/// Readings that share one spelling, as candidates (the shape of a candidate of `decode`): the spelling is the key, the
/// evidence is every reading with that key, and the strength is the sum over distinct entries of the best weight of the
/// entry. Strongest first, then by spelling. A reading with no normalized spelling is grouped by its own spelling, so
/// none is dropped. The one place that groups readings, for the Latin lookup and for the search by meaning.
pub fn group_by_spelling(readings: &[(&EvidenceReading, String)]) -> Vec<Candidate> {
    let mut groups: BTreeMap<&str, Vec<&EvidenceReading>> = BTreeMap::new();
    for (reading, key) in readings {
        groups.entry(key.as_str()).or_default().push(reading);
    }
    let mut candidates: Vec<Candidate> = groups
        .into_iter()
        .map(|(latin, group)| {
            let mut best: HashMap<&str, u32> = HashMap::new();
            for r in &group {
                let w = evidence_weight(r.lontara_status, r.latin_confidence);
                let slot = best.entry(r.entry_id.as_str()).or_insert(0);
                *slot = (*slot).max(w);
            }
            Candidate {
                latin: latin.to_string(),
                // The spelling of a dictionary reading is a fact of the lexicon. It is flagged like all lexicon evidence.
                tier: Tier::Flagged,
                inserted_codas: 0,
                reencode: Reencode::Exact,
                omitted: Vec::new(),
                evidence: group
                    .iter()
                    .map(|r| EvidenceRef { entry_id: r.entry_id.clone(), ordinal: r.ordinal, weight: evidence_weight(r.lontara_status, r.latin_confidence) })
                    .collect(),
                evidence_strength: best.values().sum(),
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.evidence_strength.cmp(&a.evidence_strength).then(a.latin.cmp(&b.latin)));
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::{LatinConfidence, LontaraStatus};

    fn index(glosses: &[&str]) -> GlossIndex {
        GlossIndex::build(glosses.iter().enumerate().map(|(i, g)| (i, *g)))
    }

    #[test]
    fn a_word_matches_as_a_whole_word_and_not_as_a_piece() {
        let i = index(&["makanan", "memberi makan", "mau, ingin"]);
        assert_eq!(i.find("makan"), GlossHits { kind: GlossMatch::Whole, entries: vec![1] });
        assert_eq!(i.find("mau"), GlossHits { kind: GlossMatch::Whole, entries: vec![2] });
    }

    #[test]
    fn a_piece_of_a_longer_word_matches_only_when_no_whole_word_does() {
        let i = index(&["makanan", "minuman"]);
        assert_eq!(i.find("makan"), GlossHits { kind: GlossMatch::Partial, entries: vec![0] });
        let both = index(&["makanan", "makan"]);
        assert_eq!(both.find("makan"), GlossHits { kind: GlossMatch::Whole, entries: vec![1] });
    }

    #[test]
    fn english_works_the_same_way() {
        let i = index(&["eating", "to eat", "food"]);
        assert_eq!(i.find("eat").kind, GlossMatch::Whole);
        assert_eq!(i.find("eat").entries, vec![1]);
        assert_eq!(index(&["eating"]).find("eat").kind, GlossMatch::Partial);
    }

    #[test]
    fn nothing_matches_an_unknown_word_a_short_piece_or_an_empty_word() {
        let i = index(&["makanan"]);
        assert_eq!(i.find("zzz").kind, GlossMatch::None);
        assert_eq!(i.find("ma").kind, GlossMatch::None, "two letters are never a piece of a word");
        assert_eq!(i.find("  ").kind, GlossMatch::None);
        assert_eq!(i.find("zzz").entries, Vec::<usize>::new());
    }

    #[test]
    fn case_marks_and_punctuation_do_not_matter() {
        let i = index(&["Caf\u{e9}, Jari-jari (kecil)"]);
        assert_eq!(i.find("CAFE").kind, GlossMatch::Whole);
        assert_eq!(i.find("jari").kind, GlossMatch::Whole);
        assert_eq!(i.find("kecil").kind, GlossMatch::Whole);
    }

    #[test]
    fn an_entry_is_listed_once_and_in_order() {
        let i = index(&["makan makan", "makan"]);
        assert_eq!(i.find("makan").entries, vec![0, 1]);
    }

    fn reading(entry: &str, ordinal: u32, status: LontaraStatus) -> EvidenceReading {
        EvidenceReading { entry_id: entry.into(), ordinal, latin: "x".into(), latin_confidence: LatinConfidence::High, lontara_status: status }
    }

    #[test]
    fn readings_group_by_spelling_and_the_strongest_group_comes_first() {
        let a1 = reading("e1", 0, LontaraStatus::Agree);
        let a2 = reading("e2", 0, LontaraStatus::Agree);
        let b1 = reading("e1", 1, LontaraStatus::Unresolved);
        let c1 = reading("e3", 0, LontaraStatus::Resolved);
        let groups = group_by_spelling(&[(&a1, "bbb".into()), (&a2, "bbb".into()), (&b1, "aaa".into()), (&c1, "ccc".into())]);
        let order: Vec<(&str, u32)> = groups.iter().map(|c| (c.latin.as_str(), c.evidence_strength)).collect();
        assert_eq!(order, vec![("bbb", 8), ("ccc", 3), ("aaa", 1)]);
        assert!(groups.iter().all(|c| c.tier == Tier::Flagged));
        assert_eq!(groups[0].evidence.len(), 2);
    }

    #[test]
    fn two_readings_of_one_entry_count_once_in_the_strength() {
        let r1 = reading("e1", 0, LontaraStatus::Agree);
        let r2 = reading("e1", 1, LontaraStatus::Resolved);
        let groups = group_by_spelling(&[(&r1, "k".into()), (&r2, "k".into())]);
        assert_eq!(groups[0].evidence_strength, 4);
        assert_eq!(groups[0].evidence.len(), 2);
    }
}
