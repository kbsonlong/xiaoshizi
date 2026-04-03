mod ai;
mod cloud;
mod commands;
mod database;
mod error;
mod models;
mod repositories;
mod services;

use commands::ai::get_ai_status;
use commands::cloud::get_cloud_status;
use commands::settings::{
    get_settings_bundle, run_cloud_sync, save_cloud_sync_config,
    save_local_preferences, test_cloud_sync_config,
};
use commands::transaction::{
    create_transaction, delete_transaction, get_all_transactions, get_categories,
    update_transaction,
};
use database::connection::Database;
use services::category_service::CategoryService;
use services::settings_service::SettingsService;
use services::transaction_service::TransactionService;
use tauri::Manager;

pub struct AppState {
    pub transaction_service: TransactionService,
    pub category_service: CategoryService,
    pub settings_service: SettingsService,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt().with_target(false).init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db_path = app.path().app_local_data_dir()?.join("xiaoshizi.db");

            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let db = Database::new(db_path)?;

            app.manage(AppState {
                transaction_service: TransactionService::new(db.clone()),
                category_service: CategoryService::new(db.clone()),
                settings_service: SettingsService::new(db),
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
            save_local_preferences,
            test_cloud_sync_config,
            get_cloud_status,
            get_ai_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
