use crate::error::CommandError;
use crate::models::DashboardPayloadDto;

#[tauri::command]
pub async fn load_dashboard() -> Result<DashboardPayloadDto, CommandError> {
    Ok(DashboardPayloadDto::seed())
}
