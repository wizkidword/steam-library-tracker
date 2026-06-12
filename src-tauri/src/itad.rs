use serde::Deserialize;
use url::Url;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct ItadLookup {
    pub found: bool,
    pub game_id: Option<String>,
    pub title: Option<String>,
}

#[derive(Clone)]
pub struct ItadClient {
    http: reqwest::Client,
}

impl ItadClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
        }
    }

    pub async fn lookup_by_steam_appid(
        &self,
        app_id: i64,
        api_key: &str,
    ) -> Result<ItadLookup, AppError> {
        let url = Url::parse_with_params(
            "https://api.isthereanydeal.com/games/lookup/v1",
            &[("appid", app_id.to_string()), ("key", api_key.to_string())],
        )
        .map_err(|error| AppError::Provider(error.to_string()))?;

        let text = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?
            .text()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?;

        parse_lookup_response(&text)
    }
}

impl Default for ItadClient {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct LookupResponse {
    found: bool,
    game: Option<LookupGame>,
}

#[derive(Deserialize)]
struct LookupGame {
    id: String,
    title: String,
}

pub fn parse_lookup_response(json: &str) -> Result<ItadLookup, AppError> {
    let response: LookupResponse =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    Ok(ItadLookup {
        found: response.found,
        game_id: response.game.as_ref().map(|game| game.id.clone()),
        title: response.game.map(|game| game.title),
    })
}
