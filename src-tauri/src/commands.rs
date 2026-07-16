use crate::config::{SettingsService, SetupStatusDto};
use crate::db::Repository;
use crate::error::CommandError;
use crate::models::{DashboardPayloadDto, WishlistDealDto};
use crate::sync::{RefreshOrchestrator, SteamItadProviders};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

#[tauri::command]
pub async fn load_dashboard(app: AppHandle) -> Result<DashboardPayloadDto, CommandError> {
    let repo = Repository::from_app_handle(&app)
        .await
        .map_err(CommandError::from)?;
    let payload = DashboardPayloadDto {
        wishlist_deals: repo
            .list_wishlist_deals()
            .await
            .map_err(CommandError::from)?,
        library_games: repo
            .list_library_games()
            .await
            .map_err(CommandError::from)?,
        sync_runs: repo.list_sync_runs().await.map_err(CommandError::from)?,
    };

    if payload.wishlist_deals.is_empty()
        && payload.library_games.is_empty()
        && payload.sync_runs.is_empty()
    {
        Ok(DashboardPayloadDto::seed())
    } else {
        Ok(payload)
    }
}

#[tauri::command]
pub async fn refresh_now(app: AppHandle) -> Result<DashboardPayloadDto, CommandError> {
    let repo = Repository::from_app_handle(&app)
        .await
        .map_err(CommandError::from)?;
    let settings = SettingsService::for_app(&app)
        .await
        .map_err(CommandError::from)?;
    let credentials = settings
        .load_refresh_credentials()
        .await
        .map_err(CommandError::from)?;
    let providers = SteamItadProviders::new(
        credentials.steam_id,
        credentials.steam_api_key,
        credentials.itad_api_key,
    );
    let orchestrator = RefreshOrchestrator::new(repo, providers);
    orchestrator
        .refresh_now()
        .await
        .map_err(CommandError::from)?;
    orchestrator.dashboard().await.map_err(CommandError::from)
}

#[tauri::command]
pub async fn search_steam_deals(
    app: AppHandle,
    query: String,
) -> Result<Vec<WishlistDealDto>, CommandError> {
    let settings = SettingsService::for_app(&app)
        .await
        .map_err(CommandError::from)?;
    let itad_api_key = settings
        .load_itad_api_key()
        .await
        .map_err(CommandError::from)?;
    let providers = SteamItadProviders::for_search(itad_api_key);
    providers
        .search_steam_deals(&query)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn save_setup(
    app: AppHandle,
    steam_id: String,
    steam_api_key: String,
    itad_api_key: String,
    default_discount_threshold: i64,
) -> Result<(), CommandError> {
    let service = SettingsService::for_app(&app)
        .await
        .map_err(CommandError::from)?;
    service
        .save_setup(
            &steam_id,
            &steam_api_key,
            &itad_api_key,
            default_discount_threshold,
        )
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn load_setup_status(app: AppHandle) -> Result<SetupStatusDto, CommandError> {
    let service = SettingsService::for_app(&app)
        .await
        .map_err(CommandError::from)?;
    service.load_setup().await.map_err(CommandError::from)
}

#[tauri::command]
pub async fn send_test_notification(app: AppHandle) -> Result<(), CommandError> {
    app.notification()
        .builder()
        .title("Steam Library Tracker")
        .body("Steam Library Tracker notifications are working.")
        .show()
        .map_err(|error| CommandError {
            message: error.to_string(),
        })
}
