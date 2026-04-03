use tauri::State;

use crate::models::settings::CloudSyncStatus;
use crate::AppState;

#[tauri::command]
pub fn get_cloud_status(state: State<'_, AppState>) -> Result<CloudSyncStatus, String> {
    state
        .settings_service
        .get_settings_bundle()
        .map(|bundle| bundle.cloud_status)
        .map_err(|error| error.to_string())
}
