use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoneyDto {
    pub amount_cents: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceOptionDto {
    pub store: String,
    pub price: MoneyDto,
    pub url: Option<String>,
    pub discount_percent: i64,
    pub is_steam: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WishlistDealDto {
    pub app_id: i64,
    pub title: String,
    pub capsule_url: Option<String>,
    pub steam_price: Option<MoneyDto>,
    pub best_price: Option<MoneyDto>,
    pub best_store: Option<String>,
    pub best_store_url: Option<String>,
    #[serde(default)]
    pub price_options: Vec<PriceOptionDto>,
    pub discount_percent: i64,
    pub historical_low: Option<MoneyDto>,
    pub is_new_historical_low: bool,
    pub target_price: Option<MoneyDto>,
    pub alert_state: String,
    pub last_refreshed_iso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LibraryGameDto {
    pub app_id: i64,
    pub title: String,
    pub capsule_url: Option<String>,
    pub playtime_forever_minutes: i64,
    pub achievement_unlocked: Option<i64>,
    pub achievement_total: Option<i64>,
    pub last_synced_iso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SyncRunDto {
    pub id: i64,
    pub started_at_iso: String,
    pub finished_at_iso: Option<String>,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardPayloadDto {
    pub wishlist_deals: Vec<WishlistDealDto>,
    pub library_games: Vec<LibraryGameDto>,
    pub sync_runs: Vec<SyncRunDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AlertEventDto {
    pub id: i64,
    pub app_id: i64,
    pub store: String,
    pub amount_cents: i64,
    pub reason: String,
    pub emitted_at_iso: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AchievementSummaryDto {
    pub app_id: i64,
    pub unlocked: Option<i64>,
    pub total: Option<i64>,
    pub percent_complete: Option<f64>,
    pub last_synced_iso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct StatSnapshotDto {
    pub id: i64,
    pub app_id: i64,
    pub stat_name: String,
    pub stat_value: f64,
    pub captured_at_iso: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PriceSnapshotDto {
    pub id: i64,
    pub app_id: i64,
    pub captured_at_iso: String,
    pub steam_amount_cents: Option<i64>,
    pub best_amount_cents: Option<i64>,
    pub currency: String,
    pub best_store: Option<String>,
    pub best_store_url: Option<String>,
    pub discount_percent: i64,
    pub historical_low_cents: Option<i64>,
    pub is_new_historical_low: i64,
}

impl DashboardPayloadDto {
    pub fn seed() -> Self {
        Self {
            wishlist_deals: vec![WishlistDealDto {
                app_id: 111111,
                title: "Example Strategy Game".into(),
                capsule_url: None,
                steam_price: Some(MoneyDto {
                    amount_cents: 1499,
                    currency: "USD".into(),
                }),
                best_price: Some(MoneyDto {
                    amount_cents: 999,
                    currency: "USD".into(),
                }),
                best_store: Some("Fanatical".into()),
                best_store_url: Some("https://example.com/deal/strategy".into()),
                price_options: vec![
                    PriceOptionDto {
                        store: "Steam".into(),
                        price: MoneyDto {
                            amount_cents: 1499,
                            currency: "USD".into(),
                        },
                        url: Some("https://store.steampowered.com/app/111111/".into()),
                        discount_percent: 0,
                        is_steam: true,
                    },
                    PriceOptionDto {
                        store: "Fanatical".into(),
                        price: MoneyDto {
                            amount_cents: 999,
                            currency: "USD".into(),
                        },
                        url: Some("https://example.com/deal/strategy".into()),
                        discount_percent: 75,
                        is_steam: false,
                    },
                ],
                discount_percent: 75,
                historical_low: Some(MoneyDto {
                    amount_cents: 899,
                    currency: "USD".into(),
                }),
                is_new_historical_low: false,
                target_price: Some(MoneyDto {
                    amount_cents: 1000,
                    currency: "USD".into(),
                }),
                alert_state: "matched".into(),
                last_refreshed_iso: Some("2026-06-11T20:21:00.000Z".into()),
            }],
            library_games: vec![LibraryGameDto {
                app_id: 111111,
                title: "Example Strategy Game".into(),
                capsule_url: None,
                playtime_forever_minutes: 0,
                achievement_unlocked: Some(0),
                achievement_total: Some(80),
                last_synced_iso: Some("2026-06-11T20:21:00.000Z".into()),
            }],
            sync_runs: vec![],
        }
    }
}
