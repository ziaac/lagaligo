//! Imports resources/lexicon/lexicon.jsonl into PostgreSQL. Safe to run again.
//!
//! Usage: import_lexicon [--file PATH] [--force]
//! DATABASE_URL comes from the environment. The default file is /app/data/lexicon.jsonl (the image).
//! Exit code 0: imported or unchanged. Exit code 1: failed, and nothing was written.

use std::path::PathBuf;
use std::process::ExitCode;

use lagaligo_backend::import::{ImportError, ImportStatus, run_import_file};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> ExitCode {
    let mut file = PathBuf::from("/app/data/lexicon.jsonl");
    let mut force = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--force" => force = true,
            "--file" => match args.next() {
                Some(path) => file = PathBuf::from(path),
                None => {
                    eprintln!("--file needs a path");
                    return ExitCode::FAILURE;
                }
            },
            other => {
                eprintln!("unknown argument {other}. Usage: import_lexicon [--file PATH] [--force]");
                return ExitCode::FAILURE;
            }
        }
    }

    let Ok(url) = std::env::var("DATABASE_URL") else {
        eprintln!("environment variable DATABASE_URL is not set");
        return ExitCode::FAILURE;
    };
    let pool = match PgPoolOptions::new().max_connections(2).connect(&url).await {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("cannot connect to the database: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = lagaligo_backend::migrate(&pool).await {
        eprintln!("migrations failed: {error}");
        return ExitCode::FAILURE;
    }

    match run_import_file(&pool, &file, force).await {
        Ok(report) => {
            let what = match report.status {
                ImportStatus::Unchanged => "unchanged (same file, same engine data, same counts)",
                ImportStatus::Imported => "imported",
            };
            println!("lexicon {what}");
            println!("  entries:                         {}", report.entries);
            println!("  readings:                        {}", report.readings);
            println!("  stored Lontara not an outcome:   {}", report.hard_mismatches);
            println!("  stored Lontara not the best one: {}", report.top_differs);
            println!("  readings without a rule:         {}", report.unmapped_readings);
            println!("  file sha256:                     {}", report.file_sha256);
            ExitCode::SUCCESS
        }
        Err(ImportError::LockHeld) => {
            eprintln!("another import is running, nothing was written");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("import failed: {error}");
            ExitCode::FAILURE
        }
    }
}
