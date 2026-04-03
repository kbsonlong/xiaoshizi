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
        let parsed = ParsedReceipt::from_text(normalized);
        let transaction_type = infer_transaction_type(normalized, &parsed);
        let amount = extract_amount(normalized, &parsed, &transaction_type);
        let category = infer_category(normalized, &parsed, &transaction_type, categories);
        let title = build_title(normalized, &parsed, category.as_deref(), &transaction_type);
        let notes = build_notes(&parsed);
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
            notes,
            confidence: estimate_confidence(amount, parsed.title_candidate.as_deref()),
            provider: "local".into(),
            model,
            used_fallback: true,
            fallback_reason,
            source_text: Some(normalized.to_string()),
        }
    }
}

#[derive(Debug)]
struct ParsedReceipt {
    lines: Vec<String>,
    title_candidate: Option<String>,
    expense_amounts: Vec<f64>,
    income_amounts: Vec<f64>,
}

impl ParsedReceipt {
    fn from_text(text: &str) -> Self {
        let lines = text
            .lines()
            .map(normalize_line)
            .filter(|line| !line.is_empty())
            .take_while(|line| !is_notes_boundary_line(line))
            .collect::<Vec<_>>();

        let title_candidate = lines.iter().find_map(|line| infer_title_from_line(line));

        let mut expense_amounts = Vec::new();
        let mut income_amounts = Vec::new();
        for line in &lines {
            if looks_like_datetime_line(line) {
                continue;
            }
            let amounts = extract_amounts_from_line(line);
            if amounts.is_empty() {
                continue;
            }

            if is_income_line(line) {
                income_amounts.extend(amounts);
                continue;
            }

            if is_expense_priority_line(line) {
                expense_amounts.extend(amounts);
                continue;
            }

            if !looks_like_noise_line(line) {
                expense_amounts.extend(amounts);
            }
        }

        Self {
            lines,
            title_candidate,
            expense_amounts,
            income_amounts,
        }
    }
}

fn normalize_line(line: &str) -> String {
    line.replace('\t', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

fn extract_amount(text: &str, parsed: &ParsedReceipt, transaction_type: &str) -> Option<f64> {
    let preferred_lines = parsed
        .lines
        .iter()
        .filter(|line| is_primary_amount_line(line))
        .cloned()
        .collect::<Vec<_>>();
    let mut preferred_amounts = Vec::new();
    for line in preferred_lines {
        preferred_amounts.extend(extract_amounts_from_line(&line));
    }
    if let Some(amount) = select_amount_candidate(preferred_amounts) {
        return Some(amount);
    }

    let mut amounts = if transaction_type == "income" {
        parsed.income_amounts.clone()
    } else {
        parsed.expense_amounts.clone()
    };

    if amounts.is_empty() {
        for line in &parsed.lines {
            if looks_like_noise_line(line) || looks_like_datetime_line(line) {
                continue;
            }
            amounts.extend(extract_amounts_from_line(line));
        }
    }

    if amounts.is_empty() {
        amounts.extend(extract_amounts_from_line(text));
    }

    select_amount_candidate(amounts)
}

fn infer_transaction_type(text: &str, parsed: &ParsedReceipt) -> String {
    let lowered = text.to_lowercase();
    let strong_income_keywords = ["工资到账", "收入", "报销", "奖金", "退款", "转入", "入账", "到账"];
    let expense_keywords = ["支出", "消费", "付款", "实付", "合计", "支付", "扣款", "外卖", "闪购"];

    if parsed.lines.iter().any(|line| is_negative_amount_line(line))
        || parsed.lines.iter().any(|line| is_expense_priority_line(line))
        || expense_keywords.iter().any(|keyword| lowered.contains(&keyword.to_lowercase()))
    {
        return "expense".into();
    }

    if parsed.lines.iter().any(|line| is_income_line(line))
        || strong_income_keywords
            .iter()
            .any(|keyword| lowered.contains(&keyword.to_lowercase()))
    {
        return "income".into();
    }

    "expense".into()
}

fn infer_category(
    text: &str,
    parsed: &ParsedReceipt,
    transaction_type: &str,
    categories: &[Category],
) -> Option<String> {
    let corpus = format!("{}\n{}", text.to_lowercase(), parsed.lines.join("\n").to_lowercase());
    let direct_match = categories
        .iter()
        .filter(|category| category.kind == transaction_type)
        .find(|category| corpus.contains(&category.name.to_lowercase()))
        .map(|category| category.name.clone());
    if direct_match.is_some() {
        return direct_match;
    }

    let keyword_map: &[(&[&str], &[&str])] = &[
        (&["咖啡", "奶茶", "早餐", "午餐", "晚餐", "外卖", "餐厅", "堂食", "米饭", "面", "火锅"], &["餐饮"]),
        (&["地铁", "打车", "公交", "停车", "高铁", "火车", "滴滴", "加油", "过路费"], &["交通"]),
        (&["超市", "便利店", "买菜", "水果", "零食", "商店", "购物", "淘宝", "京东", "拼多多", "抖音电商", "服饰", "女装"], &["购物", "居家"]),
        (&["房租", "水电", "物业", "燃气", "宽带", "家居", "日用"], &["居家"]),
        (&["工资", "薪资", "奖金", "报销"], &["工资"]),
        (&["副业", "佣金", "提现", "稿费"], &["副业"]),
    ];

    for (keywords, targets) in keyword_map {
        if keywords.iter().any(|keyword| corpus.contains(&keyword.to_lowercase())) {
            if let Some(category) = categories.iter().find(|item| {
                item.kind == transaction_type
                    && targets
                        .iter()
                        .any(|target| item.name.to_lowercase().contains(&target.to_lowercase()))
            }) {
                return Some(category.name.clone());
            }
        }
    }

    categories
        .iter()
        .find(|category| {
            category.kind == transaction_type
                && if transaction_type == "income" {
                    category.name.contains("工资") || category.name.contains("副业")
                } else {
                    category.name.contains("餐饮")
                        || category.name.contains("交通")
                        || category.name.contains("居家")
                }
        })
        .map(|category| category.name.clone())
        .or_else(|| {
            categories
                .iter()
                .find(|category| category.kind == transaction_type)
                .map(|category| category.name.clone())
        })
}

fn build_title(
    text: &str,
    parsed: &ParsedReceipt,
    category: Option<&str>,
    transaction_type: &str,
) -> String {
    if let Some(title) = parsed.title_candidate.as_deref() {
        return truncate_title(title);
    }

    if let Some(line) = parsed.lines.iter().find(|line| !looks_like_noise_line(line)) {
        return truncate_title(line);
    }

    let compact = text.split_whitespace().collect::<String>();
    if !compact.is_empty() {
        return truncate_title(&compact);
    }

    match (transaction_type, category) {
        ("income", Some(category)) => format!("{}收入", category),
        ("expense", Some(category)) => format!("{}支出", category),
        ("income", None) => "AI识别收入".into(),
        _ => "AI识别支出".into(),
    }
}

fn truncate_title(title: &str) -> String {
    title.chars().take(20).collect::<String>()
}

fn build_notes(parsed: &ParsedReceipt) -> Option<String> {
    let lines = parsed
        .lines
        .iter()
        .filter(|line| !line.is_empty() && !looks_like_ui_only_line(line))
        .cloned()
        .collect::<Vec<_>>();

    if lines.is_empty() {
        None
    } else {
        Some(format!("AI识别自: {}", lines.join("\n")))
    }
}

fn estimate_confidence(amount: Option<f64>, title: Option<&str>) -> f64 {
    match (amount, title) {
        (Some(_), Some(_)) => 0.88,
        (Some(_), None) => 0.76,
        (None, Some(_)) => 0.68,
        (None, None) => 0.54,
    }
}

fn infer_title_from_line(line: &str) -> Option<String> {
    if looks_like_noise_line(line) || line.chars().count() < 2 {
        return None;
    }

    if line.contains("亲属卡交易") {
        return Some(line.to_string());
    }

    if line.contains("淘宝闪购") || line == "闪购" {
        return Some("淘宝闪购".into());
    }

    let preferred_prefixes = ["商户", "商家", "摘要", "名称", "商品", "项目"];
    for prefix in preferred_prefixes {
        if let Some(value) = line.strip_prefix(prefix) {
            let candidate = value.trim_start_matches([':', '：', ' ']).trim();
            if !candidate.is_empty() && !looks_like_noise_line(candidate) {
                return Some(candidate.to_string());
            }
        }
    }

    if contains_cjk(line) && !line.chars().all(|ch| ch.is_ascii_digit() || matches!(ch, ':' | '-' | '/' | '.')) {
        return Some(line.to_string());
    }

    None
}

fn extract_amounts_from_line(line: &str) -> Vec<f64> {
    let chars = line.chars().collect::<Vec<_>>();
    let mut index = 0_usize;
    let mut result = Vec::new();

    while index < chars.len() {
        let ch = chars[index];
        let prev = if index > 0 { Some(chars[index - 1]) } else { None };
        let sign = if ch == '-' || ch == '+' { Some(ch) } else { None };
        let start_index = if sign.is_some() { index + 1 } else { index };
        let start_char = chars.get(start_index).copied();
        let valid_start = start_char.is_some_and(|current| current.is_ascii_digit())
            && !matches!(prev, Some(prev) if prev.is_ascii_digit())
            && !matches!(prev, Some(prev) if prev == ':');
        if !valid_start {
            index += 1;
            continue;
        }

        let mut buffer = String::new();
        if let Some(sign) = sign {
            buffer.push(sign);
        }
        let mut dot_count = 0;
        let mut cursor = start_index;
        while cursor < chars.len() {
            let current = chars[cursor];
            if current.is_ascii_digit() {
                buffer.push(current);
                cursor += 1;
                continue;
            }
            if current == '.' && dot_count == 0 {
                dot_count += 1;
                buffer.push(current);
                cursor += 1;
                continue;
            }
            break;
        }

        index = cursor;
        if !looks_like_amount_token(&buffer) {
            continue;
        }
        if let Ok(value) = buffer.parse::<f64>() {
            result.push(value.abs());
        }
    }

    result
}

fn looks_like_amount_token(token: &str) -> bool {
    let normalized = token.trim_start_matches(['-', '+']);
    if normalized.is_empty() || normalized.starts_with('.') || normalized.ends_with('.') {
        return false;
    }

    let digits = normalized.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digits == 0 {
        return false;
    }

    if normalized.contains('.') {
        let decimals = normalized.split('.').nth(1).unwrap_or_default();
        return (1..=2).contains(&decimals.len());
    }

    digits <= 6
}

fn looks_like_noise_line(line: &str) -> bool {
    let lowered = line.to_lowercase();
    let noise_keywords = [
        "全部账单",
        "账单详情",
        "账单管理",
        "账单分类",
        "标签",
        "计入收支",
        "备注",
        "点击写备注",
        "联系商家",
        "查看往来记录",
        "往来流水证明",
        "开通记账本",
        "自动生成标签统计报告",
        "更多",
        "请选择",
        "立即领取",
        "积分",
        "aa收款",
        "订单号",
        "流水号",
        "交易单号",
        "交易用户",
        "参考号",
        "时间",
        "日期",
        "收银员",
        "门店",
        "谢谢惠顾",
        "欢迎下次",
        "支付方式",
        "支付场景",
        "当前状态",
        "状态",
        "账号",
        "尾号",
        "中国",
        "电话",
        "银行卡(",
    ];

    if noise_keywords.iter().any(|keyword| lowered.contains(keyword)) {
        return true;
    }

    let digit_count = line.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digit_count >= 8 && !contains_cjk(line) {
        return true;
    }

    false
}

fn looks_like_ui_only_line(line: &str) -> bool {
    let ui_only_keywords = [
        "账单管理",
        "账单分类",
        "标签",
        "计入收支",
        "备注",
        "点击写备注",
        "联系商家",
        "查看往来记录",
        "往来流水证明",
        "开通记账本",
        "自动生成标签统计报告",
        "更多",
        "请选择",
        "立即领取",
        "积分",
        "aa收款",
    ];
    let lowered = line.to_lowercase();
    ui_only_keywords
        .iter()
        .any(|keyword| lowered.contains(&keyword.to_lowercase()))
}

fn is_notes_boundary_line(line: &str) -> bool {
    let boundary_keywords = ["备注", "点击写备注", "联系商家", "查看往来记录", "往来流水证明"];
    boundary_keywords.iter().any(|keyword| line.contains(keyword))
}

fn is_primary_amount_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || looks_like_datetime_line(trimmed) || looks_like_noise_line(trimmed) {
        return false;
    }

    let amount_like = extract_amounts_from_line(trimmed);
    if amount_like.is_empty() {
        return false;
    }

    let has_explicit_amount_marker = trimmed.starts_with('-')
        || trimmed.starts_with('+')
        || trimmed.starts_with('¥')
        || trimmed.starts_with('￥')
        || trimmed.contains('.');
    if has_explicit_amount_marker {
        return true;
    }

    let digit_only = trimmed
        .chars()
        .all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | '-' | '+'));
    digit_only && trimmed.chars().count() >= 5
}

fn select_amount_candidate(mut amounts: Vec<f64>) -> Option<f64> {
    amounts.retain(|value| *value > 0.0 && *value < 100_000.0);
    amounts.sort_by(|left, right| right.partial_cmp(left).unwrap_or(std::cmp::Ordering::Equal));
    amounts.into_iter().find(|value| *value > 0.0)
}

fn looks_like_datetime_line(line: &str) -> bool {
    let datetime_keywords = ["时间", "日期", "下单", "支付时间", "交易时间"];
    if datetime_keywords.iter().any(|keyword| line.contains(keyword)) {
        return true;
    }

    let digit_count = line.chars().filter(|ch| ch.is_ascii_digit()).count();
    (line.contains('-') || line.contains('/') || line.contains(':')) && digit_count >= 6
}

fn is_income_line(line: &str) -> bool {
    if looks_like_noise_line(line) {
        return false;
    }

    let strong_income_keywords = [
        "工资到账",
        "入账金额",
        "到账金额",
        "退款金额",
        "已收款",
        "收款金额",
        "转入",
        "报销",
        "奖金",
    ];
    strong_income_keywords.iter().any(|keyword| line.contains(keyword))
}

fn is_expense_priority_line(line: &str) -> bool {
    if is_income_line(line) {
        return false;
    }

    let expense_keywords = ["实付", "合计", "应付", "支付", "扣款", "消费", "金额", "总计"];
    expense_keywords.iter().any(|keyword| line.contains(keyword))
}

fn is_negative_amount_line(line: &str) -> bool {
    let trimmed = line.trim();
    !trimmed.is_empty() && trimmed.starts_with('-') && !extract_amounts_from_line(trimmed).is_empty()
}

fn contains_cjk(text: &str) -> bool {
    text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn sample_categories() -> Vec<Category> {
        vec![
            Category {
                id: 1,
                name: "餐饮".into(),
                kind: "expense".into(),
                color: None,
                created_at: Utc::now(),
            },
            Category {
                id: 2,
                name: "交通".into(),
                kind: "expense".into(),
                color: None,
                created_at: Utc::now(),
            },
            Category {
                id: 3,
                name: "居家".into(),
                kind: "expense".into(),
                color: None,
                created_at: Utc::now(),
            },
            Category {
                id: 4,
                name: "工资".into(),
                kind: "income".into(),
                color: None,
                created_at: Utc::now(),
            },
            Category {
                id: 5,
                name: "副业".into(),
                kind: "income".into(),
                color: None,
                created_at: Utc::now(),
            },
        ]
    }

    #[test]
    fn extract_amount_prefers_receipt_total() {
        let parsed = ParsedReceipt::from_text(
            "霸王茶姬\n订单号 202604030001\n实付金额 ￥18.00\n支付时间 2026-04-03 12:01",
        );
        assert_eq!(
            extract_amount("霸王茶姬\n实付金额 ￥18.00", &parsed, "expense"),
            Some(18.0)
        );
    }

    #[test]
    fn title_prefers_merchant_line() {
        let parsed = ParsedReceipt::from_text(
            "商户：麦当劳\n订单号 1234567890\n合计 32.00",
        );
        assert_eq!(
            build_title("商户：麦当劳\n订单号 1234567890\n合计 32.00", &parsed, Some("餐饮"), "expense"),
            "麦当劳"
        );
    }

    #[test]
    fn analyze_text_infers_expense_fields_from_receipt() {
        let engine = NlpEngine::new(&LocalAiConfig {
            enabled: true,
            model_name: "minilm".into(),
            model_path: "missing.onnx".into(),
        });
        let suggestion = engine.analyze_text(
            "美团外卖\n黄焖鸡米饭\n实付金额 25.80\n支付方式 微信支付",
            &sample_categories(),
            "微信",
            None,
        );

        assert_eq!(suggestion.amount, Some(25.8));
        assert_eq!(suggestion.category.as_deref(), Some("餐饮"));
        assert_eq!(suggestion.title, "美团外卖");
        assert_eq!(suggestion.transaction_type, "expense");
    }

    #[test]
    fn analyze_text_infers_income_fields() {
        let engine = NlpEngine::new(&LocalAiConfig {
            enabled: true,
            model_name: "minilm".into(),
            model_path: "missing.onnx".into(),
        });
        let suggestion = engine.analyze_text(
            "工资到账\n入账金额 5000.00\n招商银行尾号1234",
            &sample_categories(),
            "银行卡",
            None,
        );

        assert_eq!(suggestion.amount, Some(5000.0));
        assert_eq!(suggestion.category.as_deref(), Some("工资"));
        assert_eq!(suggestion.transaction_type, "income");
    }

    #[test]
    fn analyze_text_handles_family_card_receipt() {
        let engine = NlpEngine::new(&LocalAiConfig {
            enabled: true,
            model_name: "minilm".into(),
            model_path: "missing.onnx".into(),
        });
        let suggestion = engine.analyze_text(
            "13:20
94
全部账单
亲属卡交易-李福利
-49.99
当前状态
支付成功
支付场景
抖音电商商家
商户简称
滢棉似锦服饰
支付时间
2026年4月3日 01:47:42
支付方式
招商银行(8915)
交易单号
4500000143202604033901643898",
            &sample_categories(),
            "微信",
            None,
        );

        assert_eq!(suggestion.title, "亲属卡交易-李福利");
        assert_eq!(suggestion.amount, Some(49.99));
        assert_eq!(suggestion.category.as_deref(), Some("居家"));
        assert_eq!(suggestion.transaction_type, "expense");
    }

    #[test]
    fn analyze_text_handles_alipay_flash_purchase_receipt() {
        let engine = NlpEngine::new(&LocalAiConfig {
            enabled: true,
            model_name: "minilm".into(),
            model_path: "missing.onnx".into(),
        });
        let suggestion = engine.analyze_text(
            "账单详情
闪购
淘宝闪购
-11.44
交易成功
支付时间 2026-03-31 18:56:44
付款方式 招商银行信用卡(4679)
商品说明 CoCo都可(番禺永旺广场店)外卖订单
支付奖励 立即领取02积分
账单管理
账单分类 餐饮美食
标签 请选择
计入收支
备注
AA收款
往来流水证明",
            &sample_categories(),
            "支付宝",
            None,
        );

        assert_eq!(suggestion.title, "淘宝闪购");
        assert_eq!(suggestion.amount, Some(11.44));
        assert_eq!(suggestion.category.as_deref(), Some("餐饮"));
        assert_eq!(suggestion.transaction_type, "expense");
        let notes = suggestion.notes.expect("notes should exist");
        assert!(notes.contains("淘宝闪购"));
        assert!(!notes.contains("备注"));
        assert!(!notes.contains("联系商家"));
        assert!(!notes.contains("AA收款"));
    }
}
