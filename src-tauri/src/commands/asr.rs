use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn asr_start_listening(
    model_dir: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .asr_service
        .start(model_dir)
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn asr_stop_listening(state: State<'_, AppState>) -> Result<(), String> {
    state.asr_service.stop().map_err(|err| err.to_string())
}

