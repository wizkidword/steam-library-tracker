use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

use crate::error::AppError;
use crate::models::{LibraryGameDto, SyncRunDto};

pub async fn init_test_db() -> Result<SqlitePool, AppError> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;

    Ok(pool)
}

#[derive(Clone)]
pub struct Repository {
    pool: SqlitePool,
}

impl Repository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn upsert_library_games(&self, games: &[LibraryGameDto]) -> Result<(), AppError> {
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
}
