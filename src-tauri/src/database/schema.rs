use rusqlite::Connection;

use crate::error::AppResult;

pub fn run_migrations(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            amount REAL NOT NULL,
            date TEXT NOT NULL,
            category TEXT NOT NULL,
            account TEXT NOT NULL,
            transaction_type TEXT NOT NULL,
            notes TEXT,
            synced INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            kind TEXT NOT NULL,
            color TEXT,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        ",
    )?;

    let category_count: i64 = conn.query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))?;

    if category_count == 0 {
        let now = chrono::Utc::now().to_rfc3339();
        let defaults = [
            ("餐饮", "expense", "#f97316"),
            ("交通", "expense", "#ef4444"),
            ("居家", "expense", "#f59e0b"),
            ("工资", "income", "#10b981"),
            ("副业", "income", "#14b8a6"),
        ];

        for (name, kind, color) in defaults {
            conn.execute(
                "INSERT INTO categories (name, kind, color, created_at) VALUES (?1, ?2, ?3, ?4)",
                (name, kind, color, now.as_str()),
            )?;
        }
    }

    Ok(())
}
