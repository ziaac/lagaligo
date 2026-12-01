//! Draft table from Matthes spelling to the Bugis spelling that learners know today (`oe` is `u`, `tj` is `c`, ...).
//!
//! Every rule is flagged: it is derived from `matthes_map.csv` and from common spelling convention, and no reader of
//! Lontara has reviewed it. A piece of the reading with no rule is an error that names the piece, never a guess.
//! The table is data (`data/modern_map.csv`). Pure: no I/O.
use std::sync::OnceLock;

use unicode_normalization::UnicodeNormalization;

use crate::csvparse;

const EMBEDDED: &str = include_str!("../data/modern_map.csv");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernRule {
    pub rule_id: String,
    pub kind: String,
    pub from: String,
    pub to: String,
    pub source: String,
    pub support: Option<u32>,
    pub total: Option<u32>,
    pub status: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModernError {
    /// The data file is not usable. The message names the line.
    BadTable(String),
    /// A piece of the reading has no rule.
    Unmapped(String),
}

impl std::fmt::Display for ModernError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModernError::BadTable(m) => write!(f, "modern table: {m}"),
            ModernError::Unmapped(s) => write!(f, "no modern spelling rule for {s:?}"),
        }
    }
}
impl std::error::Error for ModernError {}

/// One step of a conversion: the Matthes piece, its modern spelling and the rule that decided it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernStep {
    pub from: String,
    pub to: String,
    pub rule_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modern {
    pub text: String,
    pub steps: Vec<ModernStep>,
}

#[derive(Debug)]
pub struct ModernTable {
    rules: Vec<ModernRule>,
    /// Indexes of `rules` that are spelling rules, longest `from` first.
    spelling: Vec<usize>,
    /// Combining marks that are dropped before matching.
    folds: Vec<char>,
}

impl ModernTable {
    pub fn embedded() -> &'static ModernTable {
        static TABLE: OnceLock<ModernTable> = OnceLock::new();
        TABLE.get_or_init(|| ModernTable::from_csv(EMBEDDED).expect("the embedded modern table is valid"))
    }

    pub fn from_csv(text: &str) -> Result<ModernTable, ModernError> {
        let rows = csvparse::parse(text).map_err(|e| ModernError::BadTable(e.to_string()))?;
        let mut rows = rows.into_iter();
        let header = rows.next().ok_or_else(|| ModernError::BadTable("empty file".into()))?;
        let expected = ["rule_id", "kind", "from", "to", "source", "support", "total", "status", "note"];
        if header != expected {
            return Err(ModernError::BadTable(format!("unexpected header {header:?}")));
        }
        let mut rules = Vec::new();
        for (n, row) in rows.enumerate() {
            if row.len() == 1 && row[0].is_empty() {
                continue;
            }
            let line = n + 2;
            if row.len() != expected.len() {
                return Err(ModernError::BadTable(format!("line {line}: {} fields", row.len())));
            }
            let number = |s: &str| -> Result<Option<u32>, ModernError> {
                if s.is_empty() {
                    Ok(None)
                } else {
                    s.parse().map(Some).map_err(|_| ModernError::BadTable(format!("line {line}: bad number {s:?}")))
                }
            };
            let rule = ModernRule {
                rule_id: row[0].clone(),
                kind: row[1].clone(),
                from: row[2].nfc().collect(),
                to: row[3].nfc().collect(),
                source: row[4].clone(),
                support: number(&row[5])?,
                total: number(&row[6])?,
                status: row[7].clone(),
                note: row[8].clone(),
            };
            if rule.from.is_empty() {
                return Err(ModernError::BadTable(format!("line {line}: empty from")));
            }
            rules.push(rule);
        }
        let mut spelling: Vec<usize> = (0..rules.len()).filter(|&i| rules[i].kind != "fold").collect();
        spelling.sort_by_key(|&i| std::cmp::Reverse(rules[i].from.chars().count()));
        let mut folds = Vec::new();
        for rule in rules.iter().filter(|r| r.kind == "fold") {
            let mut chars = rule.from.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => folds.push(c),
                _ => return Err(ModernError::BadTable(format!("{}: a fold rule is one character", rule.rule_id))),
            }
        }
        Ok(ModernTable { rules, spelling, folds })
    }

    pub fn rules(&self) -> &[ModernRule] {
        &self.rules
    }

    /// Converts a normalized Matthes reading. Case is folded to lower case. The longest rule wins at every position.
    pub fn to_modern(&self, latin: &str) -> Result<Modern, ModernError> {
        let cleaned: String = latin.chars().filter(|c| !self.folds.contains(c)).nfc().collect();
        let lower = cleaned.to_lowercase();
        let mut rest = lower.as_str();
        let mut text = String::new();
        let mut steps = Vec::new();
        while !rest.is_empty() {
            let rule = self.spelling.iter().map(|&i| &self.rules[i]).find(|r| rest.starts_with(r.from.as_str()));
            match rule {
                Some(rule) => {
                    text.push_str(&rule.to);
                    steps.push(ModernStep { from: rule.from.clone(), to: rule.to.clone(), rule_id: rule.rule_id.clone() });
                    rest = &rest[rule.from.len()..];
                }
                None => {
                    // Plain consonants and the vowel `u` that no rule changes are copied. Anything else is named.
                    let c = rest.chars().next().expect("rest is not empty");
                    if is_plain(c) {
                        text.push(c);
                        rest = &rest[c.len_utf8()..];
                    } else {
                        return Err(ModernError::Unmapped(c.to_string()));
                    }
                }
            }
        }
        Ok(Modern { text, steps })
    }
}

/// Letters that Matthes and the modern spelling write the same way.
fn is_plain(c: char) -> bool {
    matches!(c, 'b' | 'd' | 'f' | 'g' | 'h' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'u' | 'w' | 'y')
}

/// The loose spelling of a word, for matching: lower case, marks removed (â is a, ñ is n, é is e), q removed. Matthes
/// does not mark the glottal stop, and Lontara does not tell e from é, so neither counts when a word is looked up.
pub fn loose_key(text: &str) -> String {
    text.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).collect::<String>().to_lowercase().chars().filter(|&c| c != 'q').collect()
}

/// Converts with the embedded table.
pub fn to_modern(latin: &str) -> Result<Modern, ModernError> {
    ModernTable::embedded().to_modern(latin)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modern(latin: &str) -> String {
        to_modern(latin).unwrap().text
    }

    #[test]
    fn oe_is_u_and_the_longest_rule_wins() {
        assert_eq!(modern("soera"), "sura");
        assert_eq!(modern("poetoe"), "putu");
        // oê is one nucleus (u), not o followed by ê
        assert_eq!(modern("boêne"), "buné");
    }

    #[test]
    fn consonant_spellings_change() {
        assert_eq!(modern("badja"), "baja");
        assert_eq!(modern("tjalla"), "calla");
        assert_eq!(modern("lêñroñg"), "lénrong");
        assert_eq!(modern("ranja"), "ranya");
        assert_eq!(modern("ja"), "ya");
    }

    #[test]
    fn the_sign_e_is_an_acute_e_and_the_sign_ae_is_a_plain_e() {
        assert_eq!(modern("naê"), "naé");
        assert_eq!(modern("galîgôë"), "galigoé");
        // å is the sign ae in most of the data
        assert_eq!(modern("sur\u{e5}"), "sure");
    }

    #[test]
    fn upper_case_is_folded_and_joined_marks_are_dropped() {
        assert_eq!(modern("Soera"), "sura");
        assert_eq!(modern("t\u{360}jalla"), "calla");
    }

    #[test]
    fn a_piece_without_a_rule_is_named_not_guessed() {
        assert_eq!(to_modern("a-b").unwrap_err(), ModernError::Unmapped("-".into()));
        assert_eq!(to_modern("a1").unwrap_err(), ModernError::Unmapped("1".into()));
    }

    #[test]
    fn steps_name_the_rule_that_decided_each_piece() {
        let m = to_modern("soera").unwrap();
        assert_eq!(m.steps.iter().filter(|s| s.from == "oe").map(|s| s.rule_id.as_str()).collect::<Vec<_>>(), ["modern-v043"]);
    }

    #[test]
    fn every_rule_is_flagged_and_has_a_source() {
        for rule in ModernTable::embedded().rules() {
            assert_eq!(rule.status, "flagged", "{}", rule.rule_id);
            assert!(!rule.source.is_empty(), "{}", rule.rule_id);
            assert!(!rule.note.is_empty(), "{}", rule.rule_id);
        }
    }

    #[test]
    fn a_vowel_rule_follows_the_majority_sign_of_matthes_map() {
        // The target of a vowel rule must be the modern spelling of the sign that matthes_map.csv gives most often.
        let source = crate::mapping::MappingTable::embedded_source();
        let rows = csvparse::parse(source).unwrap();
        let header = &rows[0];
        let col = |name: &str| header.iter().position(|h| h == name).unwrap();
        let (kind, symbol, outcome, support) = (col("kind"), col("symbol"), col("outcome"), col("support"));
        let modern_of = |sign: &str| match sign {
            "a" => "a",
            "ae" => "e",
            "e" => "\u{e9}",
            "i" => "i",
            "o" => "o",
            "u" => "u",
            other => panic!("unknown sign {other}"),
        };
        for rule in ModernTable::embedded().rules().iter().filter(|r| r.kind == "vowel") {
            let mut best: Option<(u32, &str)> = None;
            for row in rows.iter().skip(1).filter(|r| r.len() > support && r[kind] == "vowel") {
                let sym: String = row[symbol].nfc().collect();
                if sym == rule.from {
                    let n: u32 = row[support].parse().unwrap();
                    if best.is_none_or(|(b, _)| n > b) {
                        best = Some((n, row[outcome].as_str()));
                    }
                }
            }
            let (_, sign) = best.unwrap_or_else(|| panic!("{} is not in matthes_map.csv", rule.rule_id));
            assert_eq!(rule.to, modern_of(sign), "{} ({})", rule.rule_id, rule.from);
        }
    }
}
