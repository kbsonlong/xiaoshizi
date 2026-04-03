use crate::database::connection::Database;
use crate::error::{AppError, AppResult};
use crate::models::transaction::{Transaction, TransactionInput};
use crate::repositories::transaction_repository::TransactionRepository;

pub struct TransactionService {
    repo: TransactionRepository,
}

impl TransactionService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: TransactionRepository::new(db),
        }
    }

    pub fn create_transaction(&self, input: TransactionInput) -> AppResult<Transaction> {
        validate_transaction_input(&input)?;
        self.repo.create(input)
    }

    pub fn update_transaction(&self, id: i64, input: TransactionInput) -> AppResult<Transaction> {
        validate_transaction_input(&input)?;
        self.repo.update(id, input)
    }

    pub fn get_all_transactions(&self) -> AppResult<Vec<Transaction>> {
        self.repo.get_all()
    }

    pub fn get_all_transactions_including_deleted(&self) -> AppResult<Vec<Transaction>> {
        self.repo.get_all_including_deleted()
    }

    pub fn delete_transaction(&self, id: i64) -> AppResult<()> {
        self.repo.delete(id)
    }

    pub fn upsert_synced_transaction(&self, transaction: &Transaction) -> AppResult<()> {
        self.repo.upsert_sync_record(transaction)
    }
}

fn validate_transaction_input(input: &TransactionInput) -> AppResult<()> {
    if input.title.trim().is_empty() {
        return Err(AppError::Message("transaction title is required".into()));
    }
    if input.amount <= 0.0 {
        return Err(AppError::Message(
            "transaction amount must be positive".into(),
        ));
    }
    if !matches!(input.transaction_type.as_str(), "expense" | "income") {
        return Err(AppError::Message("transaction type is invalid".into()));
    }
    if input.category.trim().is_empty() {
        return Err(AppError::Message("transaction category is required".into()));
    }
    if input.account.trim().is_empty() {
        return Err(AppError::Message("transaction account is required".into()));
    }
    Ok(())
}
