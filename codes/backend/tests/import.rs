//! The lexicon import against a real PostgreSQL. Every test uses its own throwaway database, dropped at the end.

mod common;

use common::{FIXTURE, TestDb};
use lagaligo_backend::import::{ImportError, ImportStatus, LOCK_KEY, run_import_text};
use sqlx::{Connection, Row};

#[tokio::test]
async fn the_first_import_loads_everything_and_the_counts_are_read_back() {
    let db = TestDb::create().await;
    let report = run_import_text(&db.pool, FIXTURE, "hash-1", false).await.expect("import");
    assert_eq!(report.status, ImportStatus::Imported);
    assert_eq!((report.entries, report.readings), (10, 17));
    // read back from the database, not from the report
    assert_eq!(db.count("lexicon_entries").await, 10);
    assert_eq!(db.count("lexicon_readings").await, 17);
    assert_eq!(db.count("lexicon_import_runs").await, 1);
    let run = sqlx::query("SELECT file_sha256, entries, readings FROM lexicon_import_runs").fetch_one(&db.pool).await.unwrap();
    assert_eq!(run.get::<String, _>("file_sha256"), "hash-1");
    assert_eq!((run.get::<i32, _>("entries"), run.get::<i32, _>("readings")), (10, 17));
    db.cleanup().await;
}

#[tokio::test]
async fn running_the_same_import_again_changes_nothing() {
    let db = TestDb::create().await;
    run_import_text(&db.pool, FIXTURE, "hash-1", false).await.expect("first");
    let before = db.lexicon_checksum().await;
    let second = run_import_text(&db.pool, FIXTURE, "hash-1", false).await.expect("second");
    assert_eq!(second.status, ImportStatus::Unchanged);
    assert_eq!(db.lexicon_checksum().await, before);
    assert_eq!(db.count("lexicon_import_runs").await, 1, "an unchanged import writes no run record");
    db.cleanup().await;
}

#[tokio::test]
async fn a_forced_import_rewrites_the_rows_to_the_same_state() {
    let db = TestDb::create().await;
    run_import_text(&db.pool, FIXTURE, "hash-1", false).await.expect("first");
    let before = db.lexicon_checksum().await;
    let forced = run_import_text(&db.pool, FIXTURE, "hash-1", true).await.expect("forced");
    assert_eq!(forced.status, ImportStatus::Imported);
    assert_eq!(db.lexicon_checksum().await, before, "same file, same state");
    assert_eq!(db.count("lexicon_import_runs").await, 2);
    db.cleanup().await;
}

#[tokio::test]
async fn a_changed_file_updates_adds_and_removes_rows() {
    let db = TestDb::with_fixture().await;
    let mut lines: Vec<String> = FIXTURE.lines().map(str::to_string).collect();
    // remove Aalbes, change the English gloss of Aal, add a new entry
    lines.retain(|l| !l.contains("\"kb_0002_L_002\""));
    for l in lines.iter_mut() {
        if l.contains("\"kb_0002_L_001\"") {
            *l = l.replace("\"gloss_en\":\"eel\"", "\"gloss_en\":\"European eel\"");
        }
    }
    lines.push(r#"{"id":"kb_new_1","printed_page":999,"headword_nl":"Nieuw","gloss_en":"new","gloss_id":"baru","gloss_unsure":false,"final_status":"agree","readings":[{"latin":"ka","latin_confidence":"high","lontara":"ᨀ","lontara_status":"agree","lontara_confidence":"high"}]}"#.to_string());
    let changed = lines.join("\n") + "\n";

    let report = run_import_text(&db.pool, &changed, "hash-2", false).await.expect("import changed file");
    assert_eq!(report.status, ImportStatus::Imported);
    assert_eq!((report.entries, report.readings), (10, 17), "one removed (1 reading), one added (1 reading)");
    let gloss: String = sqlx::query_scalar("SELECT gloss_en FROM lexicon_entries WHERE id = 'kb_0002_L_001'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(gloss, "European eel");
    let removed: i64 = sqlx::query_scalar("SELECT count(*) FROM lexicon_entries WHERE id = 'kb_0002_L_002'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(removed, 0);
    let orphans: i64 = sqlx::query_scalar("SELECT count(*) FROM lexicon_readings WHERE entry_id = 'kb_0002_L_002'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(orphans, 0, "the readings of a removed entry are removed with it");
    let added: i64 = sqlx::query_scalar("SELECT count(*) FROM lexicon_readings WHERE entry_id = 'kb_new_1'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(added, 1);
    db.cleanup().await;
}

#[tokio::test]
async fn an_invalid_line_stops_the_import_and_every_invalid_line_is_named() {
    let db = TestDb::with_fixture().await;
    let before = db.lexicon_checksum().await;
    let runs_before = db.count("lexicon_import_runs").await;
    let bad = format!("{FIXTURE}this is not json\n\n{{\"id\":\"x\"}}\n");
    let lines = FIXTURE.lines().count();
    match run_import_text(&db.pool, &bad, "hash-3", false).await {
        Err(ImportError::Invalid(invalid)) => {
            let numbers: Vec<usize> = invalid.iter().map(|i| i.line).collect();
            assert_eq!(numbers, vec![lines + 1, lines + 2, lines + 3]);
        }
        other => panic!("expected the invalid lines, got {other:?}"),
    }
    assert_eq!(db.lexicon_checksum().await, before, "nothing was written");
    assert_eq!(db.count("lexicon_import_runs").await, runs_before);
    db.cleanup().await;
}

#[tokio::test]
async fn an_empty_file_is_refused_and_does_not_wipe_the_lexicon() {
    let db = TestDb::with_fixture().await;
    let before = db.lexicon_checksum().await;
    assert!(matches!(run_import_text(&db.pool, "", "empty", false).await, Err(ImportError::Invalid(_))));
    assert_eq!(db.lexicon_checksum().await, before);
    assert_eq!(db.count("lexicon_entries").await, 10);
    db.cleanup().await;
}

#[tokio::test]
async fn entries_without_readings_or_gloss_are_kept_and_nothing_is_invented() {
    let db = TestDb::with_fixture().await;
    let no_readings = sqlx::query("SELECT reading_count, gloss_en, gloss_id FROM lexicon_entries WHERE id = 'kb_0021_L_022'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(no_readings.get::<i32, _>("reading_count"), 0);
    assert_eq!(db.count("lexicon_readings WHERE entry_id = 'kb_0021_L_022'").await, 0);
    assert!(no_readings.get::<Option<String>, _>("gloss_en").is_some(), "this entry has a gloss");

    let no_gloss = sqlx::query("SELECT gloss_en, gloss_id, gloss_unsure FROM lexicon_entries WHERE id = 'kb_0008_R_003'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(no_gloss.get::<Option<String>, _>("gloss_en"), None);
    assert_eq!(no_gloss.get::<Option<String>, _>("gloss_id"), None);
    db.cleanup().await;
}

#[tokio::test]
async fn the_columns_derived_by_the_engine_are_stored_with_their_reasons() {
    let db = TestDb::with_fixture().await;
    // Aal: lêñroñg
    let aal = sqlx::query("SELECT latin_norm, lontara_engine, engine_note, engine_matches_stored, stored_among_outcomes, lontara_outcomes FROM lexicon_readings WHERE entry_id = 'kb_0002_L_001'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(aal.get::<Option<String>, _>("latin_norm").as_deref(), Some("l\u{ea}nr\u{f4}ng"));
    assert_eq!(aal.get::<Option<String>, _>("lontara_engine").as_deref(), Some("\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}"));
    assert_eq!(aal.get::<String, _>("engine_note"), "ok");
    assert_eq!(aal.get::<Option<bool>, _>("engine_matches_stored"), Some(true));
    assert!(aal.get::<Vec<String>, _>("lontara_outcomes").contains(&"\u{1a12}\u{1a19}\u{1a0b}\u{1a1a}".to_string()));

    // a reading whose Lontara was not read still gets the Lontara of its Latin, and no comparison
    let missing = sqlx::query("SELECT lontara, lontara_engine, engine_matches_stored, stored_among_outcomes FROM lexicon_readings WHERE entry_id = 'kb_0003_L_007' AND ordinal = 0")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(missing.get::<Option<String>, _>("lontara"), None);
    assert!(missing.get::<Option<String>, _>("lontara_engine").is_some());
    assert_eq!(missing.get::<Option<bool>, _>("engine_matches_stored"), None);
    assert_eq!(missing.get::<Option<bool>, _>("stored_among_outcomes"), None);

    // a reading with a piece that has no rule is kept, with the reason
    let synthetic = sqlx::query("SELECT latin_raw, latin_norm, engine_note, lontara_outcomes FROM lexicon_readings WHERE entry_id = 'test_synthetic_001'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(synthetic.get::<String, _>("latin_raw"), "fa");
    assert_eq!(synthetic.get::<Option<String>, _>("latin_norm"), None);
    assert_eq!(synthetic.get::<String, _>("engine_note"), "out_of_scope:unmapped_symbol");
    assert!(synthetic.get::<Vec<String>, _>("lontara_outcomes").is_empty());
    db.cleanup().await;
}

#[tokio::test]
async fn an_import_that_finds_the_lock_held_writes_nothing() {
    let db = TestDb::create().await;
    // another session holds the lock
    let mut holder = sqlx::PgConnection::connect(&db.url).await.expect("second connection");
    sqlx::query("SELECT pg_advisory_lock($1)").bind(LOCK_KEY).execute(&mut holder).await.unwrap();
    let result = run_import_text(&db.pool, FIXTURE, "hash-1", false).await;
    assert!(matches!(result, Err(ImportError::LockHeld)), "{result:?}");
    assert_eq!(db.count("lexicon_entries").await, 0);
    drop(holder);
    db.cleanup().await;
}

#[tokio::test]
async fn changed_engine_data_makes_the_next_import_rewrite_the_derived_columns() {
    let db = TestDb::with_fixture().await;
    // pretend that the last import was made with other engine data
    sqlx::query("UPDATE lexicon_import_runs SET engine_fingerprint = 'older engine data'").execute(&db.pool).await.unwrap();
    let report = run_import_text(&db.pool, FIXTURE, "fixture", false).await.expect("import");
    assert_eq!(report.status, ImportStatus::Imported, "not unchanged");
    let again = run_import_text(&db.pool, FIXTURE, "fixture", false).await.expect("import again");
    assert_eq!(again.status, ImportStatus::Unchanged);
    db.cleanup().await;
}
