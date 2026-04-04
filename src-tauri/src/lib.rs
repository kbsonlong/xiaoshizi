mod ai;
mod cloud;
mod commands;
mod database;
mod error;
mod models;
mod repositories;
mod services;

use commands::ai::{analyze_transaction_image, analyze_transaction_text, get_ai_status};
use commands::asr::{asr_start_listening, asr_stop_listening};
use commands::cloud::get_cloud_status;
use commands::settings::{
    get_settings_bundle, run_cloud_sync, save_ai_settings, save_cloud_sync_config,
    save_local_preferences, test_cloud_sync_config,
};
use commands::transaction::{
    create_transaction, delete_transaction, get_all_transactions, get_categories,
    update_transaction,
};
use database::connection::Database;
use services::ai_service::AIService;
use services::asr_service::AsrService;
use services::category_service::CategoryService;
use services::settings_service::SettingsService;
use services::transaction_service::TransactionService;
use tauri::Manager;

pub struct AppState {
    pub transaction_service: TransactionService,
    pub category_service: CategoryService,
    pub settings_service: SettingsService,
    pub ai_service: AIService,
    pub asr_service: AsrService,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt().with_target(false).init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app.path().app_local_data_dir()?;
            let db_path = app_data_dir.join("xiaoshizi.db");
            let ocr_models_dir = app_data_dir.join("models").join("ocr");
            let nlp_models_dir = app_data_dir.join("models").join("nlp");
            let asr_models_dir = app_data_dir.join("models").join("asr");

            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let db = Database::new(db_path)?;
            let settings_service = SettingsService::new(db.clone());
            settings_service.migrate_settings_format()?;

            app.manage(AppState {
                transaction_service: TransactionService::new(db.clone()),
                category_service: CategoryService::new(db.clone()),
                settings_service,
                ai_service: AIService::new(ocr_models_dir, nlp_models_dir),
                asr_service: AsrService::new(app.handle().clone(), asr_models_dir),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_transaction,
            get_all_transactions,
            update_transaction,
            delete_transaction,
            get_categories,
            get_settings_bundle,
            run_cloud_sync,
            save_cloud_sync_config,
            save_ai_settings,
            save_local_preferences,
            test_cloud_sync_config,
            get_cloud_status,
            get_ai_status,
            analyze_transaction_text,
            analyze_transaction_image,
            asr_start_listening,
            asr_stop_listening
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
