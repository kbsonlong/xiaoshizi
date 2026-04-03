use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: i64,
    pub uid: String,
    pub title: String,
    pub amount: f64,
    pub date: DateTime<Utc>,
    pub category: String,
    pub account: String,
    pub transaction_type: String,
    pub notes: Option<String>,
    pub synced: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionInput {
    pub title: String,
    pub amount: f64,
    pub date: DateTime<Utc>,
    pub category: String,
    pub account: String,
    pub transaction_type: String,
    pub notes: Option<String>,
}
