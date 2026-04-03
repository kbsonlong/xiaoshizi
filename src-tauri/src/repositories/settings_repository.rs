use chrono::Utc;

use crate::database::connection::Database;
use crate::error::{AppError, AppResult};

pub struct SettingsRepository {
    db: Database,
}

impl SettingsRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn get_value(&self, key: &str) -> AppResult<Option<String>> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;

        let mut stmt = conn.prepare("SELECT value FROM app_settings WHERE key = ?1")?;
        let mut rows = stmt.query([key])?;

        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set_value(&self, key: &str, value: &str) -> AppResult<()> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        let updated_at = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO app_settings (key, value, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            (key, value, updated_at.as_str()),
        )?;

        Ok(())
    }
}
