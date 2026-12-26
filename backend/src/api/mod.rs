use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

use crate::data::champions::ChampionCatalog;
use crate::domain::{
    Champion, DataMode, DraftEvaluation, DraftState, SeriesData, SeriesDossier, SeriesSummary,
};
use crate::engine::bayesian::evaluate_draft;
use crate::engine::fearless::{DraftError, apply_step, build_preset};
use crate::engine::telemetry::build_series_dossier;
use crate::grid::{GridClient, GridError};

#[derive(Clone)]
pub struct AppState {
    pub grid: Arc<dyn GridClient>,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
    code: &'static str,
}

pub enum ApiError {
    Grid(GridError),
    Draft(DraftError),
    BadRequest(String),
}

impl From<GridError> for ApiError {
    fn from(value: GridError) -> Self {
        Self::Grid(value)
    }
}

impl From<DraftError> for ApiError {
    fn from(value: DraftError) -> Self {
        Self::Draft(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::Grid(GridError::NotFound(id)) => (
                StatusCode::NOT_FOUND,
                "SERIES_NOT_FOUND",
                format!("Series not found: {id}"),
            ),
            ApiError::Grid(GridError::Upstream(msg)) => {
                (StatusCode::BAD_GATEWAY, "GRID_UPSTREAM_ERROR", msg)
            }
            ApiError::Grid(GridError::Parse(msg)) => {
                (StatusCode::BAD_GATEWAY, "GRID_PARSE_ERROR", msg)
            }
            ApiError::Draft(DraftError::FearlessLocked {
                champion,
                locked_in_game,
            }) => (
                StatusCode::BAD_REQUEST,
                "FEARLESS_LOCKED",
                format!("Champion '{champion}' is Fearless-locked from Game {locked_in_game}"),
            ),
            ApiError::Draft(DraftError::RoleConflict {
                champion,
                open_roles,
            }) => (
                StatusCode::BAD_REQUEST,
                "ROLE_CONFLICT",
                format!("Champion '{champion}' cannot fill any open role ({open_roles})"),
            ),
            ApiError::Draft(err) => (
                StatusCode::BAD_REQUEST,
                "INVALID_DRAFT_ACTION",
                err.to_string(),
            ),
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", msg),
        };
        (
            status,
            Json(ErrorBody {
                error: message,
                code,
            }),
        )
            .into_response()
    }
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub mode: DataMode,
    pub grid_endpoint: String,
    pub version: &'static str,
    pub series_count: usize,
    pub grid_error: Option<String>,
    pub champion_count: usize,
}

#[derive(Debug, Serialize)]
pub struct ChampionsResponse {
    pub count: usize,
    pub champions: Vec<Champion>,
}

#[derive(Debug, Serialize)]
pub struct SeriesListResponse {
    pub mode: DataMode,
    pub series: Vec<SeriesSummary>,
}

#[derive(Debug, Deserialize)]
pub struct SimulateStepRequest {
    pub state: DraftState,
    #[serde(default)]
    pub champion_id: Option<String>,
    #[serde(default)]
    pub auto_pick: bool,
}

#[derive(Debug, Serialize)]
pub struct SimulateStepResponse {
    pub state: DraftState,
    pub applied_champion: String,
    pub evaluation: DraftEvaluation,
}

#[derive(Debug, Deserialize)]
pub struct SimulateToEndRequest {
    pub state: DraftState,
}

#[derive(Debug, Serialize)]
pub struct SimulateToEndResponse {
    pub state: DraftState,
    /// Boards before each applied action, oldest first.
    pub history: Vec<DraftState>,
    pub evaluation: DraftEvaluation,
}

#[derive(Debug, Serialize)]
pub struct PresetResponse {
    pub preset: String,
    pub state: DraftState,
    pub evaluation: DraftEvaluation,
}

pub fn build_router(state: AppState, web_dist_dir: Option<PathBuf>) -> Router {
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/champions", get(list_champions))
        .route("/api/series", get(list_series))
        .route("/api/series/{id}/dossier", get(series_dossier))
        .route("/api/draft/preset/{series_id}/{preset}", get(draft_preset))
        .route("/api/draft/evaluate", post(draft_evaluate))
        .route("/api/draft/simulate-step", post(draft_simulate_step))
        .route("/api/draft/simulate-to-end", post(draft_simulate_to_end))
        .with_state(state);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let router = if let Some(dir) = web_dist_dir {
        let index = dir.join("index.html");
        let service = ServeDir::new(dir).fallback(ServeFile::new(index));
        api.fallback_service(service)
    } else {
        api
    };

    router.layer(cors)
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    let (status, series_count, grid_error) = match state.grid.list_series().await {
        Ok(series) => ("ok", series.len(), None),
        Err(err) => ("degraded", 0, Some(err.to_string())),
    };
    Json(HealthResponse {
        status,
        mode: state.grid.mode(),
        grid_endpoint: state.grid.endpoint().to_string(),
        version: env!("CARGO_PKG_VERSION"),
        series_count,
        grid_error,
        champion_count: ChampionCatalog::global().all().len(),
    })
}

async fn list_champions() -> Json<ChampionsResponse> {
    let champions = ChampionCatalog::global().all().to_vec();
    Json(ChampionsResponse {
        count: champions.len(),
        champions,
    })
}

async fn list_series(State(state): State<AppState>) -> Result<Json<SeriesListResponse>, ApiError> {
    let series = state.grid.list_series().await?;
    Ok(Json(SeriesListResponse {
        mode: state.grid.mode(),
        series,
    }))
}

async fn series_dossier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SeriesDossier>, ApiError> {
    let series = state.grid.get_series(&id).await?;
    let dossier = build_series_dossier(&series, state.grid.mode());
    Ok(Json(dossier))
}

async fn draft_preset(
    State(state): State<AppState>,
    Path((series_id, preset)): Path<(String, String)>,
) -> Result<Json<PresetResponse>, ApiError> {
    let series = state.grid.get_series(&series_id).await?;
    let draft_state = build_preset(&series, &preset);
    let evaluation = evaluate_draft(&draft_state, Some(&series))?;
    Ok(Json(PresetResponse {
        preset,
        state: draft_state,
        evaluation,
    }))
}

/// Rosters for a board. A draft stays playable when GRID is down, with a warning attached.
struct Rosters {
    series: Option<SeriesData>,
    error: Option<String>,
}

impl Rosters {
    fn evaluate(&self, state: &DraftState) -> Result<DraftEvaluation, DraftError> {
        let mut evaluation = evaluate_draft(state, self.series.as_ref())?;
        if let Some(error) = &self.error {
            evaluation.data_warning = Some(format!(
                "Rosters did not load, so mastery and pool squeeze are left out. {error}"
            ));
        }
        Ok(evaluation)
    }
}

async fn load_rosters(state: &AppState, draft: &DraftState) -> Rosters {
    match state.grid.get_series(&draft.series_id).await {
        Ok(series) => Rosters {
            series: Some(series),
            error: None,
        },
        Err(err) => {
            tracing::warn!(series = %draft.series_id, %err, "scoring without rosters");
            Rosters {
                series: None,
                error: Some(err.to_string()),
            }
        }
    }
}

async fn draft_evaluate(
    State(state): State<AppState>,
    Json(draft_state): Json<DraftState>,
) -> Result<Json<DraftEvaluation>, ApiError> {
    let rosters = load_rosters(&state, &draft_state).await;
    let evaluation = rosters.evaluate(&draft_state)?;
    Ok(Json(evaluation))
}

async fn draft_simulate_step(
    State(state): State<AppState>,
    Json(req): Json<SimulateStepRequest>,
) -> Result<Json<SimulateStepResponse>, ApiError> {
    let rosters = load_rosters(&state, &req.state).await;

    let chosen_id = match req.champion_id.as_deref().map(str::trim) {
        Some(id) if !id.is_empty() && !req.auto_pick => id.to_ascii_lowercase(),
        _ => {
            let eval = rosters.evaluate(&req.state)?;
            eval.recommendations
                .first()
                .map(|r| r.champion_id.clone())
                .ok_or_else(|| {
                    ApiError::BadRequest(
                        "No legal recommendations available (draft complete?)".into(),
                    )
                })?
        }
    };

    let updated_state = apply_step(&req.state, &chosen_id)?;
    let evaluation = rosters.evaluate(&updated_state)?;
    Ok(Json(SimulateStepResponse {
        state: updated_state,
        applied_champion: chosen_id,
        evaluation,
    }))
}

async fn draft_simulate_to_end(
    State(state): State<AppState>,
    Json(req): Json<SimulateToEndRequest>,
) -> Result<Json<SimulateToEndResponse>, ApiError> {
    let rosters = load_rosters(&state, &req.state).await;
    let mut board = req.state;
    let mut history = Vec::new();
    let mut evaluation = rosters.evaluate(&board)?;
    while let Some(top) = evaluation.recommendations.first() {
        let next = apply_step(&board, &top.champion_id)?;
        evaluation = rosters.evaluate(&next)?;
        history.push(std::mem::replace(&mut board, next));
    }
    Ok(Json(SimulateToEndResponse {
        state: board,
        history,
        evaluation,
    }))
}
