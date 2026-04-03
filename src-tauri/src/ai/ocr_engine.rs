use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{bail, Context};
use base64::Engine;
use image::DynamicImage;
use ocr_rs::OcrEngine as PaddleOcrEngine;

use crate::models::settings::OcrModelStatus;

const OCR_DOWNLOAD_NOTICE: &str =
    "OCR_MODEL_DOWNLOAD_STARTED::本地 OCR 模型缺失，已开始后台下载。下载完成后再试一次图片识别。";
const OCR_DET_MODEL_FILE: &str = "PP-OCRv5_mobile_det.mnn";
const OCR_REC_MODEL_FILE: &str = "PP-OCRv5_mobile_rec.mnn";
const OCR_CHARSET_FILE: &str = "ppocr_keys_v5.txt";
const OCR_DET_MODEL_URL: &str = "https://raw.githubusercontent.com/zibo-chen/rust-paddle-ocr/next/models/PP-OCRv5_mobile_det.mnn";
const OCR_REC_MODEL_URL: &str = "https://raw.githubusercontent.com/zibo-chen/rust-paddle-ocr/next/models/PP-OCRv5_mobile_rec.mnn";
const OCR_CHARSET_URL: &str =
    "https://raw.githubusercontent.com/zibo-chen/rust-paddle-ocr/next/models/ppocr_keys_v5.txt";
const READY_MARKER: &str = ".rust_ocr_ready.json";

#[derive(Debug, Clone)]
pub struct OcrEngine {
    models_dir: PathBuf,
    status: Arc<Mutex<OcrModelStatus>>,
}

impl OcrEngine {
    pub fn new(models_dir: PathBuf) -> Self {
        let engine = Self {
            models_dir,
            status: Arc::new(Mutex::new(OcrModelStatus::default())),
        };
        engine.refresh_status();
        engine
    }

    pub fn get_status(&self) -> OcrModelStatus {
        self.status
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn extract_text_from_image(
        &self,
        _media_type: &str,
        base64_data: &str,
    ) -> anyhow::Result<String> {
        if !self.models_ready() {
            self.ensure_models_download_started();
            bail!(OCR_DOWNLOAD_NOTICE);
        }

        let image_bytes = base64::engine::general_purpose::STANDARD
            .decode(base64_data)
            .context("图片 Base64 解码失败")?;
        let image = image::load_from_memory(&image_bytes).context("解码账单截图失败")?;
        let text = self
            .run_local_ocr(&image)
            .context("执行本地 OCR 识别失败")?;
        if text.is_empty() {
            bail!("本地 OCR 未识别出可用文字");
        }

        Ok(text)
    }

    pub fn ensure_models_download_started(&self) {
        if self.models_ready() {
            self.set_status(OcrModelStatus {
                ready: true,
                downloading: false,
                message: format!("本地 OCR 模型已就绪：{}", self.models_dir.display()),
            });
            return;
        }

        let mut should_spawn = false;
        {
            let mut guard = self.status.lock().expect("ocr status lock poisoned");
            if !guard.downloading {
                guard.downloading = true;
                guard.ready = false;
                guard.message = "本地 OCR 模型缺失，已开始后台下载".into();
                should_spawn = true;
            }
        }

        if !should_spawn {
            return;
        }

        let models_dir = self.models_dir.clone();
        let status = self.status.clone();
        tauri::async_runtime::spawn(async move {
            let result = download_ocr_models(&models_dir);
            let mut guard = status.lock().expect("ocr status lock poisoned");
            match result {
                Ok(()) => {
                    guard.ready = true;
                    guard.downloading = false;
                    guard.message = format!("本地 OCR 模型下载完成：{}", models_dir.display());
                }
                Err(error) => {
                    guard.ready = false;
                    guard.downloading = false;
                    guard.message = format!("本地 OCR 模型下载失败: {}", error);
                }
            }
        });
    }

    fn refresh_status(&self) {
        if self.models_ready() {
            self.set_status(OcrModelStatus {
                ready: true,
                downloading: false,
                message: format!("本地 OCR 模型已就绪：{}", self.models_dir.display()),
            });
        } else {
            self.set_status(OcrModelStatus::default());
        }
    }

    fn set_status(&self, next: OcrModelStatus) {
        if let Ok(mut guard) = self.status.lock() {
            *guard = next;
        }
    }

    fn models_ready(&self) -> bool {
        self.models_dir.join(READY_MARKER).exists()
            && self.det_model_path().exists()
            && self.rec_model_path().exists()
            && self.charset_path().exists()
    }

    fn det_model_path(&self) -> PathBuf {
        self.models_dir.join(OCR_DET_MODEL_FILE)
    }

    fn rec_model_path(&self) -> PathBuf {
        self.models_dir.join(OCR_REC_MODEL_FILE)
    }

    fn charset_path(&self) -> PathBuf {
        self.models_dir.join(OCR_CHARSET_FILE)
    }

    fn run_local_ocr(&self, image: &DynamicImage) -> anyhow::Result<String> {
        let engine = PaddleOcrEngine::new(
            self.det_model_path(),
            self.rec_model_path(),
            self.charset_path(),
            None,
        )
        .context("加载本地 OCR 模型失败")?;
        let results = engine.recognize(image).context("OCR 推理失败")?;
        let lines = results
            .into_iter()
            .filter_map(|item| {
                let text = item.text.trim().to_string();
                if text.is_empty() {
                    None
                } else {
                    Some(text)
                }
            })
            .collect::<Vec<_>>();
        Ok(lines.join("\n"))
    }
}

fn download_ocr_models(models_dir: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(models_dir).context("创建 OCR 模型目录失败")?;
    download_file(OCR_DET_MODEL_URL, &models_dir.join(OCR_DET_MODEL_FILE))?;
    download_file(OCR_REC_MODEL_URL, &models_dir.join(OCR_REC_MODEL_FILE))?;
    download_file(OCR_CHARSET_URL, &models_dir.join(OCR_CHARSET_FILE))?;
    fs::write(
        models_dir.join(READY_MARKER),
        serde_json::json!({
            "version": "ppocr-v5-rust",
            "detector": OCR_DET_MODEL_FILE,
            "recognizer": OCR_REC_MODEL_FILE,
            "charset": OCR_CHARSET_FILE,
        })
        .to_string(),
    )
    .context("写入 OCR 模型就绪标记失败")?;
    Ok(())
}

fn download_file(url: &str, target: &Path) -> anyhow::Result<()> {
    if target.exists() {
        return Ok(());
    }

    let response = reqwest::blocking::get(url)
        .with_context(|| format!("下载 OCR 模型失败: {}", url))?
        .error_for_status()
        .with_context(|| format!("OCR 模型下载返回错误状态: {}", url))?;
    let bytes = response.bytes().context("读取 OCR 模型下载内容失败")?;

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).context("创建 OCR 模型父目录失败")?;
    }

    let temp_path = target.with_extension("download");
    let mut file = fs::File::create(&temp_path)
        .with_context(|| format!("创建临时模型文件失败: {}", temp_path.display()))?;
    file.write_all(&bytes)
        .with_context(|| format!("写入临时模型文件失败: {}", temp_path.display()))?;
    file.flush()
        .with_context(|| format!("刷新临时模型文件失败: {}", temp_path.display()))?;
    fs::rename(&temp_path, target)
        .with_context(|| format!("保存模型文件失败: {}", target.display()))?;
    Ok(())
}
