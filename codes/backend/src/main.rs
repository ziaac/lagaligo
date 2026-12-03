use std::{env, process::ExitCode, time::Duration};

use lagaligo_backend::import::{ImportError, run_import_file};
use lagaligo_backend::feedback::HashKey;
use lagaligo_backend::letters::{self, LettersState};
use lagaligo_backend::volume::{self, PageContent, Volume};
use lagaligo_backend::{AppState, BUILD_ID_FILE, migrate, pick_build_id, router};
use sqlx::postgres::PgPoolOptions;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

const CONNECT_ATTEMPTS: u32 = 10;
const CONNECT_PAUSE: Duration = Duration::from_secs(3);

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    // `lagaligo-backend healthcheck` is used by the container HEALTHCHECK (no curl in the image).
    if env::args().nth(1).as_deref() == Some("healthcheck") {
        return healthcheck(port).await;
    }

    let Ok(database_url) = env::var("DATABASE_URL") else {
        // Log the variable name only, never a value.
        tracing::error!("environment variable DATABASE_URL is not set");
        return ExitCode::FAILURE;
    };
    let build_id = pick_build_id(
        env::var("BUILD_ID").ok().as_deref(),
        std::fs::read_to_string(BUILD_ID_FILE).ok().as_deref(),
    );

    let pool = match connect_with_retry(&database_url).await {
        Some(pool) => pool,
        None => return ExitCode::FAILURE,
    };

    if let Err(err) = migrate(&pool).await {
        tracing::error!(error = %err, "migrations failed");
        return ExitCode::FAILURE;
    }

    // The import is safe to run again: with the same file and the same engine data it writes nothing.
    // A failed import is logged and the service still starts, without evidence. GET /api/health shows the counts.
    if env::var("LEXICON_AUTO_IMPORT").map(|v| v == "true").unwrap_or(false) {
        let file = env::var("LEXICON_FILE").unwrap_or_else(|_| "/app/data/lexicon.jsonl".to_string());
        match run_import_file(&pool, std::path::Path::new(&file), false).await {
            Ok(report) => tracing::info!(
                status = ?report.status, entries = report.entries, readings = report.readings,
                hard_mismatches = report.hard_mismatches, "lexicon import finished"
            ),
            Err(ImportError::LockHeld) => tracing::info!("another instance is importing the lexicon, skipped"),
            Err(error) => tracing::error!(error = %error, "lexicon import failed, starting without a fresh lexicon"),
        }
    }

    // The demo page. A missing or invalid page never stops the service. Every problem is logged, and
    // GET /api/health shows the status.
    let manuscript_dir = env::var("MANUSCRIPT_DIR").unwrap_or_else(|_| "/app/data/manuscript".to_string());
    let manuscript = volume::load(std::path::Path::new(&manuscript_dir));
    log_manuscript(&manuscript);
    let english_dir = env::var("VERSES_EN_DIR").unwrap_or_else(|_| "/app/data/verses-en".to_string());
    let english = lagaligo_backend::verses_en::load(std::path::Path::new(&english_dir), &manuscript);
    for problem in &english.problems {
        tracing::warn!(problem = %problem, "English of the verses not used");
    }
    tracing::info!(pages = english.pages.len(), problems = english.problems.len(), "English of the verses loaded");
    let letters_dir = env::var("LETTERS_DIR").unwrap_or_else(|_| "/app/data/letters".to_string());
    let letters = letters::load(std::path::Path::new(&letters_dir));
    log_letters(&letters);

    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => l,
        Err(err) => {
            tracing::error!(error = %err, port, "could not bind port");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(port, build_id = %build_id, "backrust listening");

    // The secret of the feedback address hash. Only its presence and length are logged, never the value.
    let feedback_key = match env::var("FEEDBACK_HASH_SECRET").ok().filter(|v| !v.trim().is_empty()) {
        Some(secret) => {
            if secret.len() < 32 {
                tracing::warn!(length = secret.len(), "FEEDBACK_HASH_SECRET is shorter than 32 bytes");
            }
            HashKey::new(secret.into_bytes())
        }
        None => {
            tracing::warn!("FEEDBACK_HASH_SECRET is not set, a random secret is used and feedback limits reset at restart");
            HashKey::random()
        }
    };
    let trust_client_addr = env::var("TRUST_CLIENT_ADDR").map(|v| v == "true").unwrap_or(false);
    tracing::info!(trust_client_addr, "feedback client address source");

    let app = router(AppState::new(pool, build_id).with_manuscript(manuscript).with_english(english).with_letters(letters).with_feedback(feedback_key, trust_client_addr));
    if let Err(err) = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        tracing::error!(error = %err, "server stopped with an error");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Bounded retry for start-up only. Every pause is logged.
async fn connect_with_retry(database_url: &str) -> Option<sqlx::PgPool> {
    for attempt in 1..=CONNECT_ATTEMPTS {
        match PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(5))
            .connect(database_url)
            .await
        {
            Ok(pool) => return Some(pool),
            Err(err) => {
                tracing::warn!(attempt, max = CONNECT_ATTEMPTS, error = %err, "database not reachable, will retry");
                if attempt < CONNECT_ATTEMPTS {
                    tokio::time::sleep(CONNECT_PAUSE).await;
                }
            }
        }
    }
    tracing::error!(attempts = CONNECT_ATTEMPTS, "giving up on the database");
    None
}

async fn healthcheck(port: u16) -> ExitCode {
    let result = async {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await?;
        stream
            .write_all(b"GET /api/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        let mut buf = String::new();
        stream.read_to_string(&mut buf).await?;
        Ok::<_, std::io::Error>(buf)
    };
    match tokio::time::timeout(Duration::from_secs(4), result).await {
        Ok(Ok(body)) if body.starts_with("HTTP/1.1 200") => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

/// What was loaded for the letters and sounds page, or why it is not available. Problems are named, never skipped.
fn log_letters(state: &LettersState) {
    match state {
        LettersState::Valid(loaded) => {
            tracing::info!(clips = loaded.clips.len(), "letters and clips loaded");
            for problem in &loaded.problems {
                tracing::error!(problem = %problem, "a clip of the letters page is not available");
            }
        }
        LettersState::Absent { reason } => tracing::warn!(reason = %reason, "no letters and clips, the letters page is unavailable"),
        LettersState::Invalid { problems } => {
            for problem in problems {
                tracing::error!(problem = %problem, "the letters manifest is invalid");
            }
            tracing::error!(count = problems.len(), "the letters manifest is invalid, the letters page is unavailable");
        }
    }
}

/// What was loaded of the volume. Every invalid page and every problem is named. A page without text is counted, not hidden.
fn log_manuscript(volume: &Volume) {
    match volume {
        Volume::Valid { pages, problems } => {
            let (text, no_text, invalid, checked) = volume::counts(volume);
            tracing::info!(pages = pages.len(), text, no_text, invalid, checked, "manuscript volume loaded");
            for page in pages {
                match &page.content {
                    PageContent::Text(loaded) => {
                        for warning in &loaded.warnings {
                            tracing::warn!(page = page.n, problem = %warning, "manuscript page warning");
                        }
                        if let lagaligo_backend::verses::VersesState::Absent = loaded.verses {
                            tracing::warn!(page = page.n, "no verses file, this page shows no edition translation");
                        }
                    }
                    PageContent::NoText { reason, .. } => tracing::info!(page = page.n, reason = %reason, "page without text, the scan is shown alone"),
                    PageContent::Invalid(_) => tracing::error!(page = page.n, "manuscript page is invalid and is not shown"),
                }
            }
            for problem in problems {
                tracing::error!(problem = %problem, "manuscript page problem");
            }
        }
        Volume::Absent { reason } => tracing::warn!(reason = %reason, "no manuscript, the viewer is unavailable"),
        Volume::Invalid(problems) => {
            for problem in problems {
                tracing::error!(problem = %problem, "manuscript index is invalid");
            }
            tracing::error!(count = problems.len(), "manuscript index is invalid, the viewer is unavailable");
        }
    }
}
