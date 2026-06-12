use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    QueryBuilder, Row, SqlitePool,
};
use tauri::{AppHandle, Manager};

use crate::error::AppError;
use crate::models::{
    AchievementSummaryDto, AlertEventDto, LibraryGameDto, MoneyDto, PriceOptionDto,
    PriceSnapshotDto, StatSnapshotDto, SyncRunDto, WishlistDealDto,
};

pub async fn init_test_db() -> Result<SqlitePool, AppError> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

    run_migrations(&pool).await?;

    Ok(pool)
}

async fn pool_from_path(path: impl AsRef<Path>) -> Result<SqlitePool, AppError> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| AppError::Config(error.to_string()))?;
    }

    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

    run_migrations(&pool).await?;
    Ok(pool)
}

async fn run_migrations(pool: &SqlitePool) -> Result<(), AppError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
}

#[derive(Clone)]
pub struct Repository {
    pool: SqlitePool,
}

impl Repository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn from_app_handle(app: &AppHandle) -> Result<Self, AppError> {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| AppError::Config(error.to_string()))?;
        let pool = pool_from_path(data_dir.join("steam-library-tracker.sqlite")).await?;
        Ok(Self::new(pool))
    }

    pub async fn from_app_data() -> Result<Self, AppError> {
        let project_dirs = ProjectDirs::from("com", "codex", "Steam Library Tracker")
            .ok_or_else(|| AppError::Config("Unable to resolve app data directory".to_string()))?;
        let database_path: PathBuf = project_dirs.data_dir().join("steam-library-tracker.sqlite");
        let pool = pool_from_path(database_path).await?;
        Ok(Self::new(pool))
    }

    pub async fn upsert_library_games(&self, games: &[LibraryGameDto]) -> Result<(), AppError> {
        let current_app_ids = games.iter().map(|game| game.app_id).collect::<Vec<_>>();

        for game in games {
            sqlx::query(
                "INSERT INTO library_items (
                    app_id,
                    title,
                    capsule_url,
                    playtime_forever_minutes,
                    achievement_unlocked,
                    achievement_total,
                    last_synced_iso
                 )
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(app_id) DO UPDATE SET
                    title = excluded.title,
                    capsule_url = excluded.capsule_url,
                    playtime_forever_minutes = excluded.playtime_forever_minutes,
                    achievement_unlocked = excluded.achievement_unlocked,
                    achievement_total = excluded.achievement_total,
                    last_synced_iso = excluded.last_synced_iso",
            )
            .bind(game.app_id)
            .bind(&game.title)
            .bind(&game.capsule_url)
            .bind(game.playtime_forever_minutes)
            .bind(game.achievement_unlocked)
            .bind(game.achievement_total)
            .bind(&game.last_synced_iso)
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;
        }

        self.delete_library_games_not_in(&current_app_ids).await?;

        Ok(())
    }

    async fn delete_library_games_not_in(&self, current_app_ids: &[i64]) -> Result<(), AppError> {
        if current_app_ids.is_empty() {
            sqlx::query("DELETE FROM library_items")
                .execute(&self.pool)
                .await
                .map_err(|error| AppError::Database(error.to_string()))?;
            return Ok(());
        }

        let mut builder = QueryBuilder::new("DELETE FROM library_items WHERE app_id NOT IN (");
        let mut separated = builder.separated(", ");
        for app_id in current_app_ids {
            separated.push_bind(app_id);
        }
        separated.push_unseparated(")");

        builder
            .build()
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;

        Ok(())
    }

    pub async fn list_library_games(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        sqlx::query_as::<_, LibraryGameDto>(
            "SELECT
                app_id,
                title,
                capsule_url,
                playtime_forever_minutes,
                achievement_unlocked,
                achievement_total,
                last_synced_iso
             FROM library_items
             ORDER BY title",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
    }

    pub async fn insert_sync_run(&self, run: &SyncRunDto) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO sync_runs (
                started_at_iso,
                finished_at_iso,
                status,
                message
             )
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&run.started_at_iso)
        .bind(&run.finished_at_iso)
        .bind(&run.status)
        .bind(&run.message)
        .execute(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

        Ok(())
    }

    pub async fn list_sync_runs(&self) -> Result<Vec<SyncRunDto>, AppError> {
        sqlx::query_as::<_, SyncRunDto>(
            "SELECT
                id,
                started_at_iso,
                finished_at_iso,
                status,
                message
             FROM sync_runs
             ORDER BY id DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
    }

    pub async fn upsert_wishlist_deals(&self, deals: &[WishlistDealDto]) -> Result<(), AppError> {
        let current_app_ids = deals.iter().map(|deal| deal.app_id).collect::<Vec<_>>();
        self.deactivate_wishlist_items_not_in(&current_app_ids)
            .await?;

        for deal in deals {
            sqlx::query(
                "INSERT INTO wishlist_items (
                    app_id,
                    title,
                    capsule_url,
                    last_synced_iso,
                    active
                 )
                 VALUES (?1, ?2, ?3, ?4, 1)
                 ON CONFLICT(app_id) DO UPDATE SET
                    title = excluded.title,
                    capsule_url = excluded.capsule_url,
                    last_synced_iso = excluded.last_synced_iso,
                    active = 1",
            )
            .bind(deal.app_id)
            .bind(&deal.title)
            .bind(&deal.capsule_url)
            .bind(&deal.last_refreshed_iso)
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;
        }

        Ok(())
    }

    async fn deactivate_wishlist_items_not_in(
        &self,
        current_app_ids: &[i64],
    ) -> Result<(), AppError> {
        if current_app_ids.is_empty() {
            sqlx::query("UPDATE wishlist_items SET active = 0")
                .execute(&self.pool)
                .await
                .map_err(|error| AppError::Database(error.to_string()))?;
            return Ok(());
        }

        let mut builder =
            QueryBuilder::new("UPDATE wishlist_items SET active = 0 WHERE app_id NOT IN (");
        let mut separated = builder.separated(", ");
        for app_id in current_app_ids {
            separated.push_bind(app_id);
        }
        separated.push_unseparated(")");

        builder
            .build()
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;

        Ok(())
    }

    pub async fn list_wishlist_deals(&self) -> Result<Vec<WishlistDealDto>, AppError> {
        let rows = sqlx::query(
            "SELECT
                w.app_id,
                w.title,
                w.capsule_url,
                p.captured_at_iso,
                p.steam_amount_cents,
                p.best_amount_cents,
                p.currency,
                p.best_store,
                p.best_store_url,
                p.offers_json,
                p.discount_percent,
                p.historical_low_cents,
                p.is_new_historical_low
             FROM wishlist_items w
             LEFT JOIN price_snapshots p ON p.id = (
                SELECT latest.id
                FROM price_snapshots latest
                WHERE latest.app_id = w.app_id
                ORDER BY latest.captured_at_iso DESC, latest.id DESC
                LIMIT 1
             )
             WHERE w.active = 1
             ORDER BY w.title",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

        rows.into_iter()
            .map(|row| {
                let currency = row
                    .try_get::<Option<String>, _>("currency")
                    .map_err(|error| AppError::Database(error.to_string()))?
                    .unwrap_or_else(|| "USD".to_string());
                let steam_amount_cents = row
                    .try_get::<Option<i64>, _>("steam_amount_cents")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let best_amount_cents = row
                    .try_get::<Option<i64>, _>("best_amount_cents")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let historical_low_cents = row
                    .try_get::<Option<i64>, _>("historical_low_cents")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let discount_percent = row
                    .try_get::<Option<i64>, _>("discount_percent")
                    .map_err(|error| AppError::Database(error.to_string()))?
                    .unwrap_or(0);
                let is_new_historical_low = row
                    .try_get::<Option<i64>, _>("is_new_historical_low")
                    .map_err(|error| AppError::Database(error.to_string()))?
                    .unwrap_or(0)
                    == 1;
                let steam_price = money_from_cents(steam_amount_cents, &currency);
                let best_price = money_from_cents(best_amount_cents, &currency);
                let best_store = row
                    .try_get::<Option<String>, _>("best_store")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let best_store_url = row
                    .try_get::<Option<String>, _>("best_store_url")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let app_id = row
                    .try_get("app_id")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let offers_json = row
                    .try_get::<Option<String>, _>("offers_json")
                    .map_err(|error| AppError::Database(error.to_string()))?;
                let price_options =
                    price_options_from_json(offers_json.as_deref()).unwrap_or_else(|| {
                        synthesize_price_options(
                            app_id,
                            steam_price.clone(),
                            best_price.clone(),
                            best_store.clone(),
                            best_store_url.clone(),
                            discount_percent,
                        )
                    });

                Ok(WishlistDealDto {
                    app_id,
                    title: row
                        .try_get("title")
                        .map_err(|error| AppError::Database(error.to_string()))?,
                    capsule_url: row
                        .try_get("capsule_url")
                        .map_err(|error| AppError::Database(error.to_string()))?,
                    steam_price,
                    best_price,
                    best_store,
                    best_store_url,
                    price_options,
                    discount_percent,
                    historical_low: money_from_cents(historical_low_cents, &currency),
                    is_new_historical_low,
                    target_price: None,
                    alert_state: "none".into(),
                    last_refreshed_iso: row
                        .try_get("captured_at_iso")
                        .map_err(|error| AppError::Database(error.to_string()))?,
                })
            })
            .collect()
    }

    pub async fn insert_price_snapshots(
        &self,
        deals: &[WishlistDealDto],
        captured_at_iso: &str,
    ) -> Result<(), AppError> {
        for deal in deals {
            let currency = deal
                .best_price
                .as_ref()
                .or(deal.steam_price.as_ref())
                .or(deal.historical_low.as_ref())
                .map(|money| money.currency.clone())
                .unwrap_or_else(|| "USD".to_string());
            let offers_json = if deal.price_options.is_empty() {
                None
            } else {
                Some(
                    serde_json::to_string(&deal.price_options)
                        .map_err(|error| AppError::Database(error.to_string()))?,
                )
            };

            sqlx::query(
                "INSERT INTO price_snapshots (
                    app_id,
                    captured_at_iso,
                    steam_amount_cents,
                    best_amount_cents,
                    currency,
                    best_store,
                    best_store_url,
                    offers_json,
                    discount_percent,
                    historical_low_cents,
                    is_new_historical_low
                 )
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )
            .bind(deal.app_id)
            .bind(captured_at_iso)
            .bind(deal.steam_price.as_ref().map(|money| money.amount_cents))
            .bind(deal.best_price.as_ref().map(|money| money.amount_cents))
            .bind(currency)
            .bind(&deal.best_store)
            .bind(&deal.best_store_url)
            .bind(offers_json)
            .bind(deal.discount_percent)
            .bind(deal.historical_low.as_ref().map(|money| money.amount_cents))
            .bind(if deal.is_new_historical_low { 1 } else { 0 })
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;
        }

        Ok(())
    }

    pub async fn insert_alert_event(
        &self,
        app_id: i64,
        store: &str,
        amount_cents: i64,
        reason: &str,
        emitted_at_iso: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO alert_events (app_id, store, amount_cents, reason, emitted_at_iso)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(app_id)
        .bind(store)
        .bind(amount_cents)
        .bind(reason)
        .bind(emitted_at_iso)
        .execute(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(())
    }

    pub async fn list_alert_events(&self) -> Result<Vec<AlertEventDto>, AppError> {
        sqlx::query_as::<_, AlertEventDto>(
            "SELECT id, app_id, store, amount_cents, reason, emitted_at_iso
             FROM alert_events
             ORDER BY id DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
    }

    pub async fn upsert_achievement_summary(
        &self,
        summary: &AchievementSummaryDto,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO achievement_summaries (
                app_id,
                unlocked,
                total,
                percent_complete,
                last_synced_iso
             )
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(app_id) DO UPDATE SET
                unlocked = excluded.unlocked,
                total = excluded.total,
                percent_complete = excluded.percent_complete,
                last_synced_iso = excluded.last_synced_iso",
        )
        .bind(summary.app_id)
        .bind(summary.unlocked)
        .bind(summary.total)
        .bind(summary.percent_complete)
        .bind(&summary.last_synced_iso)
        .execute(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

        sqlx::query(
            "UPDATE library_items
             SET achievement_unlocked = ?1,
                 achievement_total = ?2,
                 last_synced_iso = COALESCE(?3, last_synced_iso)
             WHERE app_id = ?4",
        )
        .bind(summary.unlocked)
        .bind(summary.total)
        .bind(&summary.last_synced_iso)
        .bind(summary.app_id)
        .execute(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

        Ok(())
    }

    pub async fn mark_achievements_unsupported(
        &self,
        app_id: i64,
        last_synced_iso: &str,
    ) -> Result<(), AppError> {
        let summary = AchievementSummaryDto {
            app_id,
            unlocked: None,
            total: None,
            percent_complete: None,
            last_synced_iso: Some(last_synced_iso.to_string()),
        };
        self.upsert_achievement_summary(&summary).await
    }

    pub async fn insert_stat_snapshots(
        &self,
        snapshots: &[StatSnapshotDto],
    ) -> Result<(), AppError> {
        for snapshot in snapshots {
            sqlx::query(
                "INSERT INTO stats_snapshots (app_id, stat_name, stat_value, captured_at_iso)
                 VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(snapshot.app_id)
            .bind(&snapshot.stat_name)
            .bind(snapshot.stat_value)
            .bind(&snapshot.captured_at_iso)
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;
        }

        Ok(())
    }

    pub async fn list_price_history(&self, app_id: i64) -> Result<Vec<PriceSnapshotDto>, AppError> {
        sqlx::query_as::<_, PriceSnapshotDto>(
            "SELECT
                id,
                app_id,
                captured_at_iso,
                steam_amount_cents,
                best_amount_cents,
                currency,
                best_store,
                best_store_url,
                discount_percent,
                historical_low_cents,
                is_new_historical_low
             FROM price_snapshots
             WHERE app_id = ?1
             ORDER BY captured_at_iso DESC, id DESC",
        )
        .bind(app_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
    }

    pub async fn list_playtime_changes(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        self.list_library_games().await
    }

    pub async fn list_achievement_changes(&self) -> Result<Vec<AchievementSummaryDto>, AppError> {
        sqlx::query_as::<_, AchievementSummaryDto>(
            "SELECT app_id, unlocked, total, percent_complete, last_synced_iso
             FROM achievement_summaries
             ORDER BY app_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
    }
}

fn money_from_cents(amount_cents: Option<i64>, currency: &str) -> Option<MoneyDto> {
    amount_cents.map(|amount_cents| MoneyDto {
        amount_cents,
        currency: currency.to_string(),
    })
}

fn price_options_from_json(json: Option<&str>) -> Option<Vec<PriceOptionDto>> {
    let json = json?;
    serde_json::from_str::<Vec<PriceOptionDto>>(json)
        .ok()
        .filter(|options| !options.is_empty())
}

fn synthesize_price_options(
    app_id: i64,
    steam_price: Option<MoneyDto>,
    best_price: Option<MoneyDto>,
    best_store: Option<String>,
    best_store_url: Option<String>,
    discount_percent: i64,
) -> Vec<PriceOptionDto> {
    let mut options = Vec::new();

    if let Some(steam_price) = steam_price {
        options.push(PriceOptionDto {
            store: "Steam".to_string(),
            price: steam_price,
            url: Some(format!("https://store.steampowered.com/app/{app_id}/")),
            discount_percent: 0,
            is_steam: true,
        });
    }

    if let (Some(best_price), Some(best_store)) = (best_price, best_store) {
        let is_steam = best_store.eq_ignore_ascii_case("steam");
        let duplicates_steam = is_steam && options.iter().any(|option| option.is_steam);
        if !duplicates_steam {
            options.push(PriceOptionDto {
                store: best_store,
                price: best_price,
                url: best_store_url,
                discount_percent,
                is_steam,
            });
        }
    }

    options
}
