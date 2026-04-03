use chrono::{DateTime, Utc};
use uuid::Uuid;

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
        let uid = Uuid::new_v4().to_string();
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;

        conn.execute(
            "INSERT INTO transactions (uid, title, amount, date, category, account, transaction_type, notes, synced, created_at, updated_at, deleted_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9, ?10, NULL)",
            (
                &uid,
                &input.title,
                input.amount,
                input.date.to_rfc3339(),
                &input.category,
                &input.account,
                &input.transaction_type,
                &input.notes,
                created_at.to_rfc3339(),
                created_at.to_rfc3339(),
            ),
        )?;

        Ok(Transaction {
            id: conn.last_insert_rowid(),
            uid,
            title: input.title,
            amount: input.amount,
            date: input.date,
            category: input.category,
            account: input.account,
            transaction_type: input.transaction_type,
            notes: input.notes,
            synced: false,
            created_at,
            updated_at: created_at,
            deleted_at: None,
        })
    }

    pub fn get_all(&self) -> AppResult<Vec<Transaction>> {
        self.get_transactions(false)
    }

    pub fn get_all_including_deleted(&self) -> AppResult<Vec<Transaction>> {
        self.get_transactions(true)
    }

    fn get_transactions(&self, include_deleted: bool) -> AppResult<Vec<Transaction>> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        let sql = if include_deleted {
            "SELECT id, uid, title, amount, date, category, account, transaction_type, notes, synced, created_at, updated_at, deleted_at
             FROM transactions
             ORDER BY date DESC, id DESC"
        } else {
            "SELECT id, uid, title, amount, date, category, account, transaction_type, notes, synced, created_at, updated_at, deleted_at
             FROM transactions
             WHERE deleted_at IS NULL
             ORDER BY date DESC, id DESC"
        };
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map([], |row| map_transaction(row))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn update(&self, id: i64, input: TransactionInput) -> AppResult<Transaction> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;

        let (uid, created_at) = conn.query_row(
            "SELECT uid, created_at FROM transactions WHERE id = ?1",
            [id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )?;
        let updated_at = Utc::now();

        conn.execute(
            "UPDATE transactions
             SET title = ?1, amount = ?2, date = ?3, category = ?4, account = ?5, transaction_type = ?6, notes = ?7, updated_at = ?8, synced = 0, deleted_at = NULL
             WHERE id = ?9",
            (
                &input.title,
                input.amount,
                input.date.to_rfc3339(),
                &input.category,
                &input.account,
                &input.transaction_type,
                &input.notes,
                updated_at.to_rfc3339(),
                id,
            ),
        )?;

        Ok(Transaction {
            id,
            uid,
            title: input.title,
            amount: input.amount,
            date: input.date,
            category: input.category,
            account: input.account,
            transaction_type: input.transaction_type,
            notes: input.notes,
            synced: false,
            created_at: parse_datetime(0, &created_at)?,
            updated_at,
            deleted_at: None,
        })
    }

    pub fn delete(&self, id: i64) -> AppResult<()> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        let deleted_at = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE transactions SET deleted_at = ?1, updated_at = ?1, synced = 0 WHERE id = ?2",
            (&deleted_at, id),
        )?;
        Ok(())
    }

    pub fn upsert_sync_record(&self, transaction: &Transaction) -> AppResult<()> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO transactions (uid, title, amount, date, category, account, transaction_type, notes, synced, created_at, updated_at, deleted_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9, ?10, ?11)
             ON CONFLICT(uid) DO UPDATE SET
               title = excluded.title,
               amount = excluded.amount,
               date = excluded.date,
               category = excluded.category,
               account = excluded.account,
               transaction_type = excluded.transaction_type,
               notes = excluded.notes,
               synced = 1,
               created_at = excluded.created_at,
               updated_at = excluded.updated_at,
               deleted_at = excluded.deleted_at",
            (
                &transaction.uid,
                &transaction.title,
                transaction.amount,
                transaction.date.to_rfc3339(),
                &transaction.category,
                &transaction.account,
                &transaction.transaction_type,
                &transaction.notes,
                transaction.created_at.to_rfc3339(),
                transaction.updated_at.to_rfc3339(),
                transaction.deleted_at.map(|value| value.to_rfc3339()),
            ),
        )?;
        Ok(())
    }
}

fn map_transaction(row: &rusqlite::Row<'_>) -> Result<Transaction, rusqlite::Error> {
    let date: String = row.get(4)?;
    let created_at: String = row.get(10)?;
    let updated_at: String = row.get(11)?;
    let deleted_at: Option<String> = row.get(12)?;
    Ok(Transaction {
        id: row.get(0)?,
        uid: row.get(1)?,
        title: row.get(2)?,
        amount: row.get(3)?,
        date: parse_datetime(4, &date)?,
        category: row.get(5)?,
        account: row.get(6)?,
        transaction_type: row.get(7)?,
        notes: row.get(8)?,
        synced: row.get::<_, i64>(9)? == 1,
        created_at: parse_datetime(10, &created_at)?,
        updated_at: parse_datetime(11, &updated_at)?,
        deleted_at: deleted_at
            .as_deref()
            .map(|value| parse_datetime(12, value))
            .transpose()?,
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
