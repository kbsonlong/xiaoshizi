use tauri::State;

use crate::models::category::Category;
use crate::models::transaction::{Transaction, TransactionInput};
use crate::AppState;

#[tauri::command]
pub fn create_transaction(
    input: TransactionInput,
    state: State<'_, AppState>,
) -> Result<Transaction, String> {
    state
        .transaction_service
        .create_transaction(input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_all_transactions(state: State<'_, AppState>) -> Result<Vec<Transaction>, String> {
    state
        .transaction_service
        .get_all_transactions()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_transaction(
    id: i64,
    input: TransactionInput,
    state: State<'_, AppState>,
) -> Result<Transaction, String> {
    state
        .transaction_service
        .update_transaction(id, input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_transaction(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    state
        .transaction_service
        .delete_transaction(id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_categories(state: State<'_, AppState>) -> Result<Vec<Category>, String> {
    state
        .category_service
        .get_categories()
        .map_err(|error| error.to_string())
}
