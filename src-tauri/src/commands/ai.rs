use tauri::State;

use crate::error::format_error;
use crate::models::ai::{AiAnalyzeRequest, AiImageAnalyzeRequest, AiTransactionSuggestion};
use crate::AppState;

#[tauri::command]
pub fn get_ai_status(state: State<'_, AppState>) -> Result<String, String> {
    let settings = state
        .settings_service
        .get_ai_settings()
        .map_err(|error| format_error(&error))?;

    let message = if settings.cloud.enabled && !settings.cloud.api_key.trim().is_empty() {
        format!(
            "云端 AI 已启用，默认模型 {}，失败时回退 {}",
            settings.cloud.model, settings.local.model_name
        )
    } else {
        format!("云端 AI 未启用，当前使用本地 {}", settings.local.model_name)
    };

    Ok(message)
}

#[tauri::command]
pub fn analyze_transaction_text(
    request: AiAnalyzeRequest,
    state: State<'_, AppState>,
) -> Result<AiTransactionSuggestion, String> {
    let settings = state
        .settings_service
        .get_ai_settings()
        .map_err(|error| format_error(&error))?;
    let preferences = state
        .settings_service
        .get_local_preferences()
        .map_err(|error| format_error(&error))?;
    let categories = state
        .category_service
        .get_categories()
        .map_err(|error| format_error(&error))?;

    state
        .ai_service
        .analyze_transaction_text(
            request,
            &settings,
            &categories,
            &preferences.default_account,
        )
        .map_err(|error| format_error(&error))
}

#[tauri::command]
pub async fn analyze_transaction_image(
    request: AiImageAnalyzeRequest,
    state: State<'_, AppState>,
) -> Result<AiTransactionSuggestion, String> {
    let settings = state
        .settings_service
        .get_ai_settings()
        .map_err(|error| format_error(&error))?;
    let preferences = state
        .settings_service
        .get_local_preferences()
        .map_err(|error| format_error(&error))?;
    let categories = state
        .category_service
        .get_categories()
        .map_err(|error| format_error(&error))?;
    let ai_service = state.ai_service.clone();
    let default_account = preferences.default_account.clone();

    tauri::async_runtime::spawn_blocking(move || {
        ai_service.analyze_transaction_image(
            request,
            &settings,
            &categories,
            &default_account,
        )
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| format_error(&error))
}
