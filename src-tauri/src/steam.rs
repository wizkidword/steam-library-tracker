use serde::Deserialize;
use url::Url;

use crate::error::AppError;
use crate::models::{AchievementSummaryDto, LibraryGameDto, StatSnapshotDto};

#[derive(Debug, Clone)]
pub struct SteamStorePrice {
    pub amount_cents: i64,
    pub discount_percent: i64,
}

#[derive(Debug, Clone)]
pub struct SteamWishlistItem {
    pub app_id: i64,
    pub title: String,
    pub capsule_url: Option<String>,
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

        match parse_store_price(&text, app_id) {
            Ok(price) => Ok(Some(price)),
            Err(AppError::Provider(message)) if message.contains("missing") => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub async fn get_wishlist(&self, steam_id: &str) -> Result<Vec<SteamWishlistItem>, AppError> {
        let mut wishlist = Vec::new();

        for page in 0..50 {
            let url = format!(
                "https://store.steampowered.com/wishlist/profiles/{}/wishlistdata/?p={}",
                steam_id, page
            );
            let text = self
                .http
                .get(url)
                .send()
                .await
                .map_err(|error| AppError::Provider(error.to_string()))?
                .text()
                .await
                .map_err(|error| AppError::Provider(error.to_string()))?;
            let page_items = parse_wishlist(&text)?;

            if page_items.is_empty() {
                break;
            }

            wishlist.extend(page_items);
        }

        Ok(wishlist)
    }

    pub async fn get_player_achievements(
        &self,
        app_id: i64,
        steam_id: &str,
        api_key: &str,
    ) -> Result<Option<AchievementSummaryDto>, AppError> {
        let url = Url::parse_with_params(
            "https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v0001/",
            &[
                ("key", api_key.to_string()),
                ("steamid", steam_id.to_string()),
                ("appid", app_id.to_string()),
                ("l", "en".to_string()),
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

        parse_player_achievements(&text, app_id)
    }

    pub async fn get_user_stats_for_game(
        &self,
        app_id: i64,
        steam_id: &str,
        api_key: &str,
    ) -> Result<Vec<StatSnapshotDto>, AppError> {
        let url = Url::parse_with_params(
            "https://api.steampowered.com/ISteamUserStats/GetUserStatsForGame/v0002/",
            &[
                ("key", api_key.to_string()),
                ("steamid", steam_id.to_string()),
                ("appid", app_id.to_string()),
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

        parse_user_stats_for_game(&text, app_id)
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

pub fn parse_wishlist(json: &str) -> Result<Vec<SteamWishlistItem>, AppError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    let Some(entries) = value.as_object() else {
        return Ok(vec![]);
    };

    let mut wishlist = entries
        .iter()
        .filter_map(|(app_id, item)| {
            let app_id = app_id.parse::<i64>().ok()?;
            let title = item
                .get("name")
                .or_else(|| item.get("title"))
                .and_then(|value| value.as_str())
                .unwrap_or("Unknown Steam game")
                .to_string();
            let capsule_url = item
                .get("capsule")
                .or_else(|| item.get("capsule_url"))
                .and_then(|value| value.as_str())
                .map(str::to_string);

            Some(SteamWishlistItem {
                app_id,
                title,
                capsule_url,
            })
        })
        .collect::<Vec<_>>();

    wishlist.sort_by_key(|item| item.app_id);
    Ok(wishlist)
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

pub fn parse_player_achievements(
    json: &str,
    app_id: i64,
) -> Result<Option<AchievementSummaryDto>, AppError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    let Some(achievements) = value
        .get("playerstats")
        .and_then(|stats| stats.get("achievements"))
        .and_then(|achievements| achievements.as_array())
    else {
        return Ok(None);
    };

    let total = achievements.len() as i64;
    let unlocked = achievements
        .iter()
        .filter(|achievement| {
            achievement
                .get("achieved")
                .and_then(|value| value.as_i64())
                .unwrap_or(0)
                == 1
        })
        .count() as i64;
    let percent_complete = if total == 0 {
        Some(0.0)
    } else {
        Some((unlocked as f64 / total as f64) * 100.0)
    };

    Ok(Some(AchievementSummaryDto {
        app_id,
        unlocked: Some(unlocked),
        total: Some(total),
        percent_complete,
        last_synced_iso: Some(chrono::Utc::now().to_rfc3339()),
    }))
}

pub fn parse_user_stats_for_game(
    json: &str,
    app_id: i64,
) -> Result<Vec<StatSnapshotDto>, AppError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    let captured_at_iso = chrono::Utc::now().to_rfc3339();
    let stats = value
        .get("playerstats")
        .and_then(|playerstats| playerstats.get("stats"))
        .and_then(|stats| stats.as_array())
        .into_iter()
        .flatten()
        .filter_map(|stat| {
            let stat_name = stat.get("name")?.as_str()?.to_string();
            let stat_value = stat
                .get("value")
                .and_then(|value| {
                    value
                        .as_f64()
                        .or_else(|| value.as_i64().map(|value| value as f64))
                })
                .unwrap_or(0.0);
            Some(StatSnapshotDto {
                id: 0,
                app_id,
                stat_name,
                stat_value,
                captured_at_iso: captured_at_iso.clone(),
            })
        })
        .collect();

    Ok(stats)
}
