use serde::Deserialize;
use url::Url;

use crate::error::AppError;
use crate::models::LibraryGameDto;

#[derive(Debug, Clone)]
pub struct SteamStorePrice {
    pub amount_cents: i64,
    pub discount_percent: i64,
}

#[derive(Clone)]
pub struct SteamClient {
    http: reqwest::Client,
}

impl SteamClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
        }
    }

    pub async fn get_owned_games(
        &self,
        steam_id: &str,
        api_key: &str,
    ) -> Result<Vec<LibraryGameDto>, AppError> {
        let url = Url::parse_with_params(
            "https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/",
            &[
                ("key", api_key.to_string()),
                ("steamid", steam_id.to_string()),
                ("include_appinfo", "true".to_string()),
                ("include_played_free_games", "true".to_string()),
                ("format", "json".to_string()),
            ],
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

        parse_owned_games(&text)
    }

    pub async fn get_store_price(&self, app_id: i64) -> Result<Option<SteamStorePrice>, AppError> {
        let url = Url::parse_with_params(
            "https://store.steampowered.com/api/appdetails",
            &[
                ("appids", app_id.to_string()),
                ("cc", "us".to_string()),
                ("filters", "price_overview".to_string()),
            ],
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

        parse_store_price(&text, app_id).map(Some)
    }
}

impl Default for SteamClient {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct OwnedGamesEnvelope {
    response: OwnedGamesResponse,
}

#[derive(Deserialize)]
struct OwnedGamesResponse {
    games: Option<Vec<OwnedGame>>,
}

#[derive(Deserialize)]
struct OwnedGame {
    appid: i64,
    name: Option<String>,
    playtime_forever: i64,
    img_icon_url: Option<String>,
}

pub fn parse_owned_games(json: &str) -> Result<Vec<LibraryGameDto>, AppError> {
    let envelope: OwnedGamesEnvelope =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;

    Ok(envelope
        .response
        .games
        .unwrap_or_default()
        .into_iter()
        .map(|game| LibraryGameDto {
            app_id: game.appid,
            title: game
                .name
                .unwrap_or_else(|| format!("Steam app {}", game.appid)),
            capsule_url: game.img_icon_url,
            playtime_forever_minutes: game.playtime_forever,
            achievement_unlocked: None,
            achievement_total: None,
            last_synced_iso: None,
        })
        .collect())
}

pub fn parse_store_price(json: &str, app_id: i64) -> Result<SteamStorePrice, AppError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    let app_key = app_id.to_string();
    let overview = value
        .get(&app_key)
        .and_then(|app| app.get("data"))
        .and_then(|data| data.get("price_overview"))
        .ok_or_else(|| AppError::Provider("Steam price overview missing".into()))?;

    Ok(SteamStorePrice {
        amount_cents: overview
            .get("final")
            .and_then(|value| value.as_i64())
            .unwrap_or(0),
        discount_percent: overview
            .get("discount_percent")
            .and_then(|value| value.as_i64())
            .unwrap_or(0),
    })
}
