use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiAnalyzeRequest {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiTransactionSuggestion {
    pub title: String,
    pub amount: Option<f64>,
    pub category: Option<String>,
    pub account: Option<String>,
    pub transaction_type: String,
    pub notes: Option<String>,
    pub confidence: f64,
    pub provider: String,
    pub model: String,
    pub used_fallback: bool,
    pub fallback_reason: Option<String>,
}
