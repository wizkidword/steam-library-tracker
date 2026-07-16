use std::collections::HashMap;

use async_trait::async_trait;
use chrono::Utc;

use crate::db::Repository;
use crate::error::AppError;
use crate::itad::{ItadClient, ItadPriceOverview};
use crate::models::{
    AchievementSummaryDto, DashboardPayloadDto, LibraryGameDto, MoneyDto, PriceOptionDto,
    StatSnapshotDto, SyncRunDto, WishlistDealDto,
};
use crate::steam::{SteamClient, SteamSearchItem, SteamStorePrice};

#[async_trait]
pub trait RefreshProviders: Clone + Send + Sync + 'static {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError>;
    async fn wishlist_deals(&self) -> Result<Vec<WishlistDealDto>, AppError>;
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
        let mut library_count = 0;
        let mut wishlist_count = 0;
        let mut failure_messages: Vec<String> = Vec::new();

        match self.providers.owned_games().await {
            Ok(games) => {
                success_count += 1;
                library_count = games.len();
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

        match self.providers.wishlist_deals().await {
            Ok(deals) => {
                success_count += 1;
                wishlist_count = deals.len();
                let captured_at_iso = Utc::now().to_rfc3339();
                self.repo.upsert_wishlist_deals(&deals).await?;
                self.repo
                    .insert_price_snapshots(&deals, &captured_at_iso)
                    .await?;
            }
            Err(error) => failure_messages.push(format!("Steam wishlist/prices: {error}")),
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
                format!(
                    "Refresh complete: {} {}, {} {}",
                    library_count,
                    pluralize(library_count, "library game", "library games"),
                    wishlist_count,
                    pluralize(wishlist_count, "wishlist game", "wishlist games")
                )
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

fn pluralize(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        singular.to_string()
    } else {
        plural.to_string()
    }
}

#[derive(Clone)]
pub struct SteamItadProviders {
    steam: SteamClient,
    itad: ItadClient,
    steam_id: String,
    steam_api_key: String,
    itad_api_key: String,
}

impl SteamItadProviders {
    pub fn new(steam_id: String, steam_api_key: String, itad_api_key: String) -> Self {
        Self {
            steam: SteamClient::new(),
            itad: ItadClient::new(),
            steam_id,
            steam_api_key,
            itad_api_key,
        }
    }

    pub fn for_search(itad_api_key: String) -> Self {
        Self {
            steam: SteamClient::new(),
            itad: ItadClient::new(),
            steam_id: String::new(),
            steam_api_key: String::new(),
            itad_api_key,
        }
    }

    pub async fn search_steam_deals(&self, query: &str) -> Result<Vec<WishlistDealDto>, AppError> {
        let query = query.trim();
        if query.len() < 2 {
            return Ok(vec![]);
        }

        let search_items = self.steam.search_store(query).await?;
        self.deals_for_store_items(search_items).await
    }

    async fn deals_for_store_items(
        &self,
        search_items: Vec<SteamSearchItem>,
    ) -> Result<Vec<WishlistDealDto>, AppError> {
        let app_ids = search_items
            .iter()
            .map(|item| item.app_id)
            .collect::<Vec<_>>();
        let itad_mappings = self
            .itad
            .lookup_steam_appids(&app_ids, &self.itad_api_key)
            .await?;
        let itad_game_ids = itad_mappings.values().cloned().collect::<Vec<_>>();
        let prices = self
            .itad
            .prices_for_game_ids(&itad_game_ids, &self.itad_api_key)
            .await?;
        let prices_by_game_id = prices
            .into_iter()
            .map(|price| (price.game_id.clone(), price))
            .collect::<HashMap<_, _>>();
        let last_refreshed_iso = Utc::now().to_rfc3339();

        Ok(search_items
            .into_iter()
            .map(|item| {
                let itad_price = itad_mappings
                    .get(&item.app_id)
                    .and_then(|game_id| prices_by_game_id.get(game_id));
                wishlist_deal_from_prices(
                    item.app_id,
                    item.title,
                    item.capsule_url,
                    item.price.as_ref(),
                    itad_price,
                    &last_refreshed_iso,
                )
            })
            .collect())
    }
}

#[async_trait]
impl RefreshProviders for SteamItadProviders {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        let last_synced_iso = Utc::now().to_rfc3339();
        let mut games = self
            .steam
            .get_owned_games(&self.steam_id, &self.steam_api_key)
            .await?;

        for game in &mut games {
            game.last_synced_iso = Some(last_synced_iso.clone());
        }

        Ok(games)
    }

    async fn wishlist_deals(&self) -> Result<Vec<WishlistDealDto>, AppError> {
        let wishlist = self.steam.get_wishlist(&self.steam_id).await?;
        let app_ids = wishlist.iter().map(|item| item.app_id).collect::<Vec<_>>();
        let itad_mappings = self
            .itad
            .lookup_steam_appids(&app_ids, &self.itad_api_key)
            .await?;
        let itad_game_ids = itad_mappings.values().cloned().collect::<Vec<_>>();
        let prices = self
            .itad
            .prices_for_game_ids(&itad_game_ids, &self.itad_api_key)
            .await?;
        let prices_by_game_id = prices
            .into_iter()
            .map(|price| (price.game_id.clone(), price))
            .collect::<HashMap<_, _>>();
        let last_refreshed_iso = Utc::now().to_rfc3339();
        let mut deals = Vec::with_capacity(wishlist.len());

        for item in wishlist {
            let store_details = self
                .steam
                .get_store_details(item.app_id)
                .await
                .unwrap_or(None);
            let steam_price = store_details
                .as_ref()
                .and_then(|details| details.price.as_ref());
            let itad_price = itad_mappings
                .get(&item.app_id)
                .and_then(|game_id| prices_by_game_id.get(game_id));
            let title = store_details
                .as_ref()
                .map(|details| details.title.clone())
                .unwrap_or(item.title);
            let capsule_url = store_details
                .as_ref()
                .and_then(|details| details.capsule_url.clone())
                .or(item.capsule_url);

            deals.push(wishlist_deal_from_prices(
                item.app_id,
                title,
                capsule_url,
                steam_price,
                itad_price,
                &last_refreshed_iso,
            ));
        }

        Ok(deals)
    }

    async fn achievement_summary(
        &self,
        app_id: i64,
    ) -> Result<Option<AchievementSummaryDto>, AppError> {
        self.steam
            .get_player_achievements(app_id, &self.steam_id, &self.steam_api_key)
            .await
    }

    async fn stat_snapshot(&self, app_id: i64) -> Result<Vec<StatSnapshotDto>, AppError> {
        self.steam
            .get_user_stats_for_game(app_id, &self.steam_id, &self.steam_api_key)
            .await
    }
}

fn wishlist_deal_from_prices(
    app_id: i64,
    title: String,
    capsule_url: Option<String>,
    steam_store_price: Option<&SteamStorePrice>,
    itad_price: Option<&ItadPriceOverview>,
    last_refreshed_iso: &str,
) -> WishlistDealDto {
    let steam_price = steam_store_price.map(|price| MoneyDto {
        amount_cents: price.amount_cents,
        currency: "USD".into(),
    });
    let steam_discount_percent = steam_store_price
        .map(|price| price.discount_percent)
        .unwrap_or(0);
    let price_options = price_options_from_sources(
        app_id,
        steam_price.as_ref(),
        steam_discount_percent,
        itad_price,
    );
    let best_option = price_options
        .iter()
        .min_by_key(|option| option.price.amount_cents);
    let best_price = best_option
        .map(|option| option.price.clone())
        .or_else(|| steam_price.clone());
    let best_store = best_option
        .map(|option| option.store.clone())
        .or_else(|| steam_price.as_ref().map(|_| "Steam".to_string()));
    let best_store_url = best_option
        .and_then(|option| option.url.clone())
        .or_else(|| steam_store_url(app_id));
    let discount_percent = best_option
        .map(|option| option.discount_percent)
        .or_else(|| itad_price.map(|price| price.discount_percent))
        .unwrap_or_default();

    WishlistDealDto {
        app_id,
        title,
        capsule_url,
        steam_price,
        best_price,
        best_store,
        best_store_url,
        price_options,
        discount_percent,
        historical_low: itad_price.and_then(|price| price.historical_low.clone()),
        is_new_historical_low: itad_price
            .map(|price| price.is_new_historical_low)
            .unwrap_or(false),
        target_price: None,
        alert_state: "none".into(),
        last_refreshed_iso: Some(last_refreshed_iso.to_string()),
    }
}

fn price_options_from_sources(
    app_id: i64,
    steam_price: Option<&MoneyDto>,
    steam_discount_percent: i64,
    itad_price: Option<&ItadPriceOverview>,
) -> Vec<PriceOptionDto> {
    let mut options = Vec::new();

    if let Some(steam_price) = steam_price {
        options.push(PriceOptionDto {
            store: "Steam".to_string(),
            price: steam_price.clone(),
            url: steam_store_url(app_id),
            discount_percent: steam_discount_percent,
            is_steam: true,
        });
    }

    if let Some(itad_price) = itad_price {
        for option in &itad_price.price_options {
            let mut option = option.clone();
            if option.is_steam {
                option.url = steam_store_url(app_id);
                if options.iter().any(|existing| existing.is_steam) {
                    continue;
                }
            }
            options.push(option);
        }
    }

    let mut steam_options = options
        .iter()
        .filter(|option| option.is_steam)
        .cloned()
        .collect::<Vec<_>>();
    let mut other_options = options
        .into_iter()
        .filter(|option| !option.is_steam)
        .collect::<Vec<_>>();

    other_options.sort_by(|left, right| {
        left.price
            .amount_cents
            .cmp(&right.price.amount_cents)
            .then_with(|| left.store.cmp(&right.store))
    });
    steam_options.append(&mut other_options);
    steam_options
}

fn steam_store_url(app_id: i64) -> Option<String> {
    Some(format!("https://store.steampowered.com/app/{app_id}/"))
}

#[derive(Clone)]
pub struct FakeProviders {
    games: Vec<LibraryGameDto>,
    wishlist_deals: Vec<WishlistDealDto>,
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
            wishlist_deals: vec![],
        }
    }

    pub fn with_wishlist_deals(mut self, wishlist_deals: Vec<WishlistDealDto>) -> Self {
        self.wishlist_deals = wishlist_deals;
        self
    }
}

#[async_trait]
impl RefreshProviders for FakeProviders {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        Ok(self.games.clone())
    }

    async fn wishlist_deals(&self) -> Result<Vec<WishlistDealDto>, AppError> {
        Ok(self.wishlist_deals.clone())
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
