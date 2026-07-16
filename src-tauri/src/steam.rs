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
pub struct SteamStoreDetails {
    pub title: String,
    pub capsule_url: Option<String>,
    pub price: Option<SteamStorePrice>,
}

#[derive(Debug, Clone)]
pub struct SteamSearchItem {
    pub app_id: i64,
    pub title: String,
    pub capsule_url: Option<String>,
    pub price: Option<SteamStorePrice>,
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

    pub async fn get_store_details(
        &self,
        app_id: i64,
    ) -> Result<Option<SteamStoreDetails>, AppError> {
        let url = Url::parse_with_params(
            "https://store.steampowered.com/api/appdetails",
            &[
                ("appids", app_id.to_string()),
                ("cc", "us".to_string()),
                ("filters", "basic,price_overview".to_string()),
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

        parse_store_details(&text, app_id)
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

    pub async fn search_store(&self, query: &str) -> Result<Vec<SteamSearchItem>, AppError> {
        let url = Url::parse_with_params(
            "https://store.steampowered.com/api/storesearch/",
            &[
                ("term", query.trim().to_string()),
                ("cc", "us".to_string()),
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

        parse_store_search(&text)
    }

    pub async fn get_wishlist(&self, steam_id: &str) -> Result<Vec<SteamWishlistItem>, AppError> {
        let url = Url::parse_with_params(
            "https://api.steampowered.com/IWishlistService/GetWishlist/v1/",
            &[("steamid", steam_id.to_string())],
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

        parse_wishlist(&text)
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

    if let Some(items) = value
        .get("response")
        .and_then(|response| response.get("items"))
        .and_then(|items| items.as_array())
    {
        let mut wishlist = items
            .iter()
            .filter_map(|item| {
                let app_id = item.get("appid")?.as_i64()?;
                Some(SteamWishlistItem {
                    app_id,
                    title: format!("Steam app {app_id}"),
                    capsule_url: None,
                })
            })
            .collect::<Vec<_>>();
        wishlist.sort_by_key(|item| item.app_id);
        return Ok(wishlist);
    }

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

pub fn parse_store_details(json: &str, app_id: i64) -> Result<Option<SteamStoreDetails>, AppError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    let app_key = app_id.to_string();
    let Some(app) = value.get(&app_key) else {
        return Ok(None);
    };
    if !app
        .get("success")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
    {
        return Ok(None);
    }
    let Some(data) = app.get("data") else {
        return Ok(None);
    };
    let title = data
        .get("name")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Steam app {app_id}"));
    let capsule_url = data
        .get("header_image")
        .or_else(|| data.get("capsule_image"))
        .and_then(|value| value.as_str())
        .map(str::to_string);
    let price = data.get("price_overview").map(|overview| SteamStorePrice {
        amount_cents: overview
            .get("final")
            .and_then(|value| value.as_i64())
            .unwrap_or(0),
        discount_percent: overview
            .get("discount_percent")
            .and_then(|value| value.as_i64())
            .unwrap_or(0),
    });

    Ok(Some(SteamStoreDetails {
        title,
        capsule_url,
        price,
    }))
}

#[derive(Deserialize)]
struct StoreSearchResponse {
    items: Option<Vec<StoreSearchItem>>,
}

#[derive(Deserialize)]
struct StoreSearchItem {
    #[serde(rename = "type")]
    kind: String,
    id: i64,
    name: String,
    price: Option<StoreSearchPrice>,
    tiny_image: Option<String>,
}

#[derive(Deserialize)]
struct StoreSearchPrice {
    initial: i64,
    #[serde(rename = "final")]
    final_: i64,
}

pub fn parse_store_search(json: &str) -> Result<Vec<SteamSearchItem>, AppError> {
    let response: StoreSearchResponse =
        serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;

    Ok(response
        .items
        .unwrap_or_default()
        .into_iter()
        .filter(|item| item.kind == "app")
        .map(|item| SteamSearchItem {
            app_id: item.id,
            title: item.name,
            capsule_url: item.tiny_image,
            price: item.price.map(|price| SteamStorePrice {
                amount_cents: price.final_,
                discount_percent: discount_percent(price.initial, price.final_),
            }),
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

fn discount_percent(initial_cents: i64, final_cents: i64) -> i64 {
    if initial_cents <= 0 || final_cents >= initial_cents {
        return 0;
    }

    ((((initial_cents - final_cents) as f64 / initial_cents as f64) * 100.0).round()) as i64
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
