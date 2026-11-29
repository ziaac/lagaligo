//! Columns that the engine derives for a lexicon reading. Import, runtime and measurements all call this one
//! function, so the stored columns and the live behaviour cannot drift apart.

use crate::canonical::canonical_latin_with;
use crate::encode::{encode_all, encode_with};
use crate::mapping::MappingTable;

/// The most Lontara outcomes stored for one reading. A reading with more is stored with its best outcome only,
/// and the note says so. The engine does not truncate silently.
pub const MAX_OUTCOMES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedReading {
    /// The normalized Latin spelling. None when a piece of the reading has no rule.
    pub latin_norm: Option<String>,
    /// The Lontara that `encode` gives for the normalized spelling (the best-supported outcome).
    pub lontara_engine: Option<String>,
    /// Every Lontara that the table gives for the normalized spelling, sorted. Empty when out of scope.
    pub outcomes: Vec<String>,
    /// `ok`, `out_of_scope:<code>` or `too_many_outcomes`. It says why a column is empty.
    pub note: String,
    /// Whether the stored Lontara equals the best outcome. None when either side is missing.
    pub engine_matches_stored: Option<bool>,
    /// Whether the stored Lontara is one of the outcomes. None when it cannot be told.
    pub stored_among_outcomes: Option<bool>,
}

pub fn derive_reading(table: &MappingTable, latin: &str, stored_lontara: Option<&str>) -> DerivedReading {
    let norm = match canonical_latin_with(table, latin) {
        Ok(norm) => norm,
        Err(reason) => {
            return DerivedReading {
                latin_norm: None,
                lontara_engine: None,
                outcomes: Vec::new(),
                note: format!("out_of_scope:{}", reason.code()),
                engine_matches_stored: None,
                stored_among_outcomes: None,
            };
        }
    };
    let top = encode_with(table, &norm).lontara;
    let engine_matches_stored = match (stored_lontara, top.as_deref()) {
        (Some(stored), Some(top)) => Some(stored == top),
        _ => None,
    };
    let (outcomes, note, stored_among_outcomes) = match encode_all(table, &norm, MAX_OUTCOMES) {
        Some(all) => {
            let among = stored_lontara.map(|s| all.iter().any(|o| o == s));
            (all, "ok".to_string(), among)
        }
        None => (top.iter().cloned().collect(), "too_many_outcomes".to_string(), None),
    };
    DerivedReading {
        latin_norm: Some(norm),
        lontara_engine: top,
        outcomes,
        note,
        engine_matches_stored,
        stored_among_outcomes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_gets_its_normalized_form_best_outcome_and_all_outcomes() {
        let table = MappingTable::embedded();
        // lêñroñg with its stored Lontara
        let d = derive_reading(table, "l\u{ea}\u{f1}ro\u{f1}g", Some("\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"));
        assert_eq!(d.latin_norm.as_deref(), Some("l\u{ea}nr\u{f4}ng"));
        assert_eq!(d.lontara_engine.as_deref(), Some("\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"));
        assert!(d.outcomes.contains(&"\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}".to_string()));
        assert_eq!(d.note, "ok");
        assert_eq!(d.engine_matches_stored, Some(true));
        assert_eq!(d.stored_among_outcomes, Some(true));
    }

    #[test]
    fn a_stored_lontara_that_is_only_an_alternative_is_marked_so() {
        let table = MappingTable::embedded();
        // gâm̃på is stored as GA, PA + ae; the best outcome has MPA
        let d = derive_reading(table, "g\u{e2}m\u{303}p\u{e5}", Some("\u{1a01}\u{1a04}\u{1a1b}"));
        assert_eq!(d.engine_matches_stored, Some(false));
        assert_eq!(d.stored_among_outcomes, Some(true));
    }

    #[test]
    fn a_reading_without_a_rule_is_kept_with_its_reason() {
        let d = derive_reading(MappingTable::embedded(), "fa", Some("\u{1a00}"));
        assert_eq!(d.latin_norm, None);
        assert_eq!(d.lontara_engine, None);
        assert!(d.outcomes.is_empty());
        assert_eq!(d.note, "out_of_scope:unmapped_symbol");
        assert_eq!(d.engine_matches_stored, None);
        assert_eq!(d.stored_among_outcomes, None);
    }

    #[test]
    fn a_missing_stored_lontara_leaves_the_comparison_empty() {
        let d = derive_reading(MappingTable::embedded(), "ka", None);
        assert!(d.latin_norm.is_some());
        assert_eq!(d.engine_matches_stored, None);
        assert_eq!(d.stored_among_outcomes, None);
    }

    #[test]
    fn the_outcomes_of_a_long_reading_are_limited_and_the_note_says_so() {
        // many variable runs and vowels give more than 256 outcomes
        let word = "g\u{e2}m\u{303}p\u{e5}".repeat(4);
        let d = derive_reading(MappingTable::embedded(), &word, None);
        if d.latin_norm.is_some() {
            assert_eq!(d.note, "too_many_outcomes");
            assert_eq!(d.outcomes.len(), 1);
        }
    }
}
