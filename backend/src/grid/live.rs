use async_trait::async_trait;

use crate::domain::{DataMode, SeriesData, SeriesSummary};
use crate::grid::graphql::{
    build_series_list_request, build_series_state_request, parse_series_list_response,
    parse_series_state_response,
};
use crate::grid::{GridClient, GridError};

pub struct LiveGridClient {
    http: reqwest::Client,
    api_key: String,
    central_data_url: String,
    series_state_url: String,
}

impl LiveGridClient {
    pub fn new(api_key: String, central_data_url: String, series_state_url: String) -> Self {
        let http = reqwest::Client::builder()
            .user_agent("DraftForge/0.1.0 (Cloud9xJetBrains)")
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            http,
            api_key,
            central_data_url,
            series_state_url,
        }
    }

    async fn post_graphql(
        &self,
        url: &str,
        body: &impl serde::Serialize,
    ) -> Result<String, GridError> {
        let resp = self
            .http
            .post(url)
            .header("x-api-key", &self.api_key)
            .header("content-type", "application/json")
            .json(body)
            .send()
            .await
            .map_err(|e| GridError::Upstream(e.to_string()))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| GridError::Upstream(e.to_string()))?;

        if !status.is_success() {
            return Err(GridError::Upstream(format!(
                "HTTP {}: {}",
                status.as_u16(),
                text.chars().take(240).collect::<String>()
            )));
        }

        Ok(text)
    }
}

#[async_trait]
impl GridClient for LiveGridClient {
    fn mode(&self) -> DataMode {
        DataMode::LiveGrid
    }

    fn endpoint(&self) -> &str {
        &self.central_data_url
    }

    async fn list_series(&self) -> Result<Vec<SeriesSummary>, GridError> {
        let payload = build_series_list_request(12);
        let raw = self.post_graphql(&self.central_data_url, &payload).await?;
        parse_series_list_response(&raw)
    }

    async fn get_series(&self, id: &str) -> Result<SeriesData, GridError> {
        let payload = build_series_state_request(id);
        let raw = self.post_graphql(&self.series_state_url, &payload).await?;
        parse_series_state_response(&raw)
    }
}
