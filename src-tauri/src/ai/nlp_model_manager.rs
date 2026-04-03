use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Context;
use reqwest::blocking::Client;

use crate::models::settings::NlpModelStatus;

const NLP_DOWNLOAD_CONNECT_TIMEOUT_SECS: u64 = 10;
const NLP_DOWNLOAD_REQUEST_TIMEOUT_SECS: u64 = 30;
const NLP_DOWNLOAD_USER_AGENT: &str = "xiaoshizi-bookkeeping/1.0";
const DOWNLOAD_BUFFER_SIZE: usize = 64 * 1024;
const READY_MARKER: &str = ".nlp_models_ready.json";

const CLASSIFIER_MODEL_FILE: &str = "minilm-classifier.onnx";
const CLASSIFIER_MODEL_DATA_FILE: &str = "model.onnx_data";
const CLASSIFIER_TOKENIZER_FILE: &str = "tokenizer.json";
const OPTIONAL_NER_MODEL_FILE: &str = "bert-tiny-ner.onnx";
const OPTIONAL_INTENT_MODEL_FILE: &str = "albert-intent.onnx";

const CLASSIFIER_MODEL_URL: &str =
    "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/onnx/model.onnx";
const CLASSIFIER_MODEL_DATA_URL: &str =
    "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/onnx/model.onnx_data";
const CLASSIFIER_TOKENIZER_URL: &str =
    "https://huggingface.co/onnx-community/all-MiniLM-L6-v2-ONNX/resolve/main/tokenizer.json";

#[derive(Debug, Clone)]
pub struct NlpModelManager {
    models_dir: PathBuf,
    status: Arc<Mutex<NlpModelStatus>>,
}

impl NlpModelManager {
    pub fn new(models_dir: PathBuf) -> Self {
        let manager = Self {
            models_dir,
            status: Arc::new(Mutex::new(NlpModelStatus::default())),
        };
        manager.refresh_status();
        manager
    }

    pub fn get_status(&self, configured_model_path: &str) -> NlpModelStatus {
        let mut status = self.status.lock().map(|guard| guard.clone()).unwrap_or_default();
        status.model_path = if configured_model_path.trim().is_empty() {
            self.classifier_model_path().display().to_string()
        } else {
            configured_model_path.to_string()
        };
        status
    }

    pub fn ensure_models_download_started(&self) {
        if self.base_assets_ready() {
            self.refresh_status();
            return;
        }

        let mut should_spawn = false;
        {
            let mut guard = self.status.lock().expect("nlp status lock poisoned");
            if !guard.downloading {
                guard.downloading = true;
                guard.ready = false;
                guard.progress_percent = 0.0;
                guard.downloaded_bytes = 0;
                guard.total_bytes = 0;
                guard.current_file = None;
                guard.message = "本地 NLP 基础模型缺失，已开始后台下载".into();
                should_spawn = true;
            }
        }

        if !should_spawn {
            return;
        }

        let models_dir = self.models_dir.clone();
        let status = self.status.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let result = download_nlp_assets(&models_dir, &status);
            let mut guard = status.lock().expect("nlp status lock poisoned");
            match result {
                Ok(()) => {
                    guard.ready = true;
                    guard.downloading = false;
                    guard.progress_percent = 100.0;
                    guard.downloaded_bytes = guard.total_bytes;
                    guard.current_file = None;
                    guard.engine = "onnx-pipeline-ready".into();
                    guard.classifier_ready = true;
                    guard.tokenizer_ready = true;
                    guard.message = format!(
                        "本地 NLP 基础模型已就绪：{}；NER/意图识别仍为预留结构",
                        models_dir.display()
                    );
                }
                Err(error) => {
                    guard.ready = false;
                    guard.downloading = false;
                    guard.current_file = None;
                    guard.engine = "rule-engine".into();
                    guard.message = format!("本地 NLP 模型下载失败: {}", error);
                }
            }
        });
    }

    pub fn refresh_status(&self) {
        let classifier_ready = self.classifier_model_path().exists();
        let tokenizer_ready = self.tokenizer_path().exists();
        let ner_ready = self.ner_model_path().exists();
        let intent_ready = self.intent_model_path().exists();
        let ready = self.base_assets_ready();

        self.set_status(NlpModelStatus {
            ready,
            downloading: false,
            progress_percent: if ready { 100.0 } else { 0.0 },
            downloaded_bytes: 0,
            total_bytes: 0,
            current_file: None,
            engine: if ready {
                "onnx-pipeline-ready".into()
            } else {
                "rule-engine".into()
            },
            classifier_ready,
            tokenizer_ready,
            ner_ready,
            intent_ready,
            model_path: self.classifier_model_path().display().to_string(),
            message: if ready {
                "本地 NLP 基础分类模型已就绪；NER/意图识别为预留可选模型".into()
            } else {
                "当前版本使用规则引擎；MiniLM 基础模型可后台下载，NER/意图识别为预留结构".into()
            },
        });
    }

    pub fn classifier_model_path(&self) -> PathBuf {
        self.models_dir.join(CLASSIFIER_MODEL_FILE)
    }

    pub fn tokenizer_path(&self) -> PathBuf {
        self.models_dir.join(CLASSIFIER_TOKENIZER_FILE)
    }

    pub fn classifier_model_data_path(&self) -> PathBuf {
        self.models_dir.join(CLASSIFIER_MODEL_DATA_FILE)
    }

    fn ner_model_path(&self) -> PathBuf {
        self.models_dir.join(OPTIONAL_NER_MODEL_FILE)
    }

    fn intent_model_path(&self) -> PathBuf {
        self.models_dir.join(OPTIONAL_INTENT_MODEL_FILE)
    }

    fn base_assets_ready(&self) -> bool {
        self.models_dir.join(READY_MARKER).exists()
            && self.classifier_model_path().exists()
            && self.classifier_model_data_path().exists()
            && self.tokenizer_path().exists()
    }

    fn set_status(&self, next: NlpModelStatus) {
        if let Ok(mut guard) = self.status.lock() {
            *guard = next;
        }
    }
}

fn download_nlp_assets(models_dir: &Path, status: &Arc<Mutex<NlpModelStatus>>) -> anyhow::Result<()> {
    fs::create_dir_all(models_dir).context("创建 NLP 模型目录失败")?;
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(NLP_DOWNLOAD_CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(NLP_DOWNLOAD_REQUEST_TIMEOUT_SECS))
        .user_agent(NLP_DOWNLOAD_USER_AGENT)
        .build()
        .context("创建 NLP 下载客户端失败")?;

    let download_plan = [
        (
            CLASSIFIER_MODEL_URL,
            models_dir.join(CLASSIFIER_MODEL_FILE),
            CLASSIFIER_MODEL_FILE,
        ),
        (
            CLASSIFIER_MODEL_DATA_URL,
            models_dir.join(CLASSIFIER_MODEL_DATA_FILE),
            CLASSIFIER_MODEL_DATA_FILE,
        ),
        (
            CLASSIFIER_TOKENIZER_URL,
            models_dir.join(CLASSIFIER_TOKENIZER_FILE),
            CLASSIFIER_TOKENIZER_FILE,
        ),
    ];

    set_download_status(status, 0, 0, None, "正在获取 NLP 模型文件信息".into());

    let mut completed_bytes = 0_u64;
    let total_bytes = download_plan
        .iter()
        .map(|(url, target, _)| {
            if target.exists() {
                target
                    .metadata()
                    .map(|meta| meta.len())
                    .with_context(|| format!("读取 NLP 模型文件大小失败: {}", target.display()))
            } else {
                fetch_content_length(&client, url)
            }
        })
        .collect::<anyhow::Result<Vec<_>>>()?
        .into_iter()
        .sum::<u64>();

    set_download_status(
        status,
        total_bytes,
        completed_bytes,
        None,
        "正在准备下载本地 NLP 基础模型".into(),
    );

    for (url, target, file_name) in download_plan {
        if target.exists() {
            completed_bytes += target
                .metadata()
                .map(|meta| meta.len())
                .with_context(|| format!("读取 NLP 模型文件大小失败: {}", target.display()))?;
            set_download_status(
                status,
                total_bytes,
                completed_bytes,
                Some(file_name.to_string()),
                format!("模型已存在，跳过 {}", file_name),
            );
            continue;
        }

        download_file(
            &client,
            url,
            &target,
            file_name,
            total_bytes,
            &mut completed_bytes,
            status,
        )?;
    }

    fs::write(
        models_dir.join(READY_MARKER),
        serde_json::json!({
            "classifier": CLASSIFIER_MODEL_FILE,
            "classifier_data": CLASSIFIER_MODEL_DATA_FILE,
            "tokenizer": CLASSIFIER_TOKENIZER_FILE,
            "optional_ner": OPTIONAL_NER_MODEL_FILE,
            "optional_intent": OPTIONAL_INTENT_MODEL_FILE,
        })
        .to_string(),
    )
    .context("写入 NLP 模型就绪标记失败")?;

    Ok(())
}

fn download_file(
    client: &Client,
    url: &str,
    target: &Path,
    file_name: &str,
    total_bytes: u64,
    completed_bytes: &mut u64,
    status: &Arc<Mutex<NlpModelStatus>>,
) -> anyhow::Result<()> {
    let mut response = client
        .get(url)
        .send()
        .with_context(|| format!("下载 NLP 模型失败: {}", url))?
        .error_for_status()
        .with_context(|| format!("NLP 模型下载返回错误状态: {}", url))?;
    let file_total_bytes = response
        .content_length()
        .ok_or_else(|| anyhow::anyhow!("无法获取 NLP 模型文件大小: {}", file_name))?;

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).context("创建 NLP 模型父目录失败")?;
    }

    let temp_path = target.with_extension("download");
    let mut file = fs::File::create(&temp_path)
        .with_context(|| format!("创建临时模型文件失败: {}", temp_path.display()))?;
    let mut downloaded_in_file = 0_u64;
    let mut buffer = vec![0_u8; DOWNLOAD_BUFFER_SIZE];

    loop {
        let read = response
            .read(&mut buffer)
            .with_context(|| format!("读取 NLP 模型下载流失败: {}", file_name))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .with_context(|| format!("写入临时模型文件失败: {}", temp_path.display()))?;
        downloaded_in_file += read as u64;
        set_download_status(
            status,
            total_bytes,
            *completed_bytes + downloaded_in_file,
            Some(file_name.to_string()),
            format!(
                "正在下载 {} ({:.1}%)",
                file_name,
                (downloaded_in_file as f64 / file_total_bytes as f64) * 100.0
            ),
        );
    }

    file.flush()
        .with_context(|| format!("刷新临时模型文件失败: {}", temp_path.display()))?;
    fs::rename(&temp_path, target)
        .with_context(|| format!("保存模型文件失败: {}", target.display()))?;
    *completed_bytes += downloaded_in_file;
    set_download_status(
        status,
        total_bytes,
        *completed_bytes,
        Some(file_name.to_string()),
        format!("{} 下载完成", file_name),
    );

    Ok(())
}

fn fetch_content_length(client: &Client, url: &str) -> anyhow::Result<u64> {
    match client.head(url).send() {
        Ok(response) => {
            let response = response
                .error_for_status()
                .with_context(|| format!("NLP 模型大小请求返回错误状态: {}", url))?;
            if let Some(length) = response.content_length() {
                return Ok(length);
            }
        }
        Err(error) => {
            tracing::warn!("head request for nlp model size failed: {}: {}", url, error);
        }
    }

    let response = client
        .get(url)
        .send()
        .with_context(|| format!("获取 NLP 模型大小失败: {}", url))?
        .error_for_status()
        .with_context(|| format!("NLP 模型大小请求返回错误状态: {}", url))?;
    response
        .content_length()
        .ok_or_else(|| anyhow::anyhow!("NLP 模型大小缺失: {}", url))
}

fn set_download_status(
    status: &Arc<Mutex<NlpModelStatus>>,
    total_bytes: u64,
    downloaded_bytes: u64,
    current_file: Option<String>,
    message: String,
) {
    if let Ok(mut guard) = status.lock() {
        guard.downloading = true;
        guard.total_bytes = total_bytes;
        guard.downloaded_bytes = downloaded_bytes.min(total_bytes);
        guard.progress_percent = if total_bytes == 0 {
            0.0
        } else {
            ((guard.downloaded_bytes as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0)
        };
        guard.current_file = current_file;
        guard.message = message;
        guard.engine = "model-downloader".into();
    }
}
