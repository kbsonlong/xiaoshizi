use chrono::{DateTime, Utc};

use crate::database::connection::Database;
use crate::error::{AppError, AppResult};
use crate::models::category::Category;

pub struct CategoryRepository {
    db: Database,
}

impl CategoryRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn get_all(&self) -> AppResult<Vec<Category>> {
        let connection = self.db.connection();
        let conn = connection
            .lock()
            .map_err(|_| AppError::Message("database lock poisoned".into()))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, kind, color, created_at FROM categories ORDER BY kind ASC, id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let created_at: String = row.get(4)?;
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                kind: row.get(2)?,
                color: row.get(3)?,
                created_at: DateTime::parse_from_rfc3339(&created_at)
                    .map(|value| value.with_timezone(&Utc))
                    .map_err(|error| {
                        rusqlite::Error::FromSqlConversionFailure(
                            4,
                            rusqlite::types::Type::Text,
                            Box::new(error),
                        )
                    })?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }
}
