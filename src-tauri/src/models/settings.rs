use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CloudSyncConfig {
    pub enabled: bool,
    pub provider_name: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
    pub path_prefix: String,
    pub auto_sync_on_launch: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LocalPreferences {
    pub default_account: String,
    pub default_page_size: u32,
    pub auto_open_add_dialog: bool,
    pub account_options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CloudAiConfig {
    pub enabled: bool,
    pub provider_name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LocalAiConfig {
    pub enabled: bool,
    pub model_name: String,
    pub model_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AiSettings {
    pub cloud: CloudAiConfig,
    pub local: LocalAiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OcrModelStatus {
    pub ready: bool,
    pub downloading: bool,
    pub progress_percent: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub current_file: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AsrModelStatus {
    pub ready: bool,
    pub downloading: bool,
    pub progress_percent: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub current_file: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NlpModelStatus {
    pub ready: bool,
    pub downloading: bool,
    pub progress_percent: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub current_file: Option<String>,
    pub engine: String,
    pub classifier_ready: bool,
    pub tokenizer_ready: bool,
    pub ner_ready: bool,
    pub intent_ready: bool,
    pub model_path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncStatus {
    pub configured: bool,
    pub enabled: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudConfigTestResult {
    pub success: bool,
    pub message: String,
    pub can_read: bool,
    pub can_write: bool,
    pub read_message: String,
    pub write_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SyncActivity {
    pub last_synced_at: Option<String>,
    pub last_sync_path: Option<String>,
    pub last_sync_message: String,
    pub last_sync_success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SettingsBundle {
    pub cloud_sync: CloudSyncConfig,
    pub ai: AiSettings,
    pub nlp_model: NlpModelStatus,
    pub ocr_model: OcrModelStatus,
    pub asr_model: AsrModelStatus,
    pub local_preferences: LocalPreferences,
    pub cloud_status: CloudSyncStatus,
    pub sync_activity: SyncActivity,
}

impl Default for CloudSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider_name: "Cloudflare R2".into(),
            endpoint: String::new(),
            region: "auto".into(),
            bucket: String::new(),
            access_key: String::new(),
            secret_key: String::new(),
            path_prefix: "xiaoshizi".into(),
            auto_sync_on_launch: false,
        }
    }
}

impl Default for LocalPreferences {
    fn default() -> Self {
        Self {
            default_account: "现金".into(),
            default_page_size: 10,
            auto_open_add_dialog: false,
            account_options: default_account_options(),
        }
    }
}

impl Default for CloudAiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider_name: "OpenAI Compatible".into(),
            base_url: "https://api.openai.com/v1".into(),
            api_key: String::new(),
            model: "gpt-4o-mini".into(),
            timeout_seconds: 20,
        }
    }
}

impl Default for LocalAiConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            model_name: "minilm-classifier".into(),
            model_path: "models/onnx/nlp/minilm-classifier.onnx".into(),
        }
    }
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            cloud: CloudAiConfig::default(),
            local: LocalAiConfig::default(),
        }
    }
}

impl Default for SettingsBundle {
    fn default() -> Self {
        Self {
            cloud_sync: CloudSyncConfig::default(),
            ai: AiSettings::default(),
            nlp_model: NlpModelStatus::default(),
            ocr_model: OcrModelStatus::default(),
            asr_model: AsrModelStatus::default(),
            local_preferences: LocalPreferences::default(),
            cloud_status: CloudSyncStatus {
                configured: false,
                enabled: false,
                message: "尚未配置云同步".into(),
            },
            sync_activity: SyncActivity::default(),
        }
    }
}

fn default_account_options() -> Vec<String> {
    vec![
        "现金".into(),
        "银行卡".into(),
        "微信".into(),
        "支付宝".into(),
    ]
}

impl Default for OcrModelStatus {
    fn default() -> Self {
        Self {
            ready: false,
            downloading: false,
            progress_percent: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            current_file: None,
            message: "本地 OCR 模型尚未下载".into(),
        }
    }
}

impl Default for AsrModelStatus {
    fn default() -> Self {
        Self {
            ready: false,
            downloading: false,
            progress_percent: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            current_file: None,
            message: "本地语音识别模型尚未下载".into(),
        }
    }
}

impl Default for NlpModelStatus {
    fn default() -> Self {
        Self {
            ready: false,
            downloading: false,
            progress_percent: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            current_file: None,
            engine: "rule-engine".into(),
            classifier_ready: false,
            tokenizer_ready: false,
            ner_ready: false,
            intent_ready: false,
            model_path: LocalAiConfig::default().model_path,
            message: "当前版本使用内置规则引擎，尚未接入本地 NLP 模型下载与 ONNX 推理".into(),
        }
    }
}

impl Default for SyncActivity {
    fn default() -> Self {
        Self {
            last_synced_at: None,
            last_sync_path: None,
            last_sync_message: "尚未执行云同步".into(),
            last_sync_success: false,
        }
    }
}
