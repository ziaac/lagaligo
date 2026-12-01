//! The lexicon entries of a Latin word that a person typed (learning-path, Requirements 1 and 5).
//!
//! The index is built once from the database, with the same `reading_keys` of the engine that the tests use, and kept in
//! memory (8,598 entries and 18,760 readings). The engine decides what matches and how a word is cut into a stem and
//! affixes. This module only answers "which readings have this key at this level" and writes the answer as JSON.
//! Everything it returns is flagged: the lexicon was read by models and has not been audited by a person.
use std::collections::{BTreeMap, HashMap, HashSet};

use lagaligo_engine::{
    AffixTable, EvidenceReading, GlossIndex, LatinConfidence, LontaraStatus, MatchLevel, Piece, Split, SplitsStatus, Tier, WordLookup, encode,
    group_by_spelling, lookup_word, prefer_exact, reading_keys,
};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};

use crate::api::{ReadingRow, candidate_json};

/// The most readings that one key may give. A key that has more is cut, and the answer says so.
pub const FIND_LIMIT: usize = 200;

struct IndexedReading {
    row: ReadingRow,
    latin_norm: Option<String>,
    confidence: LatinConfidence,
    status: LontaraStatus,
}

pub struct LatinIndex {
    rows: Vec<IndexedReading>,
    maps: HashMap<MatchLevel, HashMap<String, Vec<usize>>>,
    by_reading: HashMap<(String, i32), usize>,
    /// The readings of each entry (positions in `rows`), by the position of the entry.
    entry_readings: Vec<Vec<usize>>,
    /// The words of the glosses, one index per language, for the search by meaning.
    gloss_id: GlossIndex,
    gloss_en: GlossIndex,
}

impl LatinIndex {
    pub async fn load(pool: &PgPool) -> Result<LatinIndex, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT r.entry_id, r.ordinal, r.latin_raw, r.latin_norm, r.latin_confidence, r.lontara_status, r.lontara, \
                    e.headword_nl, e.printed_page, e.note, e.gloss_en, e.gloss_id, e.gloss_unsure \
             FROM lexicon_readings r JOIN lexicon_entries e ON e.id = r.entry_id \
             ORDER BY r.entry_id, r.ordinal",
        )
        .fetch_all(pool)
        .await?;
        let mut index = LatinIndex {
            rows: Vec::with_capacity(rows.len()),
            maps: HashMap::new(),
            by_reading: HashMap::new(),
            entry_readings: Vec::new(),
            gloss_id: GlossIndex::default(),
            gloss_en: GlossIndex::default(),
        };
        // The gloss of each entry, once, in the order of the entries.
        let mut entry_at: HashMap<String, usize> = HashMap::new();
        let mut glosses: Vec<(Option<String>, Option<String>)> = Vec::new();
        for row in rows {
            let confidence: String = row.try_get("latin_confidence")?;
            let status: String = row.try_get("lontara_status")?;
            let (Some(confidence), Some(status)) = (LatinConfidence::parse(&confidence), LontaraStatus::parse(&status)) else {
                tracing::error!(status = %status, "lexicon reading with an unknown status is not in the Latin index");
                continue;
            };
            let reading = ReadingRow {
                entry_id: row.try_get("entry_id")?,
                ordinal: row.try_get("ordinal")?,
                latin_raw: row.try_get("latin_raw")?,
                latin_confidence: row.try_get("latin_confidence")?,
                lontara_status: row.try_get("lontara_status")?,
                lontara: row.try_get("lontara")?,
                headword_nl: row.try_get("headword_nl")?,
                printed_page: row.try_get("printed_page")?,
                note: row.try_get("note")?,
                gloss_en: row.try_get("gloss_en")?,
                gloss_id: row.try_get("gloss_id")?,
                gloss_unsure: row.try_get("gloss_unsure")?,
            };
            let keys = reading_keys(&reading.latin_raw);
            let at = index.rows.len();
            index.by_reading.insert((reading.entry_id.clone(), reading.ordinal), at);
            let entry = *entry_at.entry(reading.entry_id.clone()).or_insert_with(|| {
                glosses.push((reading.gloss_id.clone(), reading.gloss_en.clone()));
                index.entry_readings.push(Vec::new());
                glosses.len() - 1
            });
            index.entry_readings[entry].push(at);
            let latin_norm: Option<String> = row.try_get("latin_norm")?;
            index.rows.push(IndexedReading { row: reading, latin_norm, confidence, status });
            let mut put = |level: MatchLevel, key: Option<String>| {
                if let Some(key) = key.filter(|k| !k.is_empty()) {
                    index.maps.entry(level).or_default().entry(key).or_default().push(at);
                }
            };
            put(MatchLevel::Matthes, Some(keys.exact));
            put(MatchLevel::MatthesFolded, keys.norm);
            put(MatchLevel::Modern, keys.modern.map(|m| m.chars().filter(|&c| c != 'q').collect()));
            put(MatchLevel::ModernLoose, keys.loose);
        }
        index.gloss_id = GlossIndex::build(glosses.iter().enumerate().filter_map(|(i, g)| g.0.as_deref().map(|t| (i, t))));
        index.gloss_en = GlossIndex::build(glosses.iter().enumerate().filter_map(|(i, g)| g.1.as_deref().map(|t| (i, t))));
        tracing::info!(readings = index.rows.len(), entries = index.entry_readings.len(), "Latin index of the lexicon built");
        Ok(index)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The readings with this key at this level, at most `FIND_LIMIT`.
    pub fn find(&self, level: MatchLevel, key: &str) -> Vec<EvidenceReading> {
        let Some(list) = self.maps.get(&level).and_then(|m| m.get(key)) else { return Vec::new() };
        list.iter()
            .take(FIND_LIMIT)
            .map(|&at| {
                let r = &self.rows[at];
                EvidenceReading {
                    entry_id: r.row.entry_id.clone(),
                    ordinal: r.row.ordinal as u32,
                    latin: r.row.latin_raw.clone(),
                    latin_confidence: r.confidence,
                    lontara_status: r.status,
                }
            })
            .collect()
    }

    fn truncated(&self, level: MatchLevel, key: &str) -> bool {
        self.maps.get(&level).and_then(|m| m.get(key)).is_some_and(|l| l.len() > FIND_LIMIT)
    }
}

/// The readings of a found word, grouped by their normalized spelling into candidates (the same shape as a candidate of
/// `decode`), strongest first. Also fills `rows` (the display data of each reading) and `entries`.
fn candidates_of(
    index: &LatinIndex,
    readings: &[EvidenceReading],
    rows: &mut HashMap<(String, i32), ReadingRow>,
    entries: &mut BTreeMap<String, Value>,
    exact: Option<&HashSet<String>>,
) -> Vec<Value> {
    let mut keyed: Vec<(&EvidenceReading, String)> = Vec::new();
    for reading in readings {
        let Some(&at) = index.by_reading.get(&(reading.entry_id.clone(), reading.ordinal as i32)) else { continue };
        let r = &index.rows[at];
        rows.insert((r.row.entry_id.clone(), r.row.ordinal), r.row.clone());
        entries.entry(r.row.entry_id.clone()).or_insert_with(|| {
            json!({
                "headword_nl": r.row.headword_nl, "printed_page": r.row.printed_page, "note": r.row.note,
                "gloss_en": r.row.gloss_en, "gloss_id": r.row.gloss_id, "gloss_unsure": r.row.gloss_unsure,
            })
        });
        let key = r.latin_norm.clone().unwrap_or_else(|| r.row.latin_raw.clone());
        keyed.push((reading, key));
    }
    // The engine groups the readings by spelling and orders them by the strength of the evidence.
    // In a search by meaning, the words of entries with an exact item come first (see `prefer_exact`).
    let mut grouped = group_by_spelling(&keyed);
    if let Some(exact) = exact {
        grouped = prefer_exact(grouped, |id| exact.contains(id));
    }
    grouped.iter().map(|c| candidate_json(c, rows)).collect()
}

fn piece_json(piece: &Piece, position: &str) -> Value {
    json!({
        "position": position,
        "form": piece.form,
        "rules": piece.rules.iter().map(|r| json!({
            "rule_id": r.rule_id,
            "kind": match r.kind { lagaligo_engine::AffixKind::Prefix => "prefix", lagaligo_engine::AffixKind::Suffix => "suffix", lagaligo_engine::AffixKind::Clitic => "clitic" },
            "meaning_en": r.meaning_en,
            "meaning_id": r.meaning_id,
            // The meanings of the affixes are a table of convention, not read from the dictionary.
            "source": r.source,
            "status": r.status,
        })).collect::<Vec<_>>(),
    })
}

fn split_json(index: &LatinIndex, split: &Split, rows: &mut HashMap<(String, i32), ReadingRow>, entries: &mut BTreeMap<String, Value>) -> Value {
    let mut pieces = Vec::new();
    if let Some(prefix) = &split.proposal.prefix {
        pieces.push(piece_json(prefix, "prefix"));
    }
    for tail in &split.proposal.tails {
        pieces.push(piece_json(tail, "tail"));
    }
    json!({
        "pieces": pieces,
        "stem": split.proposal.stem,
        "carrier": split.proposal.carrier,
        "level": split.found.level.code(),
        "candidates": candidates_of(index, &split.found.readings, rows, entries, None),
        // A split rests on a rule table that no reader of Lontara has reviewed, and on lexicon evidence. Never higher.
        "tier": Tier::Flagged.code(),
    })
}

/// The answer for one typed word: the readings of the whole word, or, when there are none, the splits with a stem.
pub fn lookup_json(index: &LatinIndex, word: &str) -> Value {
    let table = AffixTable::embedded();
    let result: WordLookup = lookup_word(table, word, &|level, key| index.find(level, key));
    let mut rows: HashMap<(String, i32), ReadingRow> = HashMap::new();
    let mut entries: BTreeMap<String, Value> = BTreeMap::new();
    let whole = result.whole.as_ref().map(|found| {
        let keys = lagaligo_engine::word_keys(word);
        let truncated = keys.at(found.level).is_some_and(|k| index.truncated(found.level, k));
        (candidates_of(index, &found.readings, &mut rows, &mut entries, None), found.level.code(), truncated)
    });
    let splits: Vec<Value> = result.splits.iter().take(MAX_SPLITS).map(|s| split_json(index, s, &mut rows, &mut entries)).collect();
    json!({
        "status": "ok",
        "level": whole.as_ref().map(|w| w.1),
        "candidates": whole.as_ref().map(|w| w.0.clone()).unwrap_or_default(),
        "truncated": whole.as_ref().is_some_and(|w| w.2),
        "splits_status": match result.splits_status { SplitsStatus::NotNeeded => "not_needed", SplitsStatus::Ok => "ok", SplitsStatus::Capped => "capped" },
        "splits": splits,
        "splits_total": result.splits.len(),
        "entries": entries,
    })
}

/// The most splits that the answer carries. The count of all of them is in `splits_total`.
pub const MAX_SPLITS: usize = 10;

/// The most Bugis words that the answer of one searched word carries. The count of all of them is in `total_candidates`.
pub const SEARCH_LIMIT: usize = 100;

impl LatinIndex {
    fn evidence_of(&self, at: usize) -> EvidenceReading {
        let r = &self.rows[at];
        EvidenceReading {
            entry_id: r.row.entry_id.clone(),
            ordinal: r.row.ordinal as u32,
            latin: r.row.latin_raw.clone(),
            latin_confidence: r.confidence,
            lontara_status: r.status,
        }
    }
}

/// The Bugis words for one word of the person, by the meaning in `lang` ("id" or "en"). A word matches the glosses of the
/// lexicon as a whole word. When no gloss has it as a whole word, the glosses with the word inside a longer word are used and
/// the answer says `partial`. The words of entries that have the searched word as a whole item of their gloss ("mau" in "mau, ingin")
/// come first, then the words that have it only inside a phrase ("tidak mau"). Inside each group the order is the strength of the
/// evidence, nothing else. Everything is flagged:
/// the glosses are machine translations of the Dutch headword, and no person has audited the lexicon.
pub fn search_json(index: &LatinIndex, lang: &str, word: &str) -> Value {
    let hits = if lang == "id" { index.gloss_id.find(word) } else { index.gloss_en.find(word) };
    let readings: Vec<EvidenceReading> =
        hits.entries.iter().flat_map(|&e| index.entry_readings[e].iter().map(|&at| index.evidence_of(at))).collect();
    let mut rows: HashMap<(String, i32), ReadingRow> = HashMap::new();
    let mut entries: BTreeMap<String, Value> = BTreeMap::new();
    let exact: HashSet<String> = hits.exact.iter().map(|&e| index.rows[index.entry_readings[e][0]].row.entry_id.clone()).collect();
    let all = candidates_of(index, &readings, &mut rows, &mut entries, Some(&exact));
    let total = all.len();
    let mut shown: Vec<Value> = all.into_iter().take(SEARCH_LIMIT).collect();
    let mut used: BTreeMap<String, Value> = BTreeMap::new();
    for candidate in &mut shown {
        // The Lontara of the spelling, from the engine. A spelling that the engine cannot write has none, and the page says so.
        let lontara = candidate["latin"].as_str().and_then(|latin| encode(latin).lontara);
        candidate["lontara"] = json!(lontara);
        for evidence in candidate["evidence"].as_array().into_iter().flatten() {
            if let Some(id) = evidence["entry_id"].as_str() {
                if let Some(entry) = entries.get(id) {
                    used.insert(id.to_string(), entry.clone());
                }
            }
        }
    }
    json!({
        "input": word,
        "match": hits.kind.code(),
        "entries_found": hits.entries.len(),
        "candidates": shown,
        "total_candidates": total,
        "truncated": total > SEARCH_LIMIT,
        "tier": Tier::Flagged.code(),
        "entries": used,
    })
}