//! Pure orthography engine. No I/O, no network, no database, no clock, no randomness.
//! The same input gives the same output. Readings are decided by this code and its tests, never by a model.
//!
//! Latin to Lontara (`encode`), Lontara to ranked Latin candidates (`decode`), the normalized spelling of a
//! reading (`canonical_latin`), and the honesty tier of every result.

pub mod canonical;
pub mod csvparse;
pub mod decode;
pub mod encode;
pub mod evidence;
pub mod gloss_search;
pub mod letters;
pub mod lexicon;
pub mod lontara;
pub mod lookup;
pub mod mapping;
pub mod modern;
mod segment;
pub mod types;

pub use canonical::{canonical_latin, canonical_latin_with};
pub use decode::{
    Candidate, DEFAULT_MAX_CANDIDATES, DecodeOptions, DecodeResult, MAX_READINGS, Reencode, decode, decode_text,
    decode_with, decode_word, reproduces,
};
pub use encode::{MAX_WORD_CHARS, encode, encode_all, encode_with};
pub use evidence::{
    EvidenceReading, EvidenceRef, LatinConfidence, LontaraStatus, SkipReason, SkippedEvidence, evidence_weight,
};
pub use gloss_search::{GlossHits, GlossIndex, GlossMatch, MIN_PARTIAL_CHARS, group_by_spelling, prefer_exact, words_of};
pub use lexicon::{DerivedReading, MAX_OUTCOMES, derive_reading};
pub use lontara::{LontaraSyllable, MAX_SYLLABLES, parse_word, split_words};
pub use mapping::{MappingTable, Position, RuleStatus};
pub use modern::{Modern, ModernError, ModernRule, ModernStep, ModernTable, loose_key, to_modern};
pub use lookup::{
    AffixError, AffixKind, AffixRule, AffixSettings, AffixTable, Find, Found, MatchLevel, Piece, Proposal, ReadingKeys, Split,
    SplitsStatus, WordKeys, WordLookup, find_word, lookup_keys, lookup_word, propose_splits, reading_keys, vowel_groups, word_keys,
};
pub use types::{
    Alternative, AlternativeSource, EncodeResult, Omitted, OmittedKind, OutOfScopeReason, SymbolKind, SyllableOut, Tier,
};

/// Version of the engine crate, as built.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_not_empty() {
        assert!(!version().is_empty());
    }
}
