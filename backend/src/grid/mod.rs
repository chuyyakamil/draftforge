pub mod fixture;
pub mod graphql;
pub mod live;

use std::sync::Arc;

use async_trait::async_trait;
use thiserror::Error;

use crate::domain::{DataMode, SeriesData, SeriesSummary};
use crate::grid::fixture::FixtureGridClient;
use crate::grid::live::LiveGridClient;

pub const DEFAULT_GRID_CENTRAL_DATA_URL: &str = "https://api-op.grid.gg/central-data/graphql";
pub const DEFAULT_GRID_SERIES_STATE_URL: &str =
    "https://api-op.grid.gg/live-data-feed/series-state/graphql";

#[derive(Debug, Error)]
pub enum GridError {
    #[error("series not found: {0}")]
    NotFound(String),
    #[error("GRID upstream request failed: {0}")]
    Upstream(String),
    #[error("GRID response parse error: {0}")]
    Parse(String),
}

#[async_trait]
pub trait GridClient: Send + Sync {
    fn mode(&self) -> DataMode;
    fn endpoint(&self) -> &str;
    async fn list_series(&self) -> Result<Vec<SeriesSummary>, GridError>;
    async fn get_series(&self, id: &str) -> Result<SeriesData, GridError>;
}

pub fn build_grid_client_from_env() -> Arc<dyn GridClient> {
    match std::env::var("GRID_API_KEY") {
        Ok(key) if !key.trim().is_empty() => {
            let central_url = std::env::var("GRID_CENTRAL_DATA_URL")
                .unwrap_or_else(|_| DEFAULT_GRID_CENTRAL_DATA_URL.to_string());
            let state_url = std::env::var("GRID_SERIES_STATE_URL")
                .unwrap_or_else(|_| DEFAULT_GRID_SERIES_STATE_URL.to_string());
            Arc::new(LiveGridClient::new(
                key.trim().to_string(),
                central_url,
                state_url,
            ))
        }
        _ => Arc::new(FixtureGridClient::new()),
    }
}
