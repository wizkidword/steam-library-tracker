use async_trait::async_trait;
use chrono::Utc;

use crate::db::Repository;
use crate::error::AppError;
use crate::models::{
    AchievementSummaryDto, DashboardPayloadDto, LibraryGameDto, StatSnapshotDto, SyncRunDto,
};

#[async_trait]
pub trait RefreshProviders: Clone + Send + Sync + 'static {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError>;
    async fn achievement_summary(
        &self,
        app_id: i64,
    ) -> Result<Option<AchievementSummaryDto>, AppError>;
    async fn stat_snapshot(&self, app_id: i64) -> Result<Vec<StatSnapshotDto>, AppError>;
}

#[derive(Clone)]
pub struct RefreshOrchestrator<P: RefreshProviders> {
    repo: Repository,
    providers: P,
}

impl<P: RefreshProviders> RefreshOrchestrator<P> {
    pub fn new(repo: Repository, providers: P) -> Self {
        Self { repo, providers }
    }

    pub async fn refresh_now(&self) -> Result<SyncRunDto, AppError> {
        let started_at_iso = Utc::now().to_rfc3339();
        let mut success_count = 0;
        let mut failure_messages: Vec<String> = Vec::new();

        match self.providers.owned_games().await {
            Ok(games) => {
                success_count += 1;
                self.repo.upsert_library_games(&games).await?;
                for game in &games {
                    match self.providers.achievement_summary(game.app_id).await {
                        Ok(Some(summary)) => {
                            self.repo.upsert_achievement_summary(&summary).await?;
                        }
                        Ok(None) => {
                            self.repo
                                .mark_achievements_unsupported(
                                    game.app_id,
                                    &Utc::now().to_rfc3339(),
                                )
                                .await?
                        }
                        Err(error) => failure_messages.push(format!(
                            "Achievement sync failed for {}: {}",
                            game.app_id, error
                        )),
                    }

                    match self.providers.stat_snapshot(game.app_id).await {
                        Ok(snapshots) => self.repo.insert_stat_snapshots(&snapshots).await?,
                        Err(error) => failure_messages
                            .push(format!("Stats sync failed for {}: {}", game.app_id, error)),
                    }
                }
            }
            Err(error) => failure_messages.push(format!("Steam library: {error}")),
        }

        let status = if failure_messages.is_empty() {
            "success"
        } else if success_count > 0 {
            "partial"
        } else {
            "failed"
        };
        let run = SyncRunDto {
            id: 0,
            started_at_iso,
            finished_at_iso: Some(Utc::now().to_rfc3339()),
            status: status.into(),
            message: if failure_messages.is_empty() {
                "Refresh complete".into()
            } else {
                failure_messages.join("; ")
            },
        };
        self.repo.insert_sync_run(&run).await?;
        Ok(run)
    }

    pub async fn dashboard(&self) -> Result<DashboardPayloadDto, AppError> {
        Ok(DashboardPayloadDto {
            wishlist_deals: self.repo.list_wishlist_deals().await?,
            library_games: self.repo.list_library_games().await?,
            sync_runs: self.repo.list_sync_runs().await?,
        })
    }
}

#[derive(Clone)]
pub struct FakeProviders {
    games: Vec<LibraryGameDto>,
}

impl FakeProviders {
    pub fn with_one_unplayed_game() -> Self {
        Self {
            games: vec![LibraryGameDto {
                app_id: 10,
                title: "Zero Minutes".into(),
                capsule_url: None,
                playtime_forever_minutes: 0,
                achievement_unlocked: None,
                achievement_total: None,
                last_synced_iso: Some(Utc::now().to_rfc3339()),
            }],
        }
    }
}

#[async_trait]
impl RefreshProviders for FakeProviders {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        Ok(self.games.clone())
    }

    async fn achievement_summary(
        &self,
        app_id: i64,
    ) -> Result<Option<AchievementSummaryDto>, AppError> {
        Ok(Some(AchievementSummaryDto {
            app_id,
            unlocked: Some(0),
            total: Some(10),
            percent_complete: Some(0.0),
            last_synced_iso: Some(Utc::now().to_rfc3339()),
        }))
    }

    async fn stat_snapshot(&self, _app_id: i64) -> Result<Vec<StatSnapshotDto>, AppError> {
        Ok(vec![])
    }
}
