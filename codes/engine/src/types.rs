//! Result types. The honesty tier is part of every result.

use crate::mapping::RuleStatus;

/// What the method can say about a result.
/// `Proven`: every mapping row used is proven. `Flagged`: at least one row is derived from data and not reviewed by a
/// Lontara reader, or depends on an unconfirmed sign. `OutOfScope`: the method cannot say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Proven,
    Flagged,
    OutOfScope,
}

impl Tier {
    pub fn code(self) -> &'static str {
        match self {
            Tier::Proven => "proven",
            Tier::Flagged => "flagged",
            Tier::OutOfScope => "out_of_scope",
        }
    }

    /// The tier of a result that uses rows with these statuses. An empty list gives `Flagged`, never `Proven`.
    pub fn from_statuses<I: IntoIterator<Item = RuleStatus>>(statuses: I) -> Tier {
        let mut any = false;
        for status in statuses {
            any = true;
            if status == RuleStatus::Flagged {
                return Tier::Flagged;
            }
        }
        if any { Tier::Proven } else { Tier::Flagged }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    /// A combining mark on a consonant letter that the table does not fold.
    Mark,
    /// A consonant run before a vowel that has no rule at its position.
    Run,
    /// A vowel nucleus with no rule.
    Vowel,
    /// A consonant run after the last vowel that has no rule (no final consonant without support in the data).
    Final,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutOfScopeReason {
    EmptyInput,
    TooLong { max: usize, found: usize },
    /// A character that is not a Latin letter (hyphen, space, digit, dot and others).
    NonLetter(char),
    /// A piece of the word that the Mapping table has no rule for. It is named, never guessed.
    UnmappedSymbol { kind: SymbolKind, symbol: String },
    NoVowel,
    /// A letter and vowel pair that letters.csv has no row for. This is a data defect and is reported, not hidden.
    MissingLetterData { key: String },
    /// A character that is not a Lontara letter or a vowel sign (a Latin letter, a mark, a space).
    NonLontara(char),
    /// A vowel sign without a letter before it, or a second sign after a letter.
    MalformedSyllable { text: String },
    /// More syllables than the engine reads in one word. Word segmentation is not attempted.
    NoSegmentation { syllables: usize, max: usize },
    /// More possible readings than the engine will rank. It does not sample.
    TooManyReadings { count: u64, max: u64 },
    /// The Mapping table has no rule for this Lontara letter at this position (for example a word-initial
    /// prenasalized letter, which the data never shows).
    NoReadingForLetter { letter: String, position: &'static str },
}

impl OutOfScopeReason {
    pub fn code(&self) -> &'static str {
        match self {
            OutOfScopeReason::EmptyInput => "empty_input",
            OutOfScopeReason::TooLong { .. } => "too_long",
            OutOfScopeReason::NonLetter(_) => "non_letter",
            OutOfScopeReason::UnmappedSymbol { kind: SymbolKind::Final, .. } => "unmapped_final",
            OutOfScopeReason::UnmappedSymbol { .. } => "unmapped_symbol",
            OutOfScopeReason::NoVowel => "no_vowel",
            OutOfScopeReason::MissingLetterData { .. } => "missing_letter_data",
            OutOfScopeReason::NonLontara(_) => "non_lontara",
            OutOfScopeReason::MalformedSyllable { .. } => "malformed_syllable",
            OutOfScopeReason::NoSegmentation { .. } => "no_segmentation",
            OutOfScopeReason::TooManyReadings { .. } => "too_many_readings",
            OutOfScopeReason::NoReadingForLetter { .. } => "no_reading_for_letter",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OmittedKind {
    /// Final consonant after the last vowel. Lontara does not write it.
    Final,
    /// The coda equals the next onset. Lontara writes the consonant once.
    Geminate,
    /// A nasal before a consonant (m, n, ng, nj), not written.
    Nasal,
    Other,
}

/// Something Latin writes and Lontara does not. It is listed so the user can see what Lontara leaves out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Omitted {
    pub kind: OmittedKind,
    pub text: String,
    /// Index of the syllable the coda stands before. None for a final consonant.
    pub before_syllable: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SyllableOut {
    pub index: usize,
    /// The consonant run as typed, NFC.
    pub run: String,
    /// The vowel nucleus as typed, NFC.
    pub nucleus: String,
    pub letter: String,
    pub sign: String,
    pub lontara: String,
    pub run_rule: String,
    pub vowel_rule: String,
    /// More than one Lontara outcome was seen in the data for this run or this vowel.
    pub run_variable: bool,
    pub vowel_variable: bool,
    /// Status of the letters.csv syllable row (letter plus sign) that gave the Lontara.
    pub letter_tier: Tier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlternativeSource {
    Run,
    Vowel,
}

/// Another outcome that the data shows for one choice, with its support. Other choices stay as in the result.
#[derive(Debug, Clone, PartialEq)]
pub struct Alternative {
    pub syllable: usize,
    pub source: AlternativeSource,
    pub rule_id: String,
    pub lontara: String,
    pub support: u32,
    pub total: u32,
    pub share: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EncodeResult {
    pub input: String,
    pub tier: Tier,
    pub lontara: Option<String>,
    pub syllables: Vec<SyllableOut>,
    pub omitted: Vec<Omitted>,
    pub alternatives: Vec<Alternative>,
    pub reason: Option<OutOfScopeReason>,
}

impl EncodeResult {
    pub(crate) fn out_of_scope(input: &str, reason: OutOfScopeReason) -> EncodeResult {
        EncodeResult {
            input: input.to_string(),
            tier: Tier::OutOfScope,
            lontara: None,
            syllables: Vec::new(),
            omitted: Vec::new(),
            alternatives: Vec::new(),
            reason: Some(reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_is_flagged_if_any_row_is_flagged() {
        assert_eq!(Tier::from_statuses([RuleStatus::Proven, RuleStatus::Flagged]), Tier::Flagged);
        assert_eq!(Tier::from_statuses([RuleStatus::Proven, RuleStatus::Proven]), Tier::Proven);
    }

    #[test]
    fn no_rows_never_gives_proven() {
        assert_eq!(Tier::from_statuses(std::iter::empty()), Tier::Flagged);
    }
}
