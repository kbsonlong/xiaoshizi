use std::process::Command;

use anyhow::{anyhow, bail, Context};
use serde_json::Value;

use crate::ai::nlp_engine::NlpEngine;
use crate::ai::nlp_model_manager::NlpModelManager;
use crate::ai::ocr_engine::OcrEngine;
use crate::error::AppResult;
use crate::models::ai::{AiAnalyzeRequest, AiImageAnalyzeRequest, AiTransactionSuggestion};
use crate::models::category::Category;
use crate::models::settings::{AiSettings, CloudAiConfig, NlpModelStatus, OcrModelStatus};

#[derive(Clone)]
pub struct AIService {
    nlp_manager: NlpModelManager,
    ocr_engine: OcrEngine,
}

impl AIService {
    pub fn new(
        ocr_models_dir: std::path::PathBuf,
        nlp_models_dir: std::path::PathBuf,
    ) -> Self {
        Self {
            nlp_manager: NlpModelManager::new(nlp_models_dir),
            ocr_engine: OcrEngine::new(ocr_models_dir),
        }
    }

    pub fn get_ocr_model_status(&self) -> OcrModelStatus {
        self.ocr_engine.get_status()
    }

    pub fn get_nlp_model_status(&self, config: &crate::models::settings::LocalAiConfig) -> NlpModelStatus {
        self.nlp_manager.get_status(&config.model_path)
    }

    pub fn analyze_transaction_text(
        &self,
        request: AiAnalyzeRequest,
        settings: &AiSettings,
        categories: &[Category],
        default_account: &str,
    ) -> AppResult<AiTransactionSuggestion> {
        let text = request.text.trim();
        if text.is_empty() {
            return Err(anyhow!("请输入要识别的记账文本").into());
        }

        if settings.cloud.enabled
            && !settings.cloud.base_url.trim().is_empty()
            && !settings.cloud.api_key.trim().is_empty()
            && !settings.cloud.model.trim().is_empty()
        {
            match self.cloud_analyze_text(text, &settings.cloud) {
                Ok(mut suggestion) => {
                    if suggestion.account.is_none() {
                        suggestion.account = Some(default_account.to_string());
                    }
                    if suggestion.used_fallback {
                        suggestion.used_fallback = false;
                    }
                    return Ok(suggestion);
                }
                Err(error) => {
                    tracing::warn!("cloud ai failed, falling back to local engine: {}", error);
                    self.nlp_manager.ensure_models_download_started();
                    let engine = NlpEngine::new(&settings.local, self.nlp_manager.clone());
                    return Ok(engine.analyze_text(
                        text,
                        categories,
                        default_account,
                        Some(error.to_string()),
                    ));
                }
            }
        }

        self.nlp_manager.ensure_models_download_started();
        let engine = NlpEngine::new(&settings.local, self.nlp_manager.clone());
        Ok(engine.analyze_text(
            text,
            categories,
            default_account,
            if settings.cloud.enabled {
                Some("云端 AI 配置不完整，已切换本地模型".into())
            } else {
                Some("未启用云端 AI，使用本地模型".into())
            },
        ))
    }

    pub fn analyze_transaction_image(
        &self,
        request: AiImageAnalyzeRequest,
        settings: &AiSettings,
        categories: &[Category],
        default_account: &str,
    ) -> AppResult<AiTransactionSuggestion> {
        if request.base64_data.trim().is_empty() {
            return Err(anyhow!("请选择要识别的账单截图").into());
        }

        if request.media_type.trim().is_empty() || !request.media_type.starts_with("image/") {
            return Err(anyhow!("仅支持上传图片文件").into());
        }

        if settings.cloud.enabled
            && !settings.cloud.base_url.trim().is_empty()
            && !settings.cloud.api_key.trim().is_empty()
            && !settings.cloud.model.trim().is_empty()
        {
            match self.cloud_analyze_image(&request, &settings.cloud) {
                Ok(mut suggestion) => {
                    if suggestion.account.is_none() {
                        suggestion.account = Some(default_account.to_string());
                    }
                    if suggestion.used_fallback {
                        suggestion.used_fallback = false;
                    }
                    return Ok(suggestion);
                }
                Err(error) => {
                    tracing::warn!(
                        "cloud image ai failed, falling back to local ocr: {}",
                        error
                    );
                    let ocr_text = self
                        .ocr_engine
                        .extract_text_from_image(&request.media_type, &request.base64_data)
                        .context("本地 OCR 识别失败")?;
                    self.nlp_manager.ensure_models_download_started();
                    let nlp_engine = NlpEngine::new(&settings.local, self.nlp_manager.clone());
                    let mut suggestion = nlp_engine.analyze_text(
                        &ocr_text,
                        categories,
                        default_account,
                        Some(error.to_string()),
                    );
                    suggestion.source_text = Some(ocr_text);
                    return Ok(suggestion);
                }
            }
        }

        let ocr_text = self
            .ocr_engine
            .extract_text_from_image(&request.media_type, &request.base64_data)
            .context("本地 OCR 识别失败")?;
        self.nlp_manager.ensure_models_download_started();
        let nlp_engine = NlpEngine::new(&settings.local, self.nlp_manager.clone());
        let mut suggestion = nlp_engine.analyze_text(
            &ocr_text,
            categories,
            default_account,
            if settings.cloud.enabled {
                Some("云端 AI 配置不完整，已切换本地 OCR".into())
            } else {
                Some("未启用云端 AI，使用本地 OCR".into())
            },
        );
        suggestion.source_text = Some(ocr_text);
        Ok(suggestion)
    }

    fn cloud_analyze_text(
        &self,
        text: &str,
        config: &CloudAiConfig,
    ) -> anyhow::Result<AiTransactionSuggestion> {
        let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
        let payload = serde_json::json!({
            "model": config.model,
            "temperature": 0.1,
            "response_format": { "type": "json_object" },
            "messages": [
                {
                    "role": "system",
                    "content": "你是记账助手。请从用户输入中提取记账建议，并且只返回 JSON。字段必须是 title, amount, category, account, transactionType, notes, confidence。transactionType 只能是 expense 或 income，confidence 是 0 到 1 的数字。"
                },
                {
                    "role": "user",
                    "content": format!("请识别这段记账文本：{}", text)
                }
            ]
        });

        let output = Command::new("curl")
            .arg("-sS")
            .arg("--max-time")
            .arg(config.timeout_seconds.max(5).to_string())
            .arg("-X")
            .arg("POST")
            .arg(&url)
            .arg("-H")
            .arg("Content-Type: application/json")
            .arg("-H")
            .arg(format!("Authorization: Bearer {}", config.api_key))
            .arg("-d")
            .arg(payload.to_string())
            .output()
            .context("调用云端 AI 失败")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            bail!(
                "云端 AI 请求失败: {}",
                if !stderr.is_empty() { stderr } else { stdout }
            );
        }

        let response_text =
            String::from_utf8(output.stdout).context("云端 AI 返回内容不是合法 UTF-8")?;
        let response: Value =
            serde_json::from_str(&response_text).context("云端 AI 返回 JSON 解析失败")?;
        let content = response
            .get("choices")
            .and_then(|choices| choices.get(0))
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("云端 AI 未返回 message.content"))?;

        let parsed = extract_json_object(content)?;
        let model_name = response
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or(config.model.as_str())
            .to_string();

        Ok(build_suggestion_from_json(
            &parsed, model_name, "cloud", None,
        ))
    }

    fn cloud_analyze_image(
        &self,
        request: &AiImageAnalyzeRequest,
        config: &CloudAiConfig,
    ) -> anyhow::Result<AiTransactionSuggestion> {
        let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
        let image_url = format!("data:{};base64,{}", request.media_type, request.base64_data);
        let payload = serde_json::json!({
            "model": config.model,
            "temperature": 0.1,
            "response_format": { "type": "json_object" },
            "messages": [
                {
                    "role": "system",
                    "content": "你是记账 OCR 助手。请先阅读图片中的账单、聊天截图或支付凭证，提取尽可能完整的原始文本，然后给出记账建议。你只能返回 JSON。字段必须是 sourceText, title, amount, category, account, transactionType, notes, confidence。transactionType 只能是 expense 或 income，confidence 是 0 到 1 的数字。"
                },
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": format!("请识别这张账单截图并输出记账建议。文件名：{}", request.file_name)
                        },
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": image_url
                            }
                        }
                    ]
                }
            ]
        });

        let output = Command::new("curl")
            .arg("-sS")
            .arg("--max-time")
            .arg(config.timeout_seconds.max(5).to_string())
            .arg("-X")
            .arg("POST")
            .arg(&url)
            .arg("-H")
            .arg("Content-Type: application/json")
            .arg("-H")
            .arg(format!("Authorization: Bearer {}", config.api_key))
            .arg("-d")
            .arg(payload.to_string())
            .output()
            .context("调用云端图片 AI 失败")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            bail!(
                "云端图片 AI 请求失败: {}",
                if !stderr.is_empty() { stderr } else { stdout }
            );
        }

        let response_text =
            String::from_utf8(output.stdout).context("云端图片 AI 返回内容不是合法 UTF-8")?;
        let response: Value =
            serde_json::from_str(&response_text).context("云端图片 AI 返回 JSON 解析失败")?;
        let content = response
            .get("choices")
            .and_then(|choices| choices.get(0))
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("云端图片 AI 未返回 message.content"))?;

        let parsed = extract_json_object(content)?;
        let model_name = response
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or(config.model.as_str())
            .to_string();

        Ok(build_suggestion_from_json(
            &parsed,
            model_name,
            "cloud-image",
            None,
        ))
    }
}

fn build_suggestion_from_json(
    parsed: &Value,
    model_name: String,
    provider: &str,
    fallback_reason: Option<String>,
) -> AiTransactionSuggestion {
    AiTransactionSuggestion {
        title: parsed
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("AI建议交易")
            .to_string(),
        amount: parsed.get("amount").and_then(parse_amount),
        category: parsed
            .get("category")
            .and_then(Value::as_str)
            .map(str::to_string),
        account: parsed
            .get("account")
            .and_then(Value::as_str)
            .map(str::to_string),
        transaction_type: parsed
            .get("transactionType")
            .and_then(Value::as_str)
            .filter(|value| *value == "expense" || *value == "income")
            .unwrap_or("expense")
            .to_string(),
        notes: parsed
            .get("notes")
            .and_then(Value::as_str)
            .map(str::to_string),
        confidence: parsed
            .get("confidence")
            .and_then(Value::as_f64)
            .unwrap_or(0.72)
            .clamp(0.0, 1.0),
        provider: provider.into(),
        model: model_name,
        used_fallback: fallback_reason.is_some(),
        fallback_reason,
        source_text: parsed
            .get("sourceText")
            .and_then(Value::as_str)
            .map(str::to_string),
    }
}

fn extract_json_object(content: &str) -> anyhow::Result<Value> {
    let trimmed = content.trim();
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        return Ok(value);
    }

    let start = trimmed
        .find('{')
        .ok_or_else(|| anyhow!("云端 AI 未返回 JSON 对象"))?;
    let end = trimmed
        .rfind('}')
        .ok_or_else(|| anyhow!("云端 AI 未返回完整 JSON 对象"))?;
    serde_json::from_str::<Value>(&trimmed[start..=end]).context("云端 AI JSON 内容解析失败")
}

fn parse_amount(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.parse::<f64>().ok(),
        _ => None,
    }
}
