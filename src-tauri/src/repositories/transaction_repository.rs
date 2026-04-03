use chrono::{DateTime, Utc};

use crate::database::connection::Database;
use crate::error::{AppError, AppResult};
use crate::models::transaction::{Transaction, TransactionInput};

pub struct TransactionRepository {
    db: Database,
}

impl TransactionRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn create(&self, input: TransactionInput) -> AppResult<Transaction> {
        let created_at = Utc::now();
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;

        conn.execute(
            "INSERT INTO transactions (title, amount, date, category, account, transaction_type, notes, synced, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)",
            (
                &input.title,
                input.amount,
                input.date.to_rfc3339(),
                &input.category,
                &input.account,
                &input.transaction_type,
                &input.notes,
                created_at.to_rfc3339(),
            ),
        )?;

        Ok(Transaction {
            id: conn.last_insert_rowid(),
            title: input.title,
            amount: input.amount,
            date: input.date,
            category: input.category,
            account: input.account,
            transaction_type: input.transaction_type,
            notes: input.notes,
            synced: false,
            created_at,
        })
    }

    pub fn get_all(&self) -> AppResult<Vec<Transaction>> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        let mut stmt = conn.prepare(
            "SELECT id, title, amount, date, category, account, transaction_type, notes, synced, created_at
             FROM transactions
             ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |row| map_transaction(row))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn update(&self, id: i64, input: TransactionInput) -> AppResult<Transaction> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;

        let created_at = conn.query_row(
            "SELECT created_at FROM transactions WHERE id = ?1",
            [id],
            |row| row.get::<_, String>(0),
        )?;

        conn.execute(
            "UPDATE transactions
             SET title = ?1, amount = ?2, date = ?3, category = ?4, account = ?5, transaction_type = ?6, notes = ?7
             WHERE id = ?8",
            (
                &input.title,
                input.amount,
                input.date.to_rfc3339(),
                &input.category,
                &input.account,
                &input.transaction_type,
                &input.notes,
                id,
            ),
        )?;

        Ok(Transaction {
            id,
            title: input.title,
            amount: input.amount,
            date: input.date,
            category: input.category,
            account: input.account,
            transaction_type: input.transaction_type,
            notes: input.notes,
            synced: false,
            created_at: parse_datetime(0, &created_at)?,
        })
    }

    pub fn delete(&self, id: i64) -> AppResult<()> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        conn.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
        Ok(())
    }
}

fn map_transaction(row: &rusqlite::Row<'_>) -> Result<Transaction, rusqlite::Error> {
    let date: String = row.get(3)?;
    let created_at: String = row.get(9)?;
    Ok(Transaction {
        id: row.get(0)?,
        title: row.get(1)?,
        amount: row.get(2)?,
        date: parse_datetime(3, &date)?,
        category: row.get(4)?,
        account: row.get(5)?,
        transaction_type: row.get(6)?,
        notes: row.get(7)?,
        synced: row.get::<_, i64>(8)? == 1,
        created_at: parse_datetime(9, &created_at)?,
    })
}

fn parse_datetime(index: usize, value: &str) -> Result<DateTime<Utc>, rusqlite::Error> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                index,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })
}
