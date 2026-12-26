use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;

use crate::domain::{DataMode, SeriesData, SeriesSummary};
use crate::grid::graphql::{
    GraphQlRequest, build_series_list_request, build_series_state_request,
    parse_series_list_response, parse_series_state_response,
};
use crate::grid::{GridClient, GridError};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);
// Every pick re-reads its series, so a short cache keeps a draft inside the GRID rate limit.
const CACHE_TTL: Duration = Duration::from_secs(30);

pub struct LiveGridClient {
    http: reqwest::Client,
    api_key: String,
    central_data_url: String,
    series_state_url: String,
    responses: Mutex<HashMap<String, (Instant, String)>>,
}

impl LiveGridClient {
    pub fn new(api_key: String, central_data_url: String, series_state_url: String) -> Self {
        Self::with_timeout(api_key, central_data_url, series_state_url, REQUEST_TIMEOUT)
    }

    pub fn with_timeout(
        api_key: String,
        central_data_url: String,
        series_state_url: String,
        timeout: Duration,
    ) -> Self {
        let http = reqwest::Client::builder()
            .user_agent("DraftForge/0.1.0 (Cloud9xJetBrains)")
            .timeout(timeout)
            .build()
            .expect("reqwest client with static options");

        Self {
            http,
            api_key,
            central_data_url,
            series_state_url,
            responses: Mutex::new(HashMap::new()),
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
            .map_err(request_error)?;

        let status = resp.status();
        let text = resp.text().await.map_err(request_error)?;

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

impl LiveGridClient {
    async fn cached<T>(
        &self,
        key: &str,
        url: &str,
        body: &GraphQlRequest,
        parse: fn(&str) -> Result<T, GridError>,
    ) -> Result<T, GridError> {
        let fresh = {
            let responses = self.responses.lock().unwrap();
            responses
                .get(key)
                .filter(|(at, _)| at.elapsed() < CACHE_TTL)
                .map(|(_, raw)| raw.clone())
        };
        if let Some(raw) = fresh {
            return parse(&raw);
        }
        let raw = self.post_graphql(url, body).await?;
        let parsed = parse(&raw)?;
        let mut responses = self.responses.lock().unwrap();
        responses.retain(|_, (at, _)| at.elapsed() < CACHE_TTL);
        responses.insert(key.to_string(), (Instant::now(), raw));
        Ok(parsed)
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
        let url = &self.central_data_url;
        self.cached("list", url, &payload, parse_series_list_response)
            .await
    }

    async fn get_series(&self, id: &str) -> Result<SeriesData, GridError> {
        let payload = build_series_state_request(id);
        let key = format!("series:{id}");
        let url = &self.series_state_url;
        self.cached(&key, url, &payload, parse_series_state_response)
            .await
    }
}

fn request_error(err: reqwest::Error) -> GridError {
    GridError::Upstream(if err.is_timeout() {
        "GRID did not answer in time".to_string()
    } else {
        err.without_url().to_string()
    })
}
