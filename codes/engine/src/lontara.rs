//! Reading a Lontara word into syllables. The letters and vowel signs come from the letter table
//! (letters.csv), not from code points typed here.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::letters::{LETTERS, letter_by_key};
use crate::mapping::MappingTable;
use crate::types::{OutOfScopeReason, Tier};

/// The most syllables read in one word. A longer unspaced string is not segmented.
pub const MAX_SYLLABLES: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LontaraSyllable {
    pub index: usize,
    /// The syllable as Lontara text.
    pub text: String,
    /// Letter name, for example `KA` or `MPA`.
    pub letter: String,
    /// Vowel sign name: a, i, u, e, o or ae. `a` is the inherent vowel.
    pub sign: String,
    /// Key of the row in letters.csv, for example `ka_i`.
    pub key: String,
    /// Romanization of letters.csv for this syllable, as stored (it may end with a note). A draft: `validated` is
    /// false for every row.
    pub roman_draft: String,
    /// The same romanization without the note, for display.
    pub roman: String,
    /// True when letters.csv marks the romanization as not confirmed by a reader of Lontara.
    pub roman_unconfirmed: bool,
    /// Tier of the syllable row: `Proven` only if the mapping table proves that row.
    pub tier: Tier,
}

struct Tables {
    letters: HashMap<char, &'static str>,
    signs: HashMap<char, &'static str>,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut letters = HashMap::new();
        let mut signs = HashMap::new();
        for row in LETTERS {
            let mut chars = row.text.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else { continue };
            if row.kind == "syllable" && row.vowel_key == "a" {
                letters.insert(c, row.consonant);
            } else if row.kind == "vowel_sign" {
                if let Some(name) = row.key.strip_prefix("sign_") {
                    signs.insert(c, name);
                }
            }
        }
        Tables { letters, signs }
    })
}

/// Reads one Lontara word. An unknown character, a sign without a letter, or an empty input is out of scope.
pub fn parse_word(table: &MappingTable, input: &str) -> Result<Vec<LontaraSyllable>, OutOfScopeReason> {
    if input.is_empty() {
        return Err(OutOfScopeReason::EmptyInput);
    }
    let tables = tables();
    let mut out: Vec<LontaraSyllable> = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        let Some(letter) = tables.letters.get(&c) else {
            return Err(if tables.signs.contains_key(&c) {
                OutOfScopeReason::MalformedSyllable { text: c.to_string() }
            } else {
                OutOfScopeReason::NonLontara(c)
            });
        };
        let mut sign = "a";
        if let Some(next) = chars.peek() {
            if let Some(name) = tables.signs.get(next) {
                sign = name;
                chars.next();
            }
        }
        let key = format!("{}_{}", letter.to_lowercase(), sign);
        let row = letter_by_key(&key).ok_or_else(|| OutOfScopeReason::MissingLetterData { key: key.clone() })?;
        let tier = Tier::from_statuses(table.syllable_rule(&key).map(|r| r.status));
        out.push(LontaraSyllable {
            index: out.len(),
            text: row.text.to_string(),
            letter: letter.to_string(),
            sign: sign.to_string(),
            key,
            roman_draft: row.roman_draft.to_string(),
            roman: row.roman().to_string(),
            roman_unconfirmed: row.roman_unconfirmed(),
            tier,
        });
    }
    Ok(out)
}

/// Splits text into words at white space and at the Lontara marks U+1A1E and U+1A1F. Empty words are dropped.
pub fn split_words(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == '\u{1A1E}' || c == '\u{1A1F}')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Vec<LontaraSyllable>, OutOfScopeReason> {
        parse_word(MappingTable::embedded(), s)
    }

    #[test]
    fn letters_and_signs_come_in_syllables() {
        // KA, KA + i, NRA + o
        let syllables = parse("\u{1a00}\u{1a00}\u{1a17}\u{1a0b}\u{1a1a}").unwrap();
        let keys: Vec<&str> = syllables.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(keys, vec!["ka_a", "ka_i", "nra_o"]);
        assert_eq!(syllables[1].roman_draft, "ki");
    }

    #[test]
    fn plain_syllable_rows_are_proven_and_sign_e_rows_are_flagged() {
        let syllables = parse("\u{1a00}\u{1a19}\u{1a00}\u{1a17}").unwrap();
        assert_eq!(syllables[0].tier, Tier::Flagged, "KA + e");
        assert_eq!(syllables[1].tier, Tier::Proven, "KA + i");
    }

    #[test]
    fn a_latin_letter_is_named() {
        assert_eq!(parse("k\u{1a00}"), Err(OutOfScopeReason::NonLontara('k')));
    }

    #[test]
    fn a_sign_without_a_letter_or_a_second_sign_is_malformed() {
        assert!(matches!(parse("\u{1a17}"), Err(OutOfScopeReason::MalformedSyllable { .. })));
        assert!(matches!(parse("\u{1a00}\u{1a17}\u{1a18}"), Err(OutOfScopeReason::MalformedSyllable { .. })));
    }

    #[test]
    fn empty_input_is_out_of_scope() {
        assert_eq!(parse(""), Err(OutOfScopeReason::EmptyInput));
    }

    #[test]
    fn words_split_at_spaces_and_marks() {
        assert_eq!(split_words("a b\u{1a1e}c\u{1a1f}  d"), vec!["a", "b", "c", "d"]);
        assert!(split_words(" \u{1a1e} ").is_empty());
    }
}
