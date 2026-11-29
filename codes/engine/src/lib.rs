//! Pure orthography engine. No I/O, no network, no database, no clock, no randomness.
//! The same input gives the same output. Readings are decided by this code and its tests, never by a model.
//!
//! Done so far (orthography-engine spec): the letter table, the embedded Matthes mapping table, and
//! Latin to Lontara. Lontara to ranked candidates comes in a later task.

pub mod csvparse;
pub mod encode;
pub mod letters;
pub mod mapping;
pub mod types;

pub use encode::{MAX_WORD_CHARS, encode, encode_with};
pub use mapping::{MappingTable, Position, RuleStatus};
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
