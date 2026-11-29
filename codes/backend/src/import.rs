//! Importing the lexicon into PostgreSQL. Safe to run again.
//!
//! - One advisory lock, so two imports never overlap.
//! - The file is read and validated first. If any line is invalid, nothing is written and every invalid line is named.
//! - Everything is written in one transaction. The counts are read back inside it and compared with the file.
//! - Same file and same engine data as the last import, and the counts still match: nothing is written.
//! - All SQL uses bound values. The statements are built from typed values, never from the file text.

use std::fmt;
use std::path::Path;

use lagaligo_engine::MappingTable;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, QueryBuilder, Row};

use crate::lexicon::{self, Entry, InvalidLine, Reading};

/// Arbitrary constant that names this import in the database's advisory locks.
pub const LOCK_KEY: i64 = 0x6C61_6761_6C69_67;
/// Rows per statement. 1000 rows with 16 columns stay far below the limit of 65535 bound values.
const CHUNK: usize = 1000;

#[derive(Debug)]
pub enum ImportError {
    Io(String),
    /// The file has invalid lines. Nothing was written.
    Invalid(Vec<InvalidLine>),
    /// Another import holds the lock. Nothing was written.
    LockHeld,
    Db(sqlx::Error),
    /// The counts read back from the database differ from the file. The transaction was rolled back.
    CountMismatch { expected_entries: usize, found_entries: i64, expected_readings: usize, found_readings: i64 },
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Io(m) => write!(f, "cannot read the lexicon file: {m}"),
            ImportError::Invalid(lines) => {
                write!(f, "{} invalid line(s), nothing was written", lines.len())?;
                for l in lines.iter().take(20) {
                    write!(f, "\n  line {}: {}", l.line, l.reason)?;
                }
                if lines.len() > 20 {
                    write!(f, "\n  ... and {} more", lines.len() - 20)?;
                }
                Ok(())
            }
            ImportError::LockHeld => write!(f, "another import is running"),
            ImportError::Db(e) => write!(f, "database error: {e}"),
            ImportError::CountMismatch { expected_entries, found_entries, expected_readings, found_readings } => write!(
                f,
                "counts differ after writing: entries {found_entries} (expected {expected_entries}), readings {found_readings} (expected {expected_readings}); rolled back"
            ),
        }
    }
}

impl std::error::Error for ImportError {}

impl From<sqlx::Error> for ImportError {
    fn from(e: sqlx::Error) -> Self {
        ImportError::Db(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportStatus {
    /// Same file, same engine data, same counts: nothing was written.
    Unchanged,
    Imported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub status: ImportStatus,
    pub entries: usize,
    pub readings: usize,
    /// Stored Lontara is not one of the outcomes of the normalized Latin.
    pub hard_mismatches: usize,
    /// Stored Lontara differs from the best outcome.
    pub top_differs: usize,
    /// Readings with a piece that has no rule (no normalized form).
    pub unmapped_readings: usize,
    pub file_sha256: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex(Sha256::digest(bytes).as_slice())
}

/// Hash of the engine data that the derived columns depend on. A change makes the next import rewrite them.
pub fn engine_fingerprint() -> String {
    let source = format!("engine {}\n{}", lagaligo_engine::version(), MappingTable::embedded_source());
    sha256_hex(source.as_bytes())
}

pub async fn run_import_file(pool: &PgPool, path: &Path, force: bool) -> Result<ImportReport, ImportError> {
    let bytes = std::fs::read(path).map_err(|e| ImportError::Io(format!("{}: {e}", path.display())))?;
    let text = String::from_utf8(bytes.clone()).map_err(|e| ImportError::Io(format!("not valid UTF-8: {e}")))?;
    run_import_text(pool, &text, &sha256_hex(&bytes), force).await
}

pub async fn run_import_text(pool: &PgPool, text: &str, file_sha256: &str, force: bool) -> Result<ImportReport, ImportError> {
    let parsed = lexicon::parse(text, MappingTable::embedded());
    if !parsed.invalid.is_empty() {
        return Err(ImportError::Invalid(parsed.invalid));
    }
    if parsed.entries.is_empty() {
        // An empty file would delete the whole lexicon. That is never what an import means.
        return Err(ImportError::Invalid(vec![InvalidLine { line: 0, reason: "the file has no entries".to_string() }]));
    }
    let hard_mismatches = parsed.readings.iter().filter(|r| r.stored_among_outcomes == Some(false)).count();
    let top_differs = parsed.readings.iter().filter(|r| r.engine_matches_stored == Some(false)).count();
    let unmapped_readings = parsed.readings.iter().filter(|r| r.latin_norm.is_none()).count();
    let fingerprint = engine_fingerprint();
    let report = |status| ImportReport {
        status,
        entries: parsed.entries.len(),
        readings: parsed.readings.len(),
        hard_mismatches,
        top_differs,
        unmapped_readings,
        file_sha256: file_sha256.to_string(),
    };

    let mut tx = pool.begin().await?;
    let locked: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)").bind(LOCK_KEY).fetch_one(&mut *tx).await?;
    if !locked {
        return Err(ImportError::LockHeld);
    }

    if !force {
        let last = sqlx::query("SELECT file_sha256, engine_fingerprint, entries, readings FROM lexicon_import_runs ORDER BY id DESC LIMIT 1")
            .fetch_optional(&mut *tx)
            .await?;
        if let Some(row) = last {
            let same = row.try_get::<String, _>("file_sha256")? == file_sha256
                && row.try_get::<String, _>("engine_fingerprint")? == fingerprint;
            if same {
                let (entries, readings) = live_counts(&mut tx).await?;
                if entries == parsed.entries.len() as i64 && readings == parsed.readings.len() as i64 {
                    tx.rollback().await?;
                    return Ok(report(ImportStatus::Unchanged));
                }
            }
        }
    }

    // Entries that are no longer in the file are removed (their readings go with them).
    let ids: Vec<String> = parsed.entries.iter().map(|e| e.id.clone()).collect();
    sqlx::query("DELETE FROM lexicon_entries WHERE id <> ALL($1)").bind(&ids).execute(&mut *tx).await?;

    for chunk in parsed.entries.chunks(CHUNK) {
        upsert_entries(&mut tx, chunk).await?;
    }
    for (entries, readings) in chunks_by_entry(&parsed.entries, &parsed.readings) {
        let chunk_ids: Vec<String> = entries.iter().map(|e| e.id.clone()).collect();
        sqlx::query("DELETE FROM lexicon_readings WHERE entry_id = ANY($1)").bind(&chunk_ids).execute(&mut *tx).await?;
        insert_readings(&mut tx, readings).await?;
    }

    // Read back inside the transaction. A difference rolls everything back.
    let (found_entries, found_readings) = live_counts(&mut tx).await?;
    if found_entries != parsed.entries.len() as i64 || found_readings != parsed.readings.len() as i64 {
        let error = ImportError::CountMismatch {
            expected_entries: parsed.entries.len(),
            found_entries,
            expected_readings: parsed.readings.len(),
            found_readings,
        };
        tx.rollback().await?;
        return Err(error);
    }

    sqlx::query(
        "INSERT INTO lexicon_import_runs (file_sha256, engine_fingerprint, entries, readings, hard_mismatches, top_differs, unmapped_readings) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(file_sha256)
    .bind(&fingerprint)
    .bind(parsed.entries.len() as i32)
    .bind(parsed.readings.len() as i32)
    .bind(hard_mismatches as i32)
    .bind(top_differs as i32)
    .bind(unmapped_readings as i32)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    // And once more from the committed state, outside the transaction.
    let after: (i64, i64) = (
        sqlx::query_scalar("SELECT count(*) FROM lexicon_entries").fetch_one(pool).await?,
        sqlx::query_scalar("SELECT count(*) FROM lexicon_readings").fetch_one(pool).await?,
    );
    if after.0 != parsed.entries.len() as i64 || after.1 != parsed.readings.len() as i64 {
        return Err(ImportError::CountMismatch {
            expected_entries: parsed.entries.len(),
            found_entries: after.0,
            expected_readings: parsed.readings.len(),
            found_readings: after.1,
        });
    }
    Ok(report(ImportStatus::Imported))
}

async fn live_counts(tx: &mut sqlx::Transaction<'_, Postgres>) -> Result<(i64, i64), sqlx::Error> {
    let entries: i64 = sqlx::query_scalar("SELECT count(*) FROM lexicon_entries").fetch_one(&mut **tx).await?;
    let readings: i64 = sqlx::query_scalar("SELECT count(*) FROM lexicon_readings").fetch_one(&mut **tx).await?;
    Ok((entries, readings))
}

/// Groups readings by the chunk of entries they belong to. Readings are in entry order, as parsed.
fn chunks_by_entry<'a>(entries: &'a [Entry], readings: &'a [Reading]) -> Vec<(&'a [Entry], &'a [Reading])> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for chunk in entries.chunks(CHUNK) {
        let count: usize = chunk.iter().map(|e| e.reading_count as usize).sum();
        out.push((chunk, &readings[start..start + count]));
        start += count;
    }
    out
}

async fn upsert_entries(tx: &mut sqlx::Transaction<'_, Postgres>, entries: &[Entry]) -> Result<(), sqlx::Error> {
    if entries.is_empty() {
        return Ok(());
    }
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        "INSERT INTO lexicon_entries (id, printed_page, headword_nl, note, gloss_en, gloss_id, gloss_unsure, final_status, flags, reading_count) ",
    );
    builder.push_values(entries, |mut b, e| {
        b.push_bind(&e.id)
            .push_bind(e.printed_page)
            .push_bind(&e.headword_nl)
            .push_bind(&e.note)
            .push_bind(&e.gloss_en)
            .push_bind(&e.gloss_id)
            .push_bind(e.gloss_unsure)
            .push_bind(&e.final_status)
            .push_bind(&e.flags)
            .push_bind(e.reading_count);
    });
    builder.push(
        " ON CONFLICT (id) DO UPDATE SET printed_page = EXCLUDED.printed_page, headword_nl = EXCLUDED.headword_nl, \
         note = EXCLUDED.note, gloss_en = EXCLUDED.gloss_en, gloss_id = EXCLUDED.gloss_id, \
         gloss_unsure = EXCLUDED.gloss_unsure, final_status = EXCLUDED.final_status, flags = EXCLUDED.flags, \
         reading_count = EXCLUDED.reading_count",
    );
    builder.build().execute(&mut **tx).await?;
    Ok(())
}

async fn insert_readings(tx: &mut sqlx::Transaction<'_, Postgres>, readings: &[Reading]) -> Result<(), sqlx::Error> {
    if readings.is_empty() {
        return Ok(());
    }
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        "INSERT INTO lexicon_readings (entry_id, ordinal, variant, latin_raw, latin_norm, latin_confidence, latin_alternatives, \
         lontara, lontara_status, lontara_confidence, lontara_alternatives, lontara_engine, lontara_outcomes, engine_note, \
         engine_matches_stored, stored_among_outcomes) ",
    );
    builder.push_values(readings, |mut b, r| {
        b.push_bind(&r.entry_id)
            .push_bind(r.ordinal)
            .push_bind(r.variant)
            .push_bind(&r.latin_raw)
            .push_bind(&r.latin_norm)
            .push_bind(&r.latin_confidence)
            .push_bind(&r.latin_alternatives)
            .push_bind(&r.lontara)
            .push_bind(&r.lontara_status)
            .push_bind(&r.lontara_confidence)
            .push_bind(&r.lontara_alternatives)
            .push_bind(&r.lontara_engine)
            .push_bind(&r.lontara_outcomes)
            .push_bind(&r.engine_note)
            .push_bind(r.engine_matches_stored)
            .push_bind(r.stored_among_outcomes);
    });
    builder.build().execute(&mut **tx).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fingerprint_is_stable_and_has_the_length_of_a_sha256() {
        assert_eq!(engine_fingerprint(), engine_fingerprint());
        assert_eq!(engine_fingerprint().len(), 64);
    }

    #[test]
    fn hashing_matches_a_known_value() {
        // sha256 of "abc"
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
