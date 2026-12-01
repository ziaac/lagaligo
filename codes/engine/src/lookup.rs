//! Finding the lexicon entries of a Latin word that a person typed, and the prefix, suffix and clitic finder in its Latin
//! form (learning-path, Requirements 5 and 1). Pure: the engine takes the lexicon as a function `find`, like `decode_text`
//! takes the evidence of a word. Everything found here is flagged. A split is offered only when its stem has evidence.
//!
//! Matching goes in four steps, and the first step that finds something wins:
//! 1. `Matthes`: the typed spelling equals the spelling of the dictionary as it stands (case ignored);
//! 2. `MatthesFolded`: both are written in the normalized form of the engine (marks folded);
//! 3. `Modern`: the typed spelling equals the modern spelling of the dictionary reading (the approved table), q ignored;
//! 4. `ModernLoose`: the same, with marks and the difference between e and é ignored.
use std::collections::HashMap;
use std::sync::OnceLock;

use unicode_normalization::UnicodeNormalization;

use crate::canonical::canonical_latin;
use crate::csvparse;
use crate::evidence::{EvidenceReading, evidence_weight};
use crate::modern::{loose_key, to_modern};

const EMBEDDED: &str = include_str!("../data/affix_map.csv");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MatchLevel {
    Matthes,
    MatthesFolded,
    Modern,
    ModernLoose,
}

impl MatchLevel {
    pub const ALL: [MatchLevel; 4] = [MatchLevel::Matthes, MatchLevel::MatthesFolded, MatchLevel::Modern, MatchLevel::ModernLoose];

    pub fn code(self) -> &'static str {
        match self {
            MatchLevel::Matthes => "matthes",
            MatchLevel::MatthesFolded => "matthes_folded",
            MatchLevel::Modern => "modern",
            MatchLevel::ModernLoose => "modern_loose",
        }
    }
}

fn nfc_lower(text: &str) -> String {
    text.nfc().collect::<String>().to_lowercase()
}

/// The four keys of a dictionary reading, one per level. A key is None when the reading has no such form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingKeys {
    pub exact: String,
    pub norm: Option<String>,
    pub modern: Option<String>,
    pub loose: Option<String>,
}

pub fn reading_keys(latin_raw: &str) -> ReadingKeys {
    let norm = canonical_latin(latin_raw).ok();
    let modern = norm.as_deref().and_then(|n| to_modern(n).ok()).map(|m| m.text);
    let loose = modern.as_deref().map(loose_key);
    ReadingKeys { exact: nfc_lower(latin_raw), norm, modern, loose }
}

/// The keys of a typed word, one per level, in the same form as `ReadingKeys`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordKeys {
    pub matthes: String,
    pub folded: Option<String>,
    pub modern: String,
    pub loose: String,
}

pub fn word_keys(word: &str) -> WordKeys {
    let lower = nfc_lower(word);
    WordKeys {
        folded: canonical_latin(&lower).ok(),
        modern: lower.chars().filter(|&c| c != 'q').collect(),
        loose: loose_key(&lower),
        matthes: lower,
    }
}

impl WordKeys {
    /// The key to look up at a level. None when the typed word has no such form.
    pub fn at(&self, level: MatchLevel) -> Option<&str> {
        match level {
            MatchLevel::Matthes => Some(&self.matthes),
            MatchLevel::MatthesFolded => self.folded.as_deref(),
            MatchLevel::Modern => Some(&self.modern),
            MatchLevel::ModernLoose => Some(&self.loose),
        }
    }
}

/// What a lookup of one word found: the level that matched and the dictionary readings of that level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub level: MatchLevel,
    pub readings: Vec<EvidenceReading>,
}

impl Found {
    /// The best weight of a reading, as the evidence weight table gives it.
    pub fn best_weight(&self) -> u32 {
        self.readings.iter().map(|r| evidence_weight(r.lontara_status, r.latin_confidence)).max().unwrap_or(0)
    }

    /// Sum, over distinct entries, of the best weight of each (as the strength of a candidate).
    pub fn strength(&self) -> u32 {
        let mut best: HashMap<&str, u32> = HashMap::new();
        for r in &self.readings {
            let w = evidence_weight(r.lontara_status, r.latin_confidence);
            let slot = best.entry(r.entry_id.as_str()).or_insert(0);
            *slot = (*slot).max(w);
        }
        best.values().sum()
    }
}

pub type Find<'a> = &'a dyn Fn(MatchLevel, &str) -> Vec<EvidenceReading>;

/// The first level that finds something. The dictionary as it stands comes before the modern spelling.
pub fn find_word(word: &str, find: Find<'_>) -> Option<Found> {
    let keys = word_keys(word);
    for level in MatchLevel::ALL {
        let Some(key) = keys.at(level) else { continue };
        if key.is_empty() {
            continue;
        }
        let readings = find(level, key);
        if !readings.is_empty() {
            return Some(Found { level, readings });
        }
    }
    None
}

// ---------------------------------------------------------------- the affix table

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AffixKind {
    Prefix,
    Suffix,
    Clitic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffixRule {
    pub rule_id: String,
    pub kind: AffixKind,
    /// The Latin form in the loose spelling (no marks, no q, e for é).
    pub latin: String,
    /// The Lontara form (a draft, used by the Lontara finder).
    pub lontara: String,
    pub meaning_en: String,
    pub meaning_id: String,
    pub source: String,
    pub status: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffixSettings {
    pub max_prefixes: usize,
    pub max_tails: usize,
    pub max_stems: usize,
    pub short_stem_min_weight: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AffixError {
    BadTable(String),
}

impl std::fmt::Display for AffixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let AffixError::BadTable(m) = self;
        write!(f, "affix table: {m}")
    }
}
impl std::error::Error for AffixError {}

#[derive(Debug)]
pub struct AffixTable {
    pub rules: Vec<AffixRule>,
    pub settings: AffixSettings,
}

impl AffixTable {
    pub fn embedded() -> &'static AffixTable {
        static TABLE: OnceLock<AffixTable> = OnceLock::new();
        TABLE.get_or_init(|| AffixTable::from_csv(EMBEDDED).expect("the embedded affix table is valid"))
    }

    pub fn embedded_source() -> &'static str {
        EMBEDDED
    }

    pub fn from_csv(text: &str) -> Result<AffixTable, AffixError> {
        let rows = csvparse::parse(text).map_err(|e| AffixError::BadTable(e.to_string()))?;
        let mut rows = rows.into_iter();
        let header = rows.next().ok_or_else(|| AffixError::BadTable("empty file".into()))?;
        let expected = ["rule_id", "kind", "latin", "lontara", "meaning_en", "meaning_id", "source", "status", "note"];
        if header != expected {
            return Err(AffixError::BadTable(format!("unexpected header {header:?}")));
        }
        let mut rules = Vec::new();
        let mut settings: HashMap<String, usize> = HashMap::new();
        for (n, row) in rows.enumerate() {
            if row.len() == 1 && row[0].is_empty() {
                continue;
            }
            let line = n + 2;
            if row.len() != expected.len() {
                return Err(AffixError::BadTable(format!("line {line}: {} fields", row.len())));
            }
            if row[1] == "setting" {
                let value = row[2].parse::<usize>().map_err(|_| AffixError::BadTable(format!("line {line}: bad number {:?}", row[2])))?;
                settings.insert(row[0].clone(), value);
                continue;
            }
            let kind = match row[1].as_str() {
                "prefix" => AffixKind::Prefix,
                "suffix" => AffixKind::Suffix,
                "clitic" => AffixKind::Clitic,
                other => return Err(AffixError::BadTable(format!("line {line}: unknown kind {other:?}"))),
            };
            if row[2].is_empty() || row[2] != loose_key(&row[2]) {
                return Err(AffixError::BadTable(format!("line {line}: the Latin form {:?} must be in the loose spelling", row[2])));
            }
            rules.push(AffixRule {
                rule_id: row[0].clone(),
                kind,
                latin: row[2].clone(),
                lontara: row[3].clone(),
                meaning_en: row[4].clone(),
                meaning_id: row[5].clone(),
                source: row[6].clone(),
                status: row[7].clone(),
                note: row[8].clone(),
            });
        }
        let get = |name: &str| settings.get(name).copied().ok_or_else(|| AffixError::BadTable(format!("missing setting {name}")));
        let settings = AffixSettings {
            max_prefixes: get("set-max-prefixes")?,
            max_tails: get("set-max-tails")?,
            max_stems: get("set-max-stems")?,
            short_stem_min_weight: get("set-short-stem-min-weight")? as u32,
        };
        Ok(AffixTable { rules, settings })
    }

    fn with_form(&self, kinds: &[AffixKind], form: &str) -> Vec<&AffixRule> {
        self.rules.iter().filter(|r| kinds.contains(&r.kind) && r.latin == form).collect()
    }

    fn forms(&self, kinds: &[AffixKind]) -> Vec<String> {
        let mut forms: Vec<String> = self.rules.iter().filter(|r| kinds.contains(&r.kind)).map(|r| r.latin.clone()).collect();
        forms.sort();
        forms.dedup();
        forms
    }
}

/// One piece of a split: a form, and every rule that has this form (the finder cannot tell them apart).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub form: String,
    pub rules: Vec<AffixRule>,
}

/// A way to cut a word into at most one prefix, a stem and at most two tails. `carrier` is true when the vowel that the
/// prefix took was put back in front of the rest (ma + anre is written manre).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub prefix: Option<Piece>,
    pub stem: String,
    pub carrier: bool,
    /// The tails in the order of the word: the one next to the stem first.
    pub tails: Vec<Piece>,
}

impl Proposal {
    pub fn pieces(&self) -> usize {
        usize::from(self.prefix.is_some()) + self.tails.len()
    }

    /// The word that the pieces build again: prefix, stem without the carrier, tails.
    pub fn rebuilt(&self) -> String {
        let mut out = String::new();
        if let Some(p) = &self.prefix {
            out.push_str(&p.form);
        }
        let stem = if self.carrier { &self.stem[1..] } else { &self.stem[..] };
        out.push_str(stem);
        for t in &self.tails {
            out.push_str(&t.form);
        }
        out
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// A stem that is one vowel (a, i, u, e, o) has no meaning of its own. It is never offered, so "ai" is not a + -i and "ua" is
/// not u- + a.
fn is_lone_vowel(stem: &str) -> bool {
    let mut chars = stem.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if is_vowel(c))
}

/// Runs of vowels in a stem. A stem with at most one run is "short".
pub fn vowel_groups(stem: &str) -> usize {
    let mut groups = 0;
    let mut inside = false;
    for c in stem.chars() {
        if is_vowel(c) {
            if !inside {
                groups += 1;
            }
            inside = true;
        } else {
            inside = false;
        }
    }
    groups
}

/// Every way to cut the word. The word is first put in the loose spelling (marks, q and é versus e do not count).
/// Returns the proposals and whether the cap of stems was reached.
pub fn propose_splits(table: &AffixTable, word: &str) -> (Vec<Proposal>, bool) {
    let s = loose_key(word);
    let prefix_forms = table.forms(&[AffixKind::Prefix]);
    let tail_forms = table.forms(&[AffixKind::Suffix, AffixKind::Clitic]);
    let mut starts: Vec<(Option<Piece>, String, bool)> = vec![(None, s.clone(), false)];
    if table.settings.max_prefixes >= 1 {
        for form in &prefix_forms {
            if let Some(rest) = s.strip_prefix(form.as_str()).filter(|r| !r.is_empty()) {
                let piece = Piece { form: form.clone(), rules: table.with_form(&[AffixKind::Prefix], form).into_iter().cloned().collect() };
                starts.push((Some(piece.clone()), rest.to_string(), false));
                // A prefix that ends in a takes the vowel that begins the stem: ma + anre is written manre.
                if form.ends_with('a') && !rest.starts_with('a') {
                    starts.push((Some(piece), format!("a{rest}"), true));
                }
            }
        }
    }
    let mut out: Vec<Proposal> = Vec::new();
    let mut stems: Vec<String> = Vec::new();
    let mut capped = false;
    for (prefix, rest, carrier) in starts {
        // Tails are cut from the end of the word. A list of tails is kept in the order of the word, so the one next to
        // the stem is first.
        let mut layers: Vec<(String, Vec<Piece>)> = vec![(rest, Vec::new())];
        let mut frontier = layers.clone();
        for _ in 0..table.settings.max_tails {
            let mut next: Vec<(String, Vec<Piece>)> = Vec::new();
            for (stem, tails) in &frontier {
                for form in &tail_forms {
                    if let Some(shorter) = stem.strip_suffix(form.as_str()).filter(|r| !r.is_empty()) {
                        let piece = Piece {
                            form: form.clone(),
                            rules: table.with_form(&[AffixKind::Suffix, AffixKind::Clitic], form).into_iter().cloned().collect(),
                        };
                        let mut longer = vec![piece];
                        longer.extend(tails.iter().cloned());
                        next.push((shorter.to_string(), longer));
                    }
                }
            }
            layers.extend(next.iter().cloned());
            frontier = next;
            if frontier.is_empty() {
                break;
            }
        }        for (stem, tails) in layers {
            if (prefix.is_none() && tails.is_empty()) || is_lone_vowel(&stem) {
                continue;
            }
            let proposal = Proposal { prefix: prefix.clone(), stem: stem.clone(), carrier, tails };
            if out.contains(&proposal) {
                continue;
            }
            if !stems.contains(&stem) {
                if stems.len() >= table.settings.max_stems {
                    capped = true;
                    continue;
                }
                stems.push(stem);
            }
            out.push(proposal);
        }
    }
    (out, capped)
}

/// A split whose stem has lexicon evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    pub proposal: Proposal,
    pub found: Found,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitsStatus {
    /// The whole word has evidence, so splits are not offered.
    NotNeeded,
    Ok,
    /// More stems were proposed than the cap allows. The ones that fit were looked up.
    Capped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordLookup {
    pub whole: Option<Found>,
    pub splits: Vec<Split>,
    pub splits_status: SplitsStatus,
}

/// The keys that `lookup_word` will ask `find` for, so that a caller can read them from a database in one round.
pub fn lookup_keys(table: &AffixTable, word: &str) -> Vec<(MatchLevel, String)> {
    let mut out: Vec<(MatchLevel, String)> = Vec::new();
    let push_word = |w: &str, out: &mut Vec<(MatchLevel, String)>| {
        let keys = word_keys(w);
        for level in MatchLevel::ALL {
            if let Some(k) = keys.at(level).filter(|k| !k.is_empty()) {
                out.push((level, k.to_string()));
            }
        }
    };
    push_word(word, &mut out);
    let (proposals, _) = propose_splits(table, word);
    for p in &proposals {
        push_word(&p.stem, &mut out);
    }
    out.sort();
    out.dedup();
    out
}

/// Whole word first. Only when it has no evidence, the splits with a stem that has evidence, fewest pieces first, then by
/// the strength of the stem, then by the stem. A stem with at most one vowel group needs a reading of weight
/// `short_stem_min_weight` or more.
pub fn lookup_word(table: &AffixTable, word: &str, find: Find<'_>) -> WordLookup {
    if let Some(found) = find_word(word, find) {
        return WordLookup { whole: Some(found), splits: Vec::new(), splits_status: SplitsStatus::NotNeeded };
    }
    let (proposals, capped) = propose_splits(table, word);
    let mut memo: HashMap<String, Option<Found>> = HashMap::new();
    let mut splits = Vec::new();
    for proposal in proposals {
        let found = memo.entry(proposal.stem.clone()).or_insert_with(|| find_word(&proposal.stem, find)).clone();
        let Some(found) = found else { continue };
        if vowel_groups(&proposal.stem) <= 1 && found.best_weight() < table.settings.short_stem_min_weight {
            continue;
        }
        splits.push(Split { proposal, found });
    }
    splits.sort_by(|a, b| {
        a.proposal
            .pieces()
            .cmp(&b.proposal.pieces())
            .then(b.found.strength().cmp(&a.found.strength()))
            .then(a.proposal.stem.cmp(&b.proposal.stem))
    });
    WordLookup { whole: None, splits, splits_status: if capped { SplitsStatus::Capped } else { SplitsStatus::Ok } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stems(word: &str) -> Vec<Proposal> {
        propose_splits(AffixTable::embedded(), word).0
    }

    #[test]
    fn the_table_loads_with_its_settings_and_every_rule_is_flagged_with_a_source_and_a_meaning() {
        let table = AffixTable::embedded();
        assert_eq!(table.settings, AffixSettings { max_prefixes: 1, max_tails: 2, max_stems: 64, short_stem_min_weight: 3 });
        assert_eq!(table.rules.len(), 26);
        for rule in &table.rules {
            assert_eq!(rule.status, "flagged", "{}", rule.rule_id);
            assert_eq!(rule.source, "convention", "{}", rule.rule_id);
            assert!(!rule.meaning_en.is_empty() && !rule.meaning_id.is_empty(), "{}", rule.rule_id);
            assert_eq!(rule.latin, loose_key(&rule.latin), "{}", rule.rule_id);
        }
    }

    #[test]
    fn a_prefix_that_ends_in_a_gives_the_stem_with_its_vowel_back() {
        let found = stems("manre");
        assert!(found.iter().any(|p| p.prefix.as_ref().is_some_and(|x| x.form == "ma") && p.stem == "anre" && p.carrier));
        assert!(found.iter().any(|p| p.prefix.as_ref().is_some_and(|x| x.form == "ma") && p.stem == "nre" && !p.carrier));
    }

    #[test]
    fn a_stem_of_one_vowel_is_never_offered() {
        for word in ["ai", "ua", "ia", "ao", "ae", "ie", "oa", "ue", "a\u{ef}", "\u{e9}a", "AI"] {
            for p in stems(word) {
                assert!(p.stem.chars().count() > 1, "{word}: stem {:?}", p.stem);
            }
        }
        assert!(stems("ai").is_empty(), "ai is not a + -i");
        assert!(stems("ua").is_empty(), "ua is not u- + a");
        // a stem of one vowel with a consonant is still a stem
        assert!(stems("manre").iter().any(|p| p.stem == "anre"));
    }

    #[test]
    fn meloka_is_cut_into_me_lo_ka() {
        let found = stems("meloka");
        assert!(found.iter().any(|p| p.prefix.as_ref().is_some_and(|x| x.form == "me") && p.stem == "lo" && p.tails.len() == 1 && p.tails[0].form == "ka"));
    }

    #[test]
    fn at_most_one_prefix_and_two_tails_and_never_an_empty_stem() {
        for word in ["pakamukanaku", "makkedakoki", "ritanrereang", "a", "ma", "kaka"] {
            for p in stems(word) {
                assert!(!p.stem.is_empty(), "{word}");
                assert!(p.tails.len() <= 2, "{word}");
                assert!(p.pieces() >= 1, "{word}: a word without a cut is not a split");
                assert_eq!(p.rebuilt(), loose_key(word), "{word}");
            }
        }
    }

    #[test]
    fn marks_case_q_and_the_acute_do_not_change_the_cut() {
        let plain: Vec<_> = stems("meloka").into_iter().map(|p| p.stem).collect();
        assert_eq!(stems("MÉLOKAQ").into_iter().map(|p| p.stem).collect::<Vec<_>>(), plain);
    }

    #[test]
    fn a_word_with_evidence_is_not_split_and_a_stem_without_evidence_is_not_offered() {
        let table = AffixTable::embedded();
        let reading = |id: &str| EvidenceReading {
            entry_id: id.into(),
            ordinal: 0,
            latin: "x".into(),
            latin_confidence: crate::LatinConfidence::High,
            lontara_status: crate::LontaraStatus::Agree,
        };
        let whole = lookup_word(table, "manre", &|level, key| if level == MatchLevel::ModernLoose && key == "manre" { vec![reading("w")] } else { vec![] });
        assert_eq!(whole.splits_status, SplitsStatus::NotNeeded);
        assert!(whole.splits.is_empty());
        let none = lookup_word(table, "manre", &|_, _| vec![]);
        assert!(none.whole.is_none() && none.splits.is_empty());
        let stem = lookup_word(table, "manre", &|level, key| if level == MatchLevel::ModernLoose && key == "anre" { vec![reading("s")] } else { vec![] });
        assert_eq!(stem.splits.len(), 1);
        assert_eq!(stem.splits[0].proposal.stem, "anre");
    }

    #[test]
    fn a_short_stem_with_a_weak_reading_is_refused() {
        let table = AffixTable::embedded();
        let weak = |id: &str| EvidenceReading {
            entry_id: id.into(),
            ordinal: 0,
            latin: "x".into(),
            latin_confidence: crate::LatinConfidence::High,
            lontara_status: crate::LontaraStatus::OneModel,
        };
        let result = lookup_word(table, "meloka", &|level, key| if level == MatchLevel::ModernLoose && key == "lo" { vec![weak("s")] } else { vec![] });
        assert!(result.splits.is_empty(), "weight 1 is below 3");
    }

    #[test]
    fn the_level_that_comes_first_wins() {
        let r = EvidenceReading {
            entry_id: "e".into(),
            ordinal: 0,
            latin: "x".into(),
            latin_confidence: crate::LatinConfidence::High,
            lontara_status: crate::LontaraStatus::Agree,
        };
        let found = find_word("anre", &|level, _| if level >= MatchLevel::Modern { vec![r.clone()] } else { vec![] }).expect("found");
        assert_eq!(found.level, MatchLevel::Modern);
        let found = find_word("anre", &|_, _| vec![r.clone()]).expect("found");
        assert_eq!(found.level, MatchLevel::Matthes);
    }

    #[test]
    fn the_loose_key_drops_marks_q_and_case() {
        assert_eq!(loose_key("\u{c2}nr\u{ea}Q"), "anre");
        assert_eq!(word_keys("Sureq").modern, "sure");
        assert_eq!(word_keys("l\u{ea}\u{f1}ro\u{f1}g").matthes, "l\u{ea}\u{f1}ro\u{f1}g");
    }
}
