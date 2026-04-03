use serde::{Deserialize, Serialize};

use crate::models::transaction::Transaction;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudLedger {
    pub exported_at: String,
    pub app: String,
    pub version: String,
    pub transactions: Vec<Transaction>,
}
