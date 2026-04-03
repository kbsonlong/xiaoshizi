use tauri::State;

use crate::models::settings::{
    AiSettings, CloudConfigTestResult, CloudSyncConfig, LocalPreferences,
    SettingsBundle,
};
use crate::AppState;

#[tauri::command]
pub fn get_settings_bundle(state: State<'_, AppState>) -> Result<SettingsBundle, String> {
    state
        .settings_service
        .get_settings_bundle()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_cloud_sync_config(
    config: CloudSyncConfig,
    state: State<'_, AppState>,
) -> Result<SettingsBundle, String> {
    state
        .settings_service
        .save_cloud_sync_config(config)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_local_preferences(
    preferences: LocalPreferences,
    state: State<'_, AppState>,
) -> Result<SettingsBundle, String> {
    state
        .settings_service
        .save_local_preferences(preferences)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn save_ai_settings(
    settings: AiSettings,
    state: State<'_, AppState>,
) -> Result<SettingsBundle, String> {
    state
        .settings_service
        .save_ai_settings(settings)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn test_cloud_sync_config(
    config: CloudSyncConfig,
    state: State<'_, AppState>,
) -> Result<CloudConfigTestResult, String> {
    state
        .settings_service
        .test_cloud_sync_config(config)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn run_cloud_sync(state: State<'_, AppState>) -> Result<SettingsBundle, String> {
    let transactions = state
        .transaction_service
        .get_all_transactions_including_deleted()
        .map_err(|error| error.to_string())?;

    state
        .settings_service
        .run_cloud_sync(&transactions)
        .map_err(|error| error.to_string())
}
