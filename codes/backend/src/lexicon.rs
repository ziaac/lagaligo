//! Reading the lexicon file, line by line, with strict validation. Pure: no database here.
//!
//! A line that does not pass is reported with its line number and the reason. No line is dropped silently and no
//! value is invented. The columns derived by the engine are computed here with the engine's own function.

use std::collections::HashSet;

use lagaligo_engine::{MappingTable, derive_reading};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReading {
    latin: String,
    latin_confidence: String,
    #[serde(default)]
    variant: Option<i32>,
    #[serde(default)]
    latin_alternatives: Vec<String>,
    #[serde(default)]
    lontara: Option<String>,
    lontara_status: String,
    #[serde(default)]
    lontara_confidence: Option<String>,
    #[serde(default)]
    lontara_alternatives: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
    id: String,
    printed_page: i32,
    headword_nl: String,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    gloss_en: Option<String>,
    #[serde(default)]
    gloss_id: Option<String>,
    gloss_unsure: bool,
    final_status: String,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    readings: Vec<RawReading>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidLine {
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub printed_page: i32,
    pub headword_nl: String,
    pub note: Option<String>,
    pub gloss_en: Option<String>,
    pub gloss_id: Option<String>,
    pub gloss_unsure: bool,
    pub final_status: String,
    pub flags: Vec<String>,
    pub reading_count: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub entry_id: String,
    pub ordinal: i32,
    pub variant: Option<i32>,
    pub latin_raw: String,
    pub latin_norm: Option<String>,
    pub latin_confidence: String,
    pub latin_alternatives: Vec<String>,
    pub lontara: Option<String>,
    pub lontara_status: String,
    pub lontara_confidence: Option<String>,
    pub lontara_alternatives: Vec<String>,
    pub lontara_engine: Option<String>,
    pub lontara_outcomes: Vec<String>,
    pub engine_note: String,
    pub engine_matches_stored: Option<bool>,
    pub stored_among_outcomes: Option<bool>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Parsed {
    pub entries: Vec<Entry>,
    pub readings: Vec<Reading>,
    pub invalid: Vec<InvalidLine>,
}

const FINAL_STATUSES: [&str; 3] = ["agree", "resolved", "unresolved"];
const LATIN_CONFIDENCES: [&str; 2] = ["high", "low"];
const LONTARA_STATUSES: [&str; 6] = ["agree", "resolved", "resolved_by_latin", "unresolved", "one_model", "missing"];

fn one_of(value: &str, allowed: &[&str], what: &str) -> Result<(), String> {
    if allowed.contains(&value) { Ok(()) } else { Err(format!("{what} {value:?} is not one of {allowed:?}")) }
}

/// Parses the whole file text. `invalid` is empty when the file can be imported.
pub fn parse(text: &str, table: &MappingTable) -> Parsed {
    let mut parsed = Parsed::default();
    let mut seen: HashSet<String> = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let mut reject = |reason: String| parsed.invalid.push(InvalidLine { line: number, reason });
        if line.trim().is_empty() {
            reject("empty line".to_string());
            continue;
        }
        let raw: RawEntry = match serde_json::from_str(line) {
            Ok(raw) => raw,
            Err(error) => {
                reject(format!("not a valid entry: {error}"));
                continue;
            }
        };
        if raw.id.trim().is_empty() {
            reject("empty id".to_string());
            continue;
        }
        if !seen.insert(raw.id.clone()) {
            reject(format!("duplicate id {}", raw.id));
            continue;
        }
        if let Err(reason) = one_of(&raw.final_status, &FINAL_STATUSES, "final_status") {
            reject(reason);
            continue;
        }
        let mut readings = Vec::with_capacity(raw.readings.len());
        let mut reading_error: Option<String> = None;
        for (ordinal, r) in raw.readings.iter().enumerate() {
            let checked = one_of(&r.latin_confidence, &LATIN_CONFIDENCES, "latin_confidence")
                .and_then(|_| one_of(&r.lontara_status, &LONTARA_STATUSES, "lontara_status"))
                .and_then(|_| {
                    if r.latin.trim().is_empty() {
                        return Err("empty latin".to_string());
                    }
                    match (r.lontara_status.as_str(), r.lontara.as_deref()) {
                        ("missing", Some(_)) => Err("status missing but a Lontara is present".to_string()),
                        ("missing", None) => Ok(()),
                        (_, None) => Err(format!("status {} but no Lontara", r.lontara_status)),
                        (_, Some(l)) if l.is_empty() => Err("empty Lontara".to_string()),
                        _ => Ok(()),
                    }
                });
            if let Err(reason) = checked {
                reading_error = Some(format!("reading {ordinal}: {reason}"));
                break;
            }
            let derived = derive_reading(table, &r.latin, r.lontara.as_deref());
            readings.push(Reading {
                entry_id: raw.id.clone(),
                ordinal: ordinal as i32,
                variant: r.variant,
                latin_raw: r.latin.clone(),
                latin_norm: derived.latin_norm,
                latin_confidence: r.latin_confidence.clone(),
                latin_alternatives: r.latin_alternatives.clone(),
                lontara: r.lontara.clone(),
                lontara_status: r.lontara_status.clone(),
                lontara_confidence: r.lontara_confidence.clone(),
                lontara_alternatives: r.lontara_alternatives.clone(),
                lontara_engine: derived.lontara_engine,
                lontara_outcomes: derived.outcomes,
                engine_note: derived.note,
                engine_matches_stored: derived.engine_matches_stored,
                stored_among_outcomes: derived.stored_among_outcomes,
            });
        }
        if let Some(reason) = reading_error {
            reject(reason);
            continue;
        }
        parsed.entries.push(Entry {
            id: raw.id,
            printed_page: raw.printed_page,
            headword_nl: raw.headword_nl,
            note: raw.note,
            gloss_en: raw.gloss_en,
            gloss_id: raw.gloss_id,
            gloss_unsure: raw.gloss_unsure,
            final_status: raw.final_status,
            flags: raw.flags,
            reading_count: readings.len() as i32,
        });
        parsed.readings.extend(readings);
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> &'static MappingTable {
        MappingTable::embedded()
    }

    // Aal: l-e-n-r-o-ng, with the Lontara stored in the file.
    const GOOD: &str = r#"{"id":"kb_x_1","printed_page":914,"headword_nl":"Aal","gloss_en":"eel","gloss_id":"belut","gloss_unsure":false,"final_status":"agree","readings":[{"latin":"l\u00ea\u00f1ro\u00f1g","latin_confidence":"high","lontara":"\u1a12\u1a19\u1a0b\u1a1a","lontara_status":"agree","lontara_confidence":"high"}]}"#;

    #[test]
    fn a_good_line_is_parsed_with_engine_columns() {
        let parsed = parse(GOOD, table());
        assert!(parsed.invalid.is_empty(), "{:?}", parsed.invalid);
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.readings.len(), 1);
        assert_eq!(parsed.entries[0].reading_count, 1);
        assert_eq!(parsed.readings[0].ordinal, 0);
        assert_eq!(parsed.readings[0].latin_norm.as_deref(), Some("l\u{ea}nr\u{f4}ng"));
        assert_eq!(parsed.readings[0].lontara_engine.as_deref(), Some("\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"));
        assert_eq!(parsed.readings[0].engine_matches_stored, Some(true));
        assert_eq!(parsed.readings[0].engine_note, "ok");
    }

    #[test]
    fn an_entry_without_readings_or_gloss_is_kept_as_it_is() {
        let line = r#"{"id":"kb_x_2","printed_page":1,"headword_nl":"Bestippen","gloss_unsure":false,"final_status":"agree"}"#;
        let parsed = parse(line, table());
        assert!(parsed.invalid.is_empty());
        assert_eq!(parsed.entries[0].gloss_en, None);
        assert_eq!(parsed.entries[0].gloss_id, None);
        assert_eq!(parsed.entries[0].reading_count, 0);
        assert!(parsed.readings.is_empty());
    }

    #[test]
    fn every_invalid_line_is_named_with_its_number() {
        let text = format!(
            "{GOOD}\nnot json\n\n{{\"id\":\"a\",\"printed_page\":1,\"headword_nl\":\"x\",\"gloss_unsure\":false,\"final_status\":\"maybe\"}}\n{GOOD}\n"
        );
        let parsed = parse(&text, table());
        let lines: Vec<usize> = parsed.invalid.iter().map(|i| i.line).collect();
        assert_eq!(lines, vec![2, 3, 4, 5], "{:?}", parsed.invalid);
        assert!(parsed.invalid[3].reason.contains("duplicate id"));
        assert_eq!(parsed.entries.len(), 1, "the valid first line is still parsed, the caller must refuse the file");
    }

    #[test]
    fn unknown_fields_are_reported_not_dropped() {
        let line = r#"{"id":"kb_x_3","printed_page":1,"headword_nl":"x","gloss_unsure":false,"final_status":"agree","surprise":1}"#;
        let parsed = parse(line, table());
        assert_eq!(parsed.invalid.len(), 1);
        assert!(parsed.invalid[0].reason.contains("surprise"), "{}", parsed.invalid[0].reason);
    }

    #[test]
    fn a_status_that_contradicts_the_lontara_is_reported() {
        let line = r#"{"id":"kb_x_4","printed_page":1,"headword_nl":"x","gloss_unsure":false,"final_status":"agree","readings":[{"latin":"ka","latin_confidence":"high","lontara_status":"agree"}]}"#;
        assert!(parse(line, table()).invalid[0].reason.contains("no Lontara"));
        let line = r#"{"id":"kb_x_5","printed_page":1,"headword_nl":"x","gloss_unsure":false,"final_status":"agree","readings":[{"latin":"ka","latin_confidence":"high","lontara":"x","lontara_status":"missing"}]}"#;
        assert!(parse(line, table()).invalid[0].reason.contains("missing"));
    }

    #[test]
    fn a_reading_without_a_rule_is_kept_with_a_note() {
        let line = r#"{"id":"kb_x_6","printed_page":1,"headword_nl":"x","gloss_unsure":false,"final_status":"agree","readings":[{"latin":"fa","latin_confidence":"high","lontara_status":"missing"}]}"#;
        let parsed = parse(line, table());
        assert!(parsed.invalid.is_empty());
        assert_eq!(parsed.readings[0].latin_norm, None);
        assert_eq!(parsed.readings[0].engine_note, "out_of_scope:unmapped_symbol");
    }
}
