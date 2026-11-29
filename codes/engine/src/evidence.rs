//! Lexicon evidence, passed to the engine as plain data. The engine never reads a database.
//!
//! Evidence is always `flagged`. The type has no field for a tier and no way to raise one: `EvidenceRef::tier`
//! returns `Flagged` and nothing else. The Lexicon was read by models and has not been audited by a person, and
//! agreement between models is not accuracy.

use crate::types::{OutOfScopeReason, Tier};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatinConfidence {
    High,
    Low,
}

impl LatinConfidence {
    pub fn parse(text: &str) -> Option<LatinConfidence> {
        match text {
            "high" => Some(LatinConfidence::High),
            "low" => Some(LatinConfidence::Low),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LontaraStatus {
    Agree,
    Resolved,
    ResolvedByLatin,
    OneModel,
    Unresolved,
    /// The Lontara of the reading was not read. The reading is evidence only through its Latin spelling.
    Missing,
}

impl LontaraStatus {
    pub fn parse(text: &str) -> Option<LontaraStatus> {
        match text {
            "agree" => Some(LontaraStatus::Agree),
            "resolved" => Some(LontaraStatus::Resolved),
            "resolved_by_latin" => Some(LontaraStatus::ResolvedByLatin),
            "one_model" => Some(LontaraStatus::OneModel),
            "unresolved" => Some(LontaraStatus::Unresolved),
            "missing" => Some(LontaraStatus::Missing),
            _ => None,
        }
    }
}

/// How much weight one lexicon reading gives, from the way it was obtained. A fixed ranking aid, not a probability
/// and not a measure of accuracy. The values are a documented decision and can be changed in this one table.
pub fn evidence_weight(status: LontaraStatus, confidence: LatinConfidence) -> u32 {
    use LatinConfidence::{High, Low};
    use LontaraStatus::{Agree, Missing, OneModel, Resolved, ResolvedByLatin, Unresolved};
    match (status, confidence) {
        (Missing, High) => 1,
        (Missing, Low) => 1,
        (Agree, High) => 4,
        (Agree, Low) => 2,
        (Resolved, High) => 3,
        (Resolved, Low) => 2,
        (ResolvedByLatin, High) => 2,
        (ResolvedByLatin, Low) => 1,
        (OneModel, High) => 1,
        (OneModel, Low) => 1,
        (Unresolved, High) => 1,
        (Unresolved, Low) => 1,
    }
}

/// One reading of the lexicon whose Lontara equals the word being read. Display data (headword, page, gloss)
/// stays with the caller and is joined by `entry_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceReading {
    pub entry_id: String,
    pub ordinal: u32,
    /// The Latin spelling of the reading, as stored. The engine normalizes it before comparing.
    pub latin: String,
    pub latin_confidence: LatinConfidence,
    pub lontara_status: LontaraStatus,
}

/// A reading that supports a candidate. The tier is not a field: it is always `Flagged`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRef {
    pub entry_id: String,
    pub ordinal: u32,
    pub weight: u32,
}

impl EvidenceRef {
    pub const NOTE: &'static str = "The lexicon was read by models and has not been audited by a person.";

    pub fn tier(&self) -> Tier {
        Tier::Flagged
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    /// The normalized reading has a piece without a rule, so it cannot be compared.
    OutOfScope(OutOfScopeReason),
    /// The normalized reading is not a reading of this Lontara according to the Mapping table.
    NotAReading,
}

/// Evidence that was given but not used. It is named and counted, never dropped silently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedEvidence {
    pub entry_id: String,
    pub ordinal: u32,
    pub latin: String,
    pub reason: SkipReason,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weight_table_is_fixed_and_ordered() {
        use LatinConfidence::{High, Low};
        use LontaraStatus::*;
        let all = [Agree, Resolved, ResolvedByLatin, OneModel, Unresolved, Missing];
        // agree is worth most, and a low Latin confidence never weighs more than a high one
        for status in all {
            assert!(evidence_weight(status, Low) <= evidence_weight(status, High), "{status:?}");
            assert!(evidence_weight(status, Low) >= 1, "every reading counts at least 1");
        }
        assert_eq!(evidence_weight(Agree, High), 4);
        assert!(evidence_weight(Agree, High) > evidence_weight(Resolved, High));
        assert!(evidence_weight(Resolved, High) > evidence_weight(ResolvedByLatin, High));
        assert!(evidence_weight(ResolvedByLatin, High) > evidence_weight(OneModel, High));
    }

    #[test]
    fn statuses_parse_and_unknown_ones_are_rejected() {
        assert_eq!(LontaraStatus::parse("resolved_by_latin"), Some(LontaraStatus::ResolvedByLatin));
        assert_eq!(LontaraStatus::parse("missing"), Some(LontaraStatus::Missing));
        assert_eq!(LontaraStatus::parse("invented"), None);
        assert_eq!(LatinConfidence::parse("high"), Some(LatinConfidence::High));
        assert_eq!(LatinConfidence::parse("medium"), None);
    }

    #[test]
    fn evidence_is_always_flagged() {
        let reference = EvidenceRef { entry_id: "kb_0002_L_001".into(), ordinal: 0, weight: 4 };
        assert_eq!(reference.tier(), Tier::Flagged);
    }
}
