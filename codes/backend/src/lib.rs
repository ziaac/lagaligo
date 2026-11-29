//! backrust: thin HTTP layer over the orthography engine.

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub build_id: String,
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
        .with_state(state)
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<Health>) {
    let read = sqlx::query_scalar::<_, String>("SELECT value FROM app_meta WHERE key = $1")
        .bind("schema_version")
        .fetch_one(&state.pool)
        .await;

    match read {
        Ok(schema_version) => (
            StatusCode::OK,
            Json(Health {
                status: "ok",
                service_version: env!("CARGO_PKG_VERSION"),
                engine_version: lagaligo_engine::version(),
                build_id: state.build_id,
                schema_version: Some(schema_version),
                db: "ok",
            }),
        ),
        Err(err) => {
            tracing::error!(error = %err, "health check could not read app_meta");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(Health {
                    status: "db_unavailable",
                    service_version: env!("CARGO_PKG_VERSION"),
                    engine_version: lagaligo_engine::version(),
                    build_id: state.build_id,
                    schema_version: None,
                    db: "unavailable",
                }),
            )
        }
    }
}
