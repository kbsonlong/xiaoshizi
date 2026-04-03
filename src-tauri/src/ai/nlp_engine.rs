use crate::ai::nlp_model_manager::NlpModelManager;
use crate::models::ai::AiTransactionSuggestion;
use crate::models::category::Category;
use crate::models::settings::LocalAiConfig;
use ort::{
    session::{builder::GraphOptimizationLevel, Session},
    value::Tensor,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};
use tokenizers::Tokenizer;

const MAX_SEQUENCE_LENGTH: usize = 256;
const ONNX_TRANSACTION_TYPE_THRESHOLD: f32 = 0.32;
const ONNX_CATEGORY_THRESHOLD: f32 = 0.28;

static ONNX_RUNTIME_CACHE: OnceLock<Mutex<HashMap<String, Arc<Mutex<OnnxTextEncoder>>>>> =
    OnceLock::new();

pub struct NlpEngine {
    model_name: String,
    model_path: String,
    model_manager: NlpModelManager,
}

struct OnnxTextEncoder {
    tokenizer: Tokenizer,
    session: Session,
    input_names: Vec<String>,
    output_names: Vec<String>,
}

#[derive(Debug, Clone)]
struct SemanticCandidate {
    label: String,
    prompt: String,
    kind: Option<String>,
}

#[derive(Debug, Clone)]
struct SemanticMatch {
    label: String,
    score: f32,
    kind: Option<String>,
}

#[derive(Debug, Clone)]
struct OnnxClassificationResult {
    transaction_type: Option<SemanticMatch>,
    category: Option<SemanticMatch>,
}

impl NlpEngine {
    pub fn new(config: &LocalAiConfig, model_manager: NlpModelManager) -> Self {
        Self {
            model_name: config.model_name.clone(),
            model_path: config.model_path.clone(),
            model_manager,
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
        let rule_transaction_type = infer_transaction_type(normalized, &parsed);
        let onnx_result = self.classify_with_onnx(normalized, &parsed, categories);
        let transaction_type =
            resolve_transaction_type(normalized, &parsed, &rule_transaction_type, onnx_result.as_ref());
        let amount = extract_amount(normalized, &parsed, &transaction_type);
        let category = resolve_category(
            normalized,
            &parsed,
            &transaction_type,
            categories,
            onnx_result.as_ref(),
        );
        let title = build_title(normalized, &parsed, category.as_deref(), &transaction_type);
        let notes = build_notes(&parsed);
        let model = self.engine_label(onnx_result.as_ref());

        AiTransactionSuggestion {
            title,
            amount,
            category,
            account: Some(default_account.to_string()),
            transaction_type,
            notes,
            confidence: estimate_confidence(
                amount,
                parsed.title_candidate.as_deref(),
                onnx_result.as_ref(),
            ),
            provider: "local".into(),
            model,
            used_fallback: true,
            fallback_reason,
            source_text: Some(normalized.to_string()),
        }
    }

    fn engine_label(&self, onnx_result: Option<&OnnxClassificationResult>) -> String {
        let status = self.model_manager.get_status(&self.model_path);
        if let Some(result) = onnx_result {
            if result.category.is_some() || result.transaction_type.is_some() {
                return format!("{} (onnx-embedding-active, rule-extractor)", self.model_name);
            }
        }

        if status.ready {
            format!("{} (onnx-pipeline-ready, rule-fallback)", self.model_name)
        } else if status.downloading {
            format!("{} (model-downloading, rule-fallback)", self.model_name)
        } else {
            format!("{} (rule-engine)", self.model_name)
        }
    }

    fn classify_with_onnx(
        &self,
        text: &str,
        parsed: &ParsedReceipt,
        categories: &[Category],
    ) -> Option<OnnxClassificationResult> {
        let status = self.model_manager.get_status(&self.model_path);
        if !status.ready {
            return None;
        }

        let runtime = self.load_onnx_runtime().ok()?;
        let mut runtime = runtime.lock().ok()?;

        let semantic_text = build_semantic_text(text, parsed);
        let transaction_candidates = transaction_type_candidates();
        let category_candidates = category_candidates(categories);

        let mut inputs = Vec::with_capacity(1 + transaction_candidates.len() + category_candidates.len());
        inputs.push(semantic_text);
        inputs.extend(transaction_candidates.iter().map(|candidate| candidate.prompt.clone()));
        inputs.extend(category_candidates.iter().map(|candidate| candidate.prompt.clone()));

        let embeddings = runtime.encode_batch(&inputs).ok()?;
        if embeddings.len() <= 1 {
            return None;
        }

        let receipt_embedding = &embeddings[0];
        let transaction_matches = transaction_candidates
            .iter()
            .zip(embeddings.iter().skip(1))
            .map(|(candidate, embedding)| SemanticMatch {
                label: candidate.label.clone(),
                score: cosine_similarity(receipt_embedding, embedding),
                kind: candidate.kind.clone(),
            })
            .collect::<Vec<_>>();

        let category_offset = 1 + transaction_candidates.len();
        let category_matches = category_candidates
            .iter()
            .zip(embeddings.iter().skip(category_offset))
            .map(|(candidate, embedding)| SemanticMatch {
                label: candidate.label.clone(),
                score: cosine_similarity(receipt_embedding, embedding),
                kind: candidate.kind.clone(),
            })
            .collect::<Vec<_>>();

        Some(OnnxClassificationResult {
            transaction_type: transaction_matches
                .into_iter()
                .max_by(|left, right| left.score.partial_cmp(&right.score).unwrap_or(std::cmp::Ordering::Equal))
                .filter(|candidate| candidate.score >= ONNX_TRANSACTION_TYPE_THRESHOLD),
            category: category_matches
                .into_iter()
                .max_by(|left, right| left.score.partial_cmp(&right.score).unwrap_or(std::cmp::Ordering::Equal))
                .filter(|candidate| candidate.score >= ONNX_CATEGORY_THRESHOLD),
        })
    }

    fn load_onnx_runtime(&self) -> anyhow::Result<Arc<Mutex<OnnxTextEncoder>>> {
        let key = format!(
            "{}::{}",
            self.model_manager.classifier_model_path().display(),
            self.model_manager.tokenizer_path().display()
        );
        let cache = ONNX_RUNTIME_CACHE.get_or_init(|| Mutex::new(HashMap::new()));

        {
            let guard = cache.lock().map_err(|_| anyhow::anyhow!("ONNX runtime cache lock poisoned"))?;
            if let Some(runtime) = guard.get(&key) {
                return Ok(runtime.clone());
            }
        }

        let runtime = OnnxTextEncoder::load(
            &self.model_manager.classifier_model_path(),
            &self.model_manager.tokenizer_path(),
        )?;
        let shared = Arc::new(Mutex::new(runtime));

        let mut guard = cache.lock().map_err(|_| anyhow::anyhow!("ONNX runtime cache lock poisoned"))?;
        Ok(guard.entry(key).or_insert_with(|| shared.clone()).clone())
    }
}

impl OnnxTextEncoder {
    fn load(model_path: &std::path::Path, tokenizer_path: &std::path::Path) -> anyhow::Result<Self> {
        let tokenizer = Tokenizer::from_file(tokenizer_path)
            .map_err(|error| anyhow::anyhow!("加载 tokenizer 失败: {}", error))?;
        let session = Session::builder()
            .map_err(|error| anyhow::anyhow!("创建 ONNX SessionBuilder 失败: {}", error))?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|error| anyhow::anyhow!("配置 ONNX 优化级别失败: {}", error))?
            .commit_from_file(model_path)
            .map_err(|error| anyhow::anyhow!("加载 ONNX 分类模型失败: {}", error))?;
        let input_names = session.inputs().iter().map(|item| item.name().to_string()).collect();
        let output_names = session.outputs().iter().map(|item| item.name().to_string()).collect();

        Ok(Self {
            tokenizer,
            session,
            input_names,
            output_names,
        })
    }

    fn encode_batch(&mut self, texts: &[String]) -> anyhow::Result<Vec<Vec<f32>>> {
        texts.iter().map(|text| self.encode_one(text)).collect()
    }

    fn encode_one(&mut self, text: &str) -> anyhow::Result<Vec<f32>> {
        let encoding = self
            .tokenizer
            .encode(text, true)
            .map_err(|error| anyhow::anyhow!("tokenizer 编码失败: {}", error))?;

        let mut input_ids = encoding
            .get_ids()
            .iter()
            .take(MAX_SEQUENCE_LENGTH)
            .map(|value| *value as i64)
            .collect::<Vec<_>>();
        let mut attention_mask = encoding
            .get_attention_mask()
            .iter()
            .take(MAX_SEQUENCE_LENGTH)
            .map(|value| *value as i64)
            .collect::<Vec<_>>();
        let mut token_type_ids = encoding
            .get_type_ids()
            .iter()
            .take(MAX_SEQUENCE_LENGTH)
            .map(|value| *value as i64)
            .collect::<Vec<_>>();

        if input_ids.is_empty() {
            input_ids.push(0);
            attention_mask.push(1);
            token_type_ids.push(0);
        }

        let seq_len = input_ids.len();
        if attention_mask.len() < seq_len {
            attention_mask.resize(seq_len, 1);
        }
        if token_type_ids.len() < seq_len {
            token_type_ids.resize(seq_len, 0);
        }

        let mut inputs = Vec::with_capacity(self.input_names.len());
        for input_name in &self.input_names {
            let tensor = match input_name.as_str() {
                "input_ids" => Tensor::from_array(([1usize, seq_len], input_ids.clone()))
                    .map_err(|error| anyhow::anyhow!("创建 input_ids 张量失败: {}", error))?
                    .into_dyn(),
                "attention_mask" => Tensor::from_array(([1usize, seq_len], attention_mask.clone()))
                    .map_err(|error| anyhow::anyhow!("创建 attention_mask 张量失败: {}", error))?
                    .into_dyn(),
                "token_type_ids" => Tensor::from_array(([1usize, seq_len], token_type_ids.clone()))
                    .map_err(|error| anyhow::anyhow!("创建 token_type_ids 张量失败: {}", error))?
                    .into_dyn(),
                other => {
                    return Err(anyhow::anyhow!("ONNX 分类模型包含未支持输入: {}", other));
                }
            };
            inputs.push((input_name.clone(), tensor));
        }

        let outputs = self
            .session
            .run(inputs)
            .map_err(|error| anyhow::anyhow!("执行 ONNX 分类推理失败: {}", error))?;

        extract_embedding(&outputs, &self.output_names, &attention_mask)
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

fn build_semantic_text(text: &str, parsed: &ParsedReceipt) -> String {
    let mut segments = parsed
        .lines
        .iter()
        .filter(|line| !looks_like_ui_only_line(line))
        .take(12)
        .cloned()
        .collect::<Vec<_>>();
    if segments.is_empty() {
        segments.push(text.trim().to_string());
    }
    segments.join(" ; ")
}

fn transaction_type_candidates() -> Vec<SemanticCandidate> {
    vec![
        SemanticCandidate {
            label: "expense".into(),
            prompt: "expense payment spending purchase bill paid cost 支出 消费 付款 支付 扣款 外卖 闪购 账单".into(),
            kind: Some("expense".into()),
        },
        SemanticCandidate {
            label: "income".into(),
            prompt: "income salary reimbursement refund transfer received payroll 收入 到账 入账 收款 工资 奖金 报销 退款".into(),
            kind: Some("income".into()),
        },
    ]
}

fn category_candidates(categories: &[Category]) -> Vec<SemanticCandidate> {
    categories
        .iter()
        .map(|category| SemanticCandidate {
            label: category.name.clone(),
            prompt: format!(
                "{} {} {}",
                category.kind,
                category.name,
                category_prompt_suffix(category)
            ),
            kind: Some(category.kind.clone()),
        })
        .collect()
}

fn category_prompt_suffix(category: &Category) -> &'static str {
    let name = category.name.to_lowercase();
    if name.contains("餐饮") {
        "food dining restaurant meal coffee milk tea 外卖 快餐 奶茶"
    } else if name.contains("交通") {
        "transport taxi metro bus train parking fuel trip 出行 打车 地铁 公交"
    } else if name.contains("购物") {
        "shopping retail ecommerce taobao jd pinduoduo clothes store 购物 淘宝 闪购 服饰 商城"
    } else if name.contains("居家") {
        "home household grocery supermarket supplies 家居 超市 日用 生活"
    } else if name.contains("工资") {
        "salary payroll compensation monthly income 工资 薪资 发薪"
    } else if name.contains("副业") {
        "side hustle freelance commission creator payout 副业 佣金 稿费"
    } else {
        "transaction bill category expense income 账单 分类"
    }
}

fn resolve_transaction_type(
    text: &str,
    parsed: &ParsedReceipt,
    rule_transaction_type: &str,
    onnx_result: Option<&OnnxClassificationResult>,
) -> String {
    if has_strong_rule_transaction_signal(text, parsed) {
        return rule_transaction_type.to_string();
    }

    onnx_result
        .and_then(|result| result.transaction_type.as_ref())
        .map(|candidate| candidate.label.clone())
        .unwrap_or_else(|| rule_transaction_type.to_string())
}

fn resolve_category(
    text: &str,
    parsed: &ParsedReceipt,
    transaction_type: &str,
    categories: &[Category],
    onnx_result: Option<&OnnxClassificationResult>,
) -> Option<String> {
    let rule_category = infer_category(text, parsed, transaction_type, categories);
    let onnx_category = onnx_result
        .and_then(|result| result.category.as_ref())
        .filter(|candidate| candidate.kind.as_deref() == Some(transaction_type))
        .map(|candidate| candidate.label.clone());

    match (rule_category, onnx_category) {
        (Some(rule), Some(onnx)) if rule == onnx => Some(rule),
        (Some(rule), Some(onnx)) => {
            if matches!(
                onnx.as_str(),
                "餐饮" | "交通" | "购物" | "居家" | "工资" | "副业"
            ) {
                Some(onnx)
            } else {
                Some(rule)
            }
        }
        (Some(rule), None) => Some(rule),
        (None, Some(onnx)) => Some(onnx),
        (None, None) => None,
    }
}

fn has_strong_rule_transaction_signal(text: &str, parsed: &ParsedReceipt) -> bool {
    parsed.lines.iter().any(|line| is_negative_amount_line(line))
        || parsed.lines.iter().any(|line| is_income_line(line))
        || parsed.lines.iter().any(|line| is_expense_priority_line(line))
        || text.contains("工资到账")
        || text.contains("入账金额")
        || text.contains("支付成功")
}

fn estimate_confidence(
    amount: Option<f64>,
    title: Option<&str>,
    onnx_result: Option<&OnnxClassificationResult>,
) -> f64 {
    let base = match (amount, title) {
        (Some(_), Some(_)) => 0.88,
        (Some(_), None) => 0.76,
        (None, Some(_)) => 0.68,
        (None, None) => 0.54,
    };

    let onnx_bonus = onnx_result
        .map(|result| {
            let transaction_score = result
                .transaction_type
                .as_ref()
                .map(|candidate| candidate.score)
                .unwrap_or_default();
            let category_score = result
                .category
                .as_ref()
                .map(|candidate| candidate.score)
                .unwrap_or_default();
            ((transaction_score + category_score) / 2.0).clamp(0.0, 1.0) as f64 * 0.08
        })
        .unwrap_or_default();

    (base + onnx_bonus).clamp(0.0, 0.98)
}

fn extract_embedding(
    outputs: &ort::session::SessionOutputs<'_>,
    output_names: &[String],
    attention_mask: &[i64],
) -> anyhow::Result<Vec<f32>> {
    if let Some(name) = output_names.iter().find(|name| name.contains("sentence_embedding")) {
        let (shape, values) = outputs[name.as_str()]
            .try_extract_tensor::<f32>()
            .map_err(|error| anyhow::anyhow!("读取 sentence_embedding 输出失败: {}", error))?;
        let batch = shape_dim(shape[0], "sentence_embedding.batch")?;
        if batch == 0 {
            return Err(anyhow::anyhow!("sentence_embedding 输出 batch 维度为 0"));
        }
        let hidden = shape.num_elements() / batch;
        let row = values.iter().take(hidden).copied().collect::<Vec<_>>();
        return Ok(normalize_embedding(row));
    }

    let output = outputs
        .get("last_hidden_state")
        .unwrap_or(&outputs[0]);
    let (shape, values) = output
        .try_extract_tensor::<f32>()
        .map_err(|error| anyhow::anyhow!("读取 ONNX 输出张量失败: {}", error))?;

    match shape.len() {
        2 => {
            let hidden = shape_dim(shape[1], "embedding.hidden")?;
            let row = values.iter().take(hidden).copied().collect::<Vec<_>>();
            Ok(normalize_embedding(row))
        }
        3 => {
            let seq_size = shape_dim(shape[1], "embedding.sequence")?;
            let hidden = shape_dim(shape[2], "embedding.hidden")?;
            let pooled = mean_pool_last_hidden_state(values, seq_size, hidden, attention_mask)?;
            Ok(normalize_embedding(pooled))
        }
        other => Err(anyhow::anyhow!("不支持的 ONNX 输出维度: {}", other)),
    }
}

fn shape_dim(value: i64, label: &str) -> anyhow::Result<usize> {
    usize::try_from(value)
        .map_err(|_| anyhow::anyhow!("ONNX 输出维度 {} 非法: {}", label, value))
}

fn mean_pool_last_hidden_state(
    values: &[f32],
    seq_size: usize,
    hidden: usize,
    attention_mask: &[i64],
) -> anyhow::Result<Vec<f32>> {
    let expected = seq_size
        .checked_mul(hidden)
        .ok_or_else(|| anyhow::anyhow!("ONNX 输出维度过大，无法计算池化长度"))?;
    if values.len() < expected {
        return Err(anyhow::anyhow!(
            "ONNX 输出张量长度不足: expected at least {}, got {}",
            expected,
            values.len()
        ));
    }

    let mut pooled = vec![0.0_f32; hidden];
    let mut weight_sum = 0.0_f32;
    let token_count = seq_size.min(attention_mask.len());

    for (token_index, mask) in attention_mask.iter().take(token_count).enumerate() {
        if *mask <= 0 {
            continue;
        }
        let row_start = token_index * hidden;
        let row_end = row_start + hidden;
        for (hidden_index, value) in values[row_start..row_end].iter().enumerate() {
            pooled[hidden_index] += *value;
        }
        weight_sum += 1.0;
    }

    if weight_sum <= f32::EPSILON {
        return Err(anyhow::anyhow!("ONNX 输出 attention mask 无有效 token"));
    }

    for value in &mut pooled {
        *value /= weight_sum;
    }

    Ok(pooled)
}

fn normalize_embedding(mut embedding: Vec<f32>) -> Vec<f32> {
    let norm = embedding.iter().map(|value| value * value).sum::<f32>().sqrt();
    if norm > f32::EPSILON {
        for value in &mut embedding {
            *value /= norm;
        }
    }
    embedding
}

fn cosine_similarity(left: &[f32], right: &[f32]) -> f32 {
    let size = left.len().min(right.len());
    if size == 0 {
        return 0.0;
    }
    left.iter()
        .zip(right.iter())
        .take(size)
        .map(|(left, right)| left * right)
        .sum::<f32>()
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
    use crate::ai::nlp_model_manager::NlpModelManager;
    use chrono::Utc;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const COMMUNITY_MINI_LM_MODEL_URL: &str =
        "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/onnx/model.onnx";
    const COMMUNITY_MINI_LM_MODEL_DATA_URL: &str =
        "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/onnx/model.onnx_data";
    const COMMUNITY_MINI_LM_TOKENIZER_URL: &str =
        "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/tokenizer.json";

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

    fn test_manager() -> NlpModelManager {
        let unique = format!(
            "xiaoshizi-nlp-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("valid system time")
                .as_nanos()
        );
        NlpModelManager::new(std::env::temp_dir().join(unique))
    }

    fn download_test_asset(url: &str, target: &Path) {
        if target.exists() {
            return;
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("test asset dir should be created");
        }

        let temp_path = target.with_extension("download");
        let output = Command::new("curl")
            .arg("-L")
            .arg("--fail")
            .arg("--silent")
            .arg("--show-error")
            .arg("--output")
            .arg(&temp_path)
            .arg(url)
            .output()
            .unwrap_or_else(|error| panic!("failed to spawn curl for {}: {}", url, error));
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            panic!("curl download failed for {}: {}", url, stderr.trim());
        }
        fs::rename(&temp_path, target)
            .unwrap_or_else(|error| panic!("failed to persist {}: {}", target.display(), error));
    }

    fn ensure_real_model_pair(
        label: &str,
        model_url: &str,
        model_data_url: Option<&str>,
        tokenizer_url: &str,
    ) -> (PathBuf, PathBuf) {
        let base_dir = std::env::temp_dir().join("xiaoshizi-nlp-e2e").join(label);
        let model_path = base_dir.join("model.onnx");
        let tokenizer_path = base_dir.join("tokenizer.json");
        download_test_asset(model_url, &model_path);
        if let Some(url) = model_data_url {
            download_test_asset(url, &base_dir.join("model.onnx_data"));
        }
        download_test_asset(tokenizer_url, &tokenizer_path);
        (model_path, tokenizer_path)
    }

    fn ensure_python_onnx_site_packages() -> PathBuf {
        let site_packages = std::env::temp_dir().join("xiaoshizi-onnx-py");
        if site_packages.join("onnx").exists() {
            return site_packages;
        }

        fs::create_dir_all(&site_packages).expect("python site-packages dir should exist");
        let output = Command::new("python3")
            .arg("-m")
            .arg("pip")
            .arg("install")
            .arg("--quiet")
            .arg("--target")
            .arg(&site_packages)
            .arg("onnx==1.18.0")
            .arg("numpy")
            .output()
            .expect("pip install for onnx should start");
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            panic!("failed to install python onnx tooling: {}", stderr.trim());
        }

        site_packages
    }

    fn ensure_sentence_embedding_fixture() -> PathBuf {
        let base_dir = std::env::temp_dir()
            .join("xiaoshizi-nlp-e2e")
            .join("sentence-embedding-fixture");
        let model_path = base_dir.join("model.onnx");
        if model_path.exists() {
            return model_path;
        }

        fs::create_dir_all(&base_dir).expect("fixture dir should exist");
        let site_packages = ensure_python_onnx_site_packages();
        let script = r#"
import os
import sys
sys.path.insert(0, os.environ["PYTHONPATH"])

import onnx
from onnx import TensorProto, helper

target = os.environ["FIXTURE_MODEL_PATH"]

input_ids = helper.make_tensor_value_info("input_ids", TensorProto.INT64, [1, "seq"])
attention_mask = helper.make_tensor_value_info("attention_mask", TensorProto.INT64, [1, "seq"])
token_type_ids = helper.make_tensor_value_info("token_type_ids", TensorProto.INT64, [1, "seq"])
sentence_embedding = helper.make_tensor_value_info("sentence_embedding", TensorProto.FLOAT, [1, 3])

nodes = [
    helper.make_node("Cast", ["input_ids"], ["input_ids_f"], to=TensorProto.FLOAT),
    helper.make_node("Cast", ["attention_mask"], ["attention_mask_f"], to=TensorProto.FLOAT),
    helper.make_node("Cast", ["token_type_ids"], ["token_type_ids_f"], to=TensorProto.FLOAT),
    helper.make_node("ReduceMean", ["input_ids_f"], ["mean_ids"], axes=[1], keepdims=1),
    helper.make_node("ReduceMean", ["attention_mask_f"], ["mean_mask"], axes=[1], keepdims=1),
    helper.make_node("ReduceMean", ["token_type_ids_f"], ["mean_types"], axes=[1], keepdims=1),
    helper.make_node("Concat", ["mean_ids", "mean_mask", "mean_types"], ["sentence_embedding"], axis=1),
]

graph = helper.make_graph(
    nodes,
    "sentence_embedding_fixture",
    [input_ids, attention_mask, token_type_ids],
    [sentence_embedding],
)
model = helper.make_model(
    graph,
    producer_name="xiaoshizi-test",
    opset_imports=[helper.make_opsetid("", 13)],
)
onnx.checker.check_model(model)
onnx.save(model, target)
"#;
        let output = Command::new("python3")
            .arg("-c")
            .arg(script)
            .env("PYTHONPATH", &site_packages)
            .env("FIXTURE_MODEL_PATH", &model_path)
            .output()
            .expect("python fixture generator should start");
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            panic!("failed to generate sentence_embedding fixture: {}", stderr.trim());
        }

        model_path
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
    fn mean_pool_last_hidden_state_respects_attention_mask() {
        let pooled = mean_pool_last_hidden_state(
            &[
                1.0, 2.0, 3.0,
                5.0, 7.0, 11.0,
                100.0, 100.0, 100.0,
            ],
            3,
            3,
            &[1, 1, 0],
        )
        .expect("pooling should succeed");

        assert_eq!(pooled, vec![3.0, 4.5, 7.0]);
    }

    #[test]
    fn mean_pool_last_hidden_state_rejects_empty_mask() {
        let error = mean_pool_last_hidden_state(&[1.0, 2.0, 3.0, 4.0], 2, 2, &[0, 0])
            .expect_err("pooling should fail when all tokens are masked");

        assert!(error.to_string().contains("无有效 token"));
    }

    #[test]
    #[ignore = "downloads real ONNX assets from Hugging Face"]
    fn e2e_generated_sentence_embedding_fixture_runs() {
        let (_, tokenizer_path) = ensure_real_model_pair(
            "community-minilm",
            COMMUNITY_MINI_LM_MODEL_URL,
            Some(COMMUNITY_MINI_LM_MODEL_DATA_URL),
            COMMUNITY_MINI_LM_TOKENIZER_URL,
        );
        let model_path = ensure_sentence_embedding_fixture();
        let mut encoder =
            OnnxTextEncoder::load(&model_path, &tokenizer_path).expect("fixture model should load");

        assert!(
            encoder
                .output_names
                .iter()
                .any(|name| name.contains("sentence_embedding")),
            "expected sentence_embedding output, got {:?}",
            encoder.output_names
        );

        let embedding = encoder
            .encode_one("美团外卖 黄焖鸡米饭 实付金额 25.80")
            .expect("fixture inference should succeed");
        let norm = embedding.iter().map(|value| value * value).sum::<f32>().sqrt();

        assert_eq!(embedding.len(), 3, "fixture embedding width should stay stable");
        assert!(
            (norm - 1.0).abs() < 1e-3,
            "embedding should be normalized, got norm={}",
            norm
        );
    }

    #[test]
    #[ignore = "downloads real ONNX assets from Hugging Face"]
    fn e2e_real_community_minilm_last_hidden_state_model_runs() {
        let (model_path, tokenizer_path) = ensure_real_model_pair(
            "community-minilm",
            COMMUNITY_MINI_LM_MODEL_URL,
            Some(COMMUNITY_MINI_LM_MODEL_DATA_URL),
            COMMUNITY_MINI_LM_TOKENIZER_URL,
        );
        let mut encoder =
            OnnxTextEncoder::load(&model_path, &tokenizer_path).expect("community MiniLM should load");

        assert!(
            encoder.output_names.iter().any(|name| name == "last_hidden_state"),
            "expected last_hidden_state output, got {:?}",
            encoder.output_names
        );

        let embedding = encoder
            .encode_one("美团外卖 黄焖鸡米饭 实付金额 25.80")
            .expect("community MiniLM inference should succeed");
        let norm = embedding.iter().map(|value| value * value).sum::<f32>().sqrt();

        assert!(!embedding.is_empty(), "embedding should not be empty");
        assert!(
            (norm - 1.0).abs() < 1e-3,
            "embedding should be normalized, got norm={}",
            norm
        );
    }

    #[test]
    fn analyze_text_infers_expense_fields_from_receipt() {
        let engine = NlpEngine::new(&LocalAiConfig {
            enabled: true,
            model_name: "minilm".into(),
            model_path: "missing.onnx".into(),
        }, test_manager());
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
        }, test_manager());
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
        }, test_manager());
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
招商银行(1234)
交易单号
45000001432xx04033901643898",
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
        }, test_manager());
        let suggestion = engine.analyze_text(
            "账单详情
闪购
淘宝闪购
-11.44
交易成功
支付时间 2026-03-31 18:56:44
付款方式 招商银行信用卡(1234)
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
