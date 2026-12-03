//! backrust: thin HTTP layer over the orthography engine.

pub mod api;
pub mod feedback;
pub mod import;
pub mod latin_lookup;
pub mod letters;
pub mod lexicon;
pub mod manuscript;
pub mod marker;
pub mod verses;
pub mod verses_en;
pub mod viewer;
pub mod volume;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use std::sync::Arc;

use serde::Serialize;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub build_id: String,
    /// The demo page, loaded and validated at start. It never changes while the service runs.
    pub manuscript: Arc<volume::Volume>,
    /// Secret of the address hash of the feedback rate limit.
    pub feedback_key: feedback::HashKey,
    /// Read the client address from the header the frontend proxy sets. Only safe when the backend is reachable
    /// from the proxy alone.
    pub trust_client_addr: bool,
    /// The Latin index of the lexicon, built from the database on the first lookup (after the import).
    pub latin_index: Arc<tokio::sync::OnceCell<latin_lookup::LatinIndex>>,
    /// The syllables with their clips, loaded and checked at start. They never change while the service runs.
    pub letters: Arc<letters::LettersState>,
    /// The English of the verses (a machine translation of the Indonesian), checked at start against the verses served.
    pub english: Arc<verses_en::EnglishState>,
}

impl AppState {
    /// A state without a manuscript page (the page endpoints answer 503 `manuscript_absent`).
    pub fn new(pool: PgPool, build_id: String) -> AppState {
        AppState {
            pool,
            build_id,
            manuscript: Arc::new(volume::Volume::Absent { reason: "not loaded".to_string() }),
            feedback_key: feedback::HashKey::random(),
            trust_client_addr: false,
            latin_index: Arc::new(tokio::sync::OnceCell::new()),
            letters: Arc::new(letters::LettersState::Absent { reason: "not loaded".to_string() }),
            english: Arc::new(verses_en::EnglishState::default()),
        }
    }
    pub fn with_english(mut self, english: verses_en::EnglishState) -> AppState {
        self.english = Arc::new(english);
        self
    }

    pub fn with_letters(mut self, letters: letters::LettersState) -> AppState {
        self.letters = Arc::new(letters);
        self
    }

    pub fn with_feedback(mut self, key: feedback::HashKey, trust_client_addr: bool) -> AppState {
        self.feedback_key = key;
        self.trust_client_addr = trust_client_addr;
        self
    }

    /// A volume, or one page (`manuscript::load`) as a volume of one page.
    pub fn with_manuscript(mut self, manuscript: impl Into<volume::Volume>) -> AppState {
        self.manuscript = Arc::new(manuscript.into());
        self
    }
}

#[derive(Serialize)]
pub struct ManuscriptHealth {
    /// `ok`, `absent`, or `invalid`. The details of a problem are in the log, not in this answer.
    pub status: &'static str,
    /// The first page with text.
    pub page_id: Option<String>,
    /// Pages in the volume, pages with text, and pages that a person compared with the scan.
    pub pages: usize,
    pub pages_with_text: usize,
    pub pages_checked: usize,
}

#[derive(Serialize)]
pub struct LexiconCounts {
    pub entries: i64,
    pub readings: i64,
}

#[derive(Serialize)]
pub struct Health {
    pub status: &'static str,
    pub service_version: &'static str,
    pub engine_version: &'static str,
    pub build_id: String,
    /// Value of `schema_version` read from the `app_meta` table. Null when the database is down.
    pub schema_version: Option<String>,
    pub db: &'static str,
    /// Rows in the lexicon tables. Zero means that the lexicon is not imported, and decoding has no evidence.
    pub lexicon: Option<LexiconCounts>,
    pub manuscript: ManuscriptHealth,
}

/// Path of the file written at image build time from the repository `.git` data.
pub const BUILD_ID_FILE: &str = "/app/build_id";

/// Picks the build id. An explicit `BUILD_ID` wins, then the file written at build time.
/// Empty values count as unset. `dev` means the image carries no commit information.
pub fn pick_build_id(from_env: Option<&str>, from_file: Option<&str>) -> String {
    [from_env, from_file]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|value| !value.is_empty())
        .unwrap_or("dev")
        .to_string()
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/encode", post(api::encode_handler))
        .route("/api/decode", post(api::decode_handler))
        .route("/api/search", post(api::search_handler))
        .route("/api/letters", get(letters::letters_handler))
        .route("/api/letters/audio/{key}", get(letters::audio_handler))
        .route("/api/feedback", post(feedback::feedback_handler))
        .route("/api/manuscript", get(viewer::index_handler))
        .route("/api/manuscript/pages/{page_id}", get(viewer::page_handler))
        .route("/api/manuscript/pages/{page_id}/image", get(viewer::image_handler))
        .route("/api/manuscript/pages/{page_id}/text", get(viewer::text_handler))
        .route("/api/manuscript/pages/{page_id}/verses", get(viewer::verses_handler))
        .with_state(state)
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

async fn read_health(pool: &PgPool) -> Result<(String, i64, i64), sqlx::Error> {
    let schema_version = sqlx::query_scalar::<_, String>("SELECT value FROM app_meta WHERE key = $1")
        .bind("schema_version")
        .fetch_one(pool)
        .await?;
    let entries = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM lexicon_entries").fetch_one(pool).await?;
    let readings = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM lexicon_readings").fetch_one(pool).await?;
    Ok((schema_version, entries, readings))
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<Health>) {
    match read_health(&state.pool).await {
        Ok((schema_version, entries, readings)) => (
            StatusCode::OK,
            Json(Health {
                status: "ok",
                service_version: env!("CARGO_PKG_VERSION"),
                engine_version: lagaligo_engine::version(),
                build_id: state.build_id,
                schema_version: Some(schema_version),
                db: "ok",
                lexicon: Some(LexiconCounts { entries, readings }),
                manuscript: manuscript_health(&state.manuscript),
            }),
        ),
        Err(err) => {
            tracing::error!(error = %err, "health check could not read the database");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(Health {
                    status: "db_unavailable",
                    service_version: env!("CARGO_PKG_VERSION"),
                    engine_version: lagaligo_engine::version(),
                    build_id: state.build_id,
                    schema_version: None,
                    db: "unavailable",
                    lexicon: None,
                    manuscript: manuscript_health(&state.manuscript),
                }),
            )
        }
    }
}

fn manuscript_health(volume: &volume::Volume) -> ManuscriptHealth {
    let (text, _, _, checked) = volume::counts(volume);
    ManuscriptHealth {
        status: volume.status(),
        page_id: volume.first_text_page().map(|loaded| loaded.page.page_id.clone()),
        pages: volume.pages().len(),
        pages_with_text: text,
        pages_checked: checked,
    }
}
