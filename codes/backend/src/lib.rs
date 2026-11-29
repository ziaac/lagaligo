//! backrust: thin HTTP layer over the orthography engine.

pub mod api;
pub mod import;
pub mod lexicon;
pub mod manuscript;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub build_id: String,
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
                }),
            )
        }
    }
}
