use crate::models::ai::AiTransactionSuggestion;
use crate::models::category::Category;
use crate::models::settings::LocalAiConfig;

pub struct NlpEngine {
    model_name: String,
    model_path: String,
}

impl NlpEngine {
    pub fn new(config: &LocalAiConfig) -> Self {
        Self {
            model_name: config.model_name.clone(),
            model_path: config.model_path.clone(),
        }
    }

    pub fn analyze_text(
        &self,
        text: &str,
        categories: &[Category],
        default_account: &str,
        fallback_reason: Option<String>,
    ) -> AiTransactionSuggestion {
        let normalized = text.trim();
        let amount = extract_amount(normalized);
        let transaction_type = infer_transaction_type(normalized);
        let category = infer_category(normalized, &transaction_type, categories);
        let title = build_title(normalized, category.as_deref(), &transaction_type);
        let model = if std::path::Path::new(&self.model_path).exists() {
            format!("{} (onnx)", self.model_name)
        } else {
            format!("{} (rule-fallback)", self.model_name)
        };

        AiTransactionSuggestion {
            title,
            amount,
            category,
            account: Some(default_account.to_string()),
            transaction_type,
            notes: Some(format!("AI识别自: {}", normalized)),
            confidence: if amount.is_some() { 0.82 } else { 0.63 },
            provider: "local".into(),
            model,
            used_fallback: true,
            fallback_reason,
            source_text: Some(normalized.to_string()),
        }
    }
}

fn extract_amount(text: &str) -> Option<f64> {
    let mut buffer = String::new();
    let mut started = false;
    for ch in text.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            buffer.push(ch);
            started = true;
        } else if started {
            break;
        }
    }

    if buffer.is_empty() {
        None
    } else {
        buffer.parse::<f64>().ok().filter(|value| *value > 0.0)
    }
}

fn infer_transaction_type(text: &str) -> String {
    let income_keywords = ["工资", "收入", "报销", "奖金", "退款", "转入", "收款"];
    if income_keywords.iter().any(|keyword| text.contains(keyword)) {
        "income".into()
    } else {
        "expense".into()
    }
}

fn infer_category(text: &str, transaction_type: &str, categories: &[Category]) -> Option<String> {
    let lowered = text.to_lowercase();
    let candidates = categories
        .iter()
        .filter(|category| category.kind == transaction_type);

    for category in candidates {
        if lowered.contains(&category.name.to_lowercase()) {
            return Some(category.name.clone());
        }
    }

    let keyword_map: &[(&[&str], &str)] = &[
        (&["咖啡", "奶茶", "早餐", "午餐", "晚餐", "外卖"], "餐饮"),
        (&["地铁", "打车", "公交", "停车", "高铁"], "交通"),
        (&["超市", "买菜", "水果", "零食"], "购物"),
        (&["房租", "水电", "物业"], "居住"),
        (&["工资", "奖金", "报销"], "工资"),
    ];

    for (keywords, target) in keyword_map {
        if keywords.iter().any(|keyword| text.contains(keyword)) {
            if let Some(category) = categories
                .iter()
                .find(|item| item.kind == transaction_type && item.name.contains(target))
            {
                return Some(category.name.clone());
            }
        }
    }

    categories
        .iter()
        .find(|category| category.kind == transaction_type)
        .map(|category| category.name.clone())
}

fn build_title(text: &str, category: Option<&str>, transaction_type: &str) -> String {
    let trimmed = text.trim();
    if let Some(fragment) = trimmed
        .split(['，', ',', '。'])
        .find(|part| !part.trim().is_empty())
    {
        let cleaned = fragment.trim();
        if cleaned.chars().count() <= 20 {
            return cleaned.to_string();
        }
    }

    match (transaction_type, category) {
        ("income", Some(category)) => format!("{}收入", category),
        ("expense", Some(category)) => format!("{}支出", category),
        ("income", None) => "AI识别收入".into(),
        _ => "AI识别支出".into(),
    }
}
