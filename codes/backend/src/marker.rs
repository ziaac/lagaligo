//! The marker tier of a word on the manuscript page.
//!
//! This is the only place where a marker tier is decided. The frontend renders the tier it receives and never
//! computes or adjusts one. The rule (design section 3.3) takes the lowest of three things: the tier the Engine
//! gives to the word, the cap of the transcription status, and the cap of the legibility. A text that is a model
//! draft or was derived from an edition and not checked by a reader is never above `flagged`.

use lagaligo_engine::Tier;

use crate::manuscript::{Legibility, Status};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerReason {
    /// The marker equals the Engine tier, and no cap lowered it.
    Engine,
    /// The text is a model draft, so the marker is at most `flagged`.
    DraftText,
    /// The text was derived from an edition and not checked by a reader, so the marker is at most `flagged`.
    EditionAligned,
    /// The word is marked uncertain, or it is one fragment of a split word.
    UncertainWord,
    /// The word is unreadable and has no text.
    NotTranscribed,
}

impl MarkerReason {
    pub fn code(self) -> &'static str {
        match self {
            MarkerReason::Engine => "engine",
            MarkerReason::DraftText => "draft_text",
            MarkerReason::EditionAligned => "edition_aligned",
            MarkerReason::UncertainWord => "uncertain_word",
            MarkerReason::NotTranscribed => "not_transcribed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marker {
    pub tier: Tier,
    pub reason: MarkerReason,
}

/// Higher is better. `Proven` is above `Flagged`, and `Flagged` is above `OutOfScope`.
fn rank(tier: Tier) -> u8 {
    match tier {
        Tier::Proven => 2,
        Tier::Flagged => 1,
        Tier::OutOfScope => 0,
    }
}

fn lower(a: Tier, b: Tier) -> Tier {
    if rank(a) <= rank(b) { a } else { b }
}

/// The cap that a transcription status puts on every word of the page.
fn status_cap(status: Status) -> Tier {
    match status {
        Status::ModelDraft | Status::EditionAligned => Tier::Flagged,
        Status::ReaderReviewed => Tier::Proven,
    }
}

/// `engine` is the tier of the Engine for the decoded text. It is `None` for a word without text.
/// `is_split` is true for each fragment of a split word.
pub fn cap_tier(engine: Option<Tier>, status: Status, legibility: Legibility, is_split: bool) -> Marker {
    // Order of reasons, first match wins (design 3.3).
    if legibility == Legibility::Unreadable {
        return Marker { tier: Tier::OutOfScope, reason: MarkerReason::NotTranscribed };
    }
    let Some(engine) = engine else {
        // A word with text always has an Engine answer. Without one the marker says out of scope.
        return Marker { tier: Tier::OutOfScope, reason: MarkerReason::Engine };
    };
    if engine == Tier::OutOfScope {
        return Marker { tier: Tier::OutOfScope, reason: MarkerReason::Engine };
    }
    let uncertain = legibility == Legibility::Uncertain || is_split;
    let mut tier = lower(engine, status_cap(status));
    if uncertain {
        tier = lower(tier, Tier::Flagged);
    }
    let reason = if uncertain {
        MarkerReason::UncertainWord
    } else if tier == Tier::Flagged && status == Status::ModelDraft {
        MarkerReason::DraftText
    } else if tier == Tier::Flagged && status == Status::EditionAligned {
        MarkerReason::EditionAligned
    } else {
        MarkerReason::Engine
    };
    Marker { tier, reason }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIERS: [Tier; 3] = [Tier::Proven, Tier::Flagged, Tier::OutOfScope];
    const STATUSES: [Status; 3] = [Status::ModelDraft, Status::EditionAligned, Status::ReaderReviewed];
    const LEGIBILITIES: [Legibility; 3] = [Legibility::Clear, Legibility::Uncertain, Legibility::Unreadable];

    /// Every combination of inputs is checked, so this is a full proof and not a sample.
    #[test]
    fn every_combination_keeps_the_invariants() {
        let mut checked = 0;
        for engine in TIERS.map(Some).into_iter().chain([None]) {
            for status in STATUSES {
                for legibility in LEGIBILITIES {
                    for is_split in [false, true] {
                        let m = cap_tier(engine, status, legibility, is_split);
                        checked += 1;
                        let context = format!("{engine:?} {status:?} {legibility:?} split={is_split} -> {m:?}");
                        if let Some(engine) = engine {
                            assert!(rank(m.tier) <= rank(engine), "marker above the Engine tier: {context}");
                        }
                        if matches!(status, Status::ModelDraft | Status::EditionAligned) {
                            assert_ne!(m.tier, Tier::Proven, "proven for an unchecked text: {context}");
                        }
                        if legibility == Legibility::Uncertain || is_split {
                            assert_ne!(m.tier, Tier::Proven, "uncertain or split above flagged: {context}");
                        }
                        if legibility == Legibility::Unreadable {
                            assert_eq!(m, Marker { tier: Tier::OutOfScope, reason: MarkerReason::NotTranscribed }, "{context}");
                        }
                        if engine == Some(Tier::OutOfScope) && legibility != Legibility::Unreadable {
                            assert_eq!(m, Marker { tier: Tier::OutOfScope, reason: MarkerReason::Engine }, "{context}");
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 4 * 3 * 3 * 2);
    }

    #[test]
    fn the_reason_follows_the_table_of_the_design() {
        // Edition text, clear word, Engine proven: capped to flagged, reason edition_aligned.
        let m = cap_tier(Some(Tier::Proven), Status::EditionAligned, Legibility::Clear, false);
        assert_eq!(m, Marker { tier: Tier::Flagged, reason: MarkerReason::EditionAligned });
        // The Engine says flagged and the cap is flagged too: the reason is still the status.
        let m = cap_tier(Some(Tier::Flagged), Status::EditionAligned, Legibility::Clear, false);
        assert_eq!(m, Marker { tier: Tier::Flagged, reason: MarkerReason::EditionAligned });
        let m = cap_tier(Some(Tier::Proven), Status::ModelDraft, Legibility::Clear, false);
        assert_eq!(m, Marker { tier: Tier::Flagged, reason: MarkerReason::DraftText });
        // A split fragment is uncertain whatever the legibility field says.
        let m = cap_tier(Some(Tier::Proven), Status::EditionAligned, Legibility::Clear, true);
        assert_eq!(m, Marker { tier: Tier::Flagged, reason: MarkerReason::UncertainWord });
        let m = cap_tier(Some(Tier::Flagged), Status::EditionAligned, Legibility::Uncertain, false);
        assert_eq!(m, Marker { tier: Tier::Flagged, reason: MarkerReason::UncertainWord });
        // A reviewed page has no status cap: the marker equals the Engine tier.
        let m = cap_tier(Some(Tier::Proven), Status::ReaderReviewed, Legibility::Clear, false);
        assert_eq!(m, Marker { tier: Tier::Proven, reason: MarkerReason::Engine });
        let m = cap_tier(Some(Tier::Flagged), Status::ReaderReviewed, Legibility::Clear, false);
        assert_eq!(m, Marker { tier: Tier::Flagged, reason: MarkerReason::Engine });
        // Unreadable has the highest priority, and out of scope from the Engine comes next.
        let m = cap_tier(None, Status::EditionAligned, Legibility::Unreadable, false);
        assert_eq!(m, Marker { tier: Tier::OutOfScope, reason: MarkerReason::NotTranscribed });
        let m = cap_tier(Some(Tier::OutOfScope), Status::EditionAligned, Legibility::Uncertain, true);
        assert_eq!(m, Marker { tier: Tier::OutOfScope, reason: MarkerReason::Engine });
    }

    #[test]
    fn reason_codes_are_the_names_of_the_design() {
        let codes: Vec<_> = [
            MarkerReason::Engine,
            MarkerReason::DraftText,
            MarkerReason::EditionAligned,
            MarkerReason::UncertainWord,
            MarkerReason::NotTranscribed,
        ]
        .map(MarkerReason::code)
        .to_vec();
        assert_eq!(codes, ["engine", "draft_text", "edition_aligned", "uncertain_word", "not_transcribed"]);
    }
}
