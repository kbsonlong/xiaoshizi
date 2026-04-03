use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("invalid datetime: {0}")]
    Chrono(#[from] chrono::ParseError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Anyhow(#[from] anyhow::Error),
    #[error("{0}")]
    Message(String),
}

pub type AppResult<T> = Result<T, AppError>;

pub fn format_error(error: &AppError) -> String {
    match error {
        AppError::Anyhow(inner) => format!("{inner:#}"),
        _ => error.to_string(),
    }
}
