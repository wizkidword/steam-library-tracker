use crate::config::{SettingsService, SetupStatusDto};
use crate::error::CommandError;
use crate::models::DashboardPayloadDto;
use tauri::AppHandle;

#[tauri::command]
pub async fn load_dashboard() -> Result<DashboardPayloadDto, CommandError> {
    Ok(DashboardPayloadDto::seed())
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
