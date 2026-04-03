use std::fs;
use std::io::Read;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{bail, Context};
use base64::Engine;
use image::DynamicImage;
use ocr_rs::OcrEngine as PaddleOcrEngine;
use reqwest::blocking::Client;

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
const DOWNLOAD_BUFFER_SIZE: usize = 64 * 1024;
const OCR_DOWNLOAD_CONNECT_TIMEOUT_SECS: u64 = 10;
const OCR_DOWNLOAD_REQUEST_TIMEOUT_SECS: u64 = 30;
const OCR_DOWNLOAD_USER_AGENT: &str = "xiaoshizi-bookkeeping/1.0";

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
        let cleaned_text = clean_ocr_text(&text);
        if cleaned_text.is_empty() {
            bail!("本地 OCR 未识别出可用文字");
        }

        Ok(cleaned_text)
    }

    pub fn ensure_models_download_started(&self) {
        if self.models_ready() {
            self.set_status(OcrModelStatus {
                ready: true,
                downloading: false,
                progress_percent: 100.0,
                downloaded_bytes: 0,
                total_bytes: 0,
                current_file: None,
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
                guard.progress_percent = 0.0;
                guard.downloaded_bytes = 0;
                guard.total_bytes = 0;
                guard.current_file = None;
                guard.message = "本地 OCR 模型缺失，已开始后台下载".into();
                should_spawn = true;
            }
        }

        if !should_spawn {
            return;
        }

        let models_dir = self.models_dir.clone();
        let status = self.status.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let result = download_ocr_models(&models_dir, &status);
            let mut guard = status.lock().expect("ocr status lock poisoned");
            match result {
                Ok(()) => {
                    guard.ready = true;
                    guard.downloading = false;
                    guard.progress_percent = 100.0;
                    guard.current_file = None;
                    guard.message = format!("本地 OCR 模型下载完成：{}", models_dir.display());
                }
                Err(error) => {
                    guard.ready = false;
                    guard.downloading = false;
                    guard.current_file = None;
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
                progress_percent: 100.0,
                downloaded_bytes: 0,
                total_bytes: 0,
                current_file: None,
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

fn clean_ocr_text(text: &str) -> String {
    let mut cleaned_lines = Vec::new();
    let mut seen_boundary = false;

    for raw_line in text.lines() {
        let line = normalize_ocr_line(raw_line);
        if line.is_empty() {
            continue;
        }

        if is_ocr_tail_boundary(&line) {
            seen_boundary = true;
            continue;
        }
        if seen_boundary {
            continue;
        }

        if is_ocr_noise_line(&line) {
            continue;
        }

        if cleaned_lines.last() == Some(&line) {
            continue;
        }

        cleaned_lines.push(line);
    }

    cleaned_lines.join("\n")
}

fn normalize_ocr_line(line: &str) -> String {
    line.replace('\t', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

fn is_ocr_tail_boundary(line: &str) -> bool {
    let boundary_keywords = ["备注", "点击写备注", "联系商家", "查看往来记录", "往来流水证明"];
    boundary_keywords.iter().any(|keyword| line.contains(keyword))
}

fn is_ocr_noise_line(line: &str) -> bool {
    let lowered = line.to_lowercase();
    let exact_noise = [
        "x",
        "更多",
        "请选择",
        "账单详情",
        "账单管理",
        "账单分类",
        "标签",
        "计入收支",
        "全部账单",
        "当前状态",
        "支付时间",
        "交易时间",
        "支付方式",
        "付款方式",
        "支付场景",
        "商品说明",
        "商户简称",
        "交易用户",
        "订单号",
        "交易单号",
        "商户单号",
        "流水号",
        "参考号",
        "支付奖励",
        "立即领取",
        "联系商家",
        "查看往来记录",
        "往来流水证明",
        "aa收款",
        "账单服务",
        "亲属卡管理",
        "客服中心",
    ];
    if exact_noise.iter().any(|keyword| lowered == keyword.to_lowercase()) {
        return true;
    }

    let contains_noise = [
        "自动生成标签统计报告",
        "本服务由财付通提供",
        "银行卡(",
        "信用卡(",
        "尾号",
        "立即领取",
        "积分",
    ];
    if contains_noise
        .iter()
        .any(|keyword| lowered.contains(&keyword.to_lowercase()))
    {
        return true;
    }

    if line.chars().count() <= 2 && !line.contains('.') && !line.starts_with('-') && !contains_cjk(line)
    {
        return true;
    }

    if line.chars().all(|ch| ch.is_ascii_digit()) && line.chars().count() <= 4 {
        return true;
    }

    let digit_count = line.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digit_count >= 12 && !contains_cjk(line) {
        return true;
    }

    if is_status_bar_line(line) {
        return true;
    }

    false
}

fn is_status_bar_line(line: &str) -> bool {
    let digit_count = line.chars().filter(|ch| ch.is_ascii_digit()).count();
    (line.contains(':') && digit_count <= 4) || (line.chars().all(|ch| ch.is_ascii_digit()) && digit_count <= 3)
}

fn contains_cjk(text: &str) -> bool {
    text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch))
}

#[cfg(test)]
mod tests {
    use super::clean_ocr_text;

    #[test]
    fn clean_ocr_text_removes_tail_and_noise() {
        let raw = "13:20
94
账单详情
淘宝闪购
-11.44
交易成功
支付时间
2026-03-31 18:56:44
付款方式
招商银行信用卡(4679)
商品说明
CoCo都可(番禺永旺广场店)外卖订单
备注
点击写备注
联系商家";
        let cleaned = clean_ocr_text(raw);
        assert!(cleaned.contains("淘宝闪购"));
        assert!(cleaned.contains("-11.44"));
        assert!(cleaned.contains("CoCo都可(番禺永旺广场店)外卖订单"));
        assert!(!cleaned.contains("13:20"));
        assert!(!cleaned.contains("94"));
        assert!(!cleaned.contains("备注"));
        assert!(!cleaned.contains("联系商家"));
        assert!(!cleaned.contains("招商银行信用卡(4679)"));
    }
}

fn download_ocr_models(
    models_dir: &Path,
    status: &Arc<Mutex<OcrModelStatus>>,
) -> anyhow::Result<()> {
    fs::create_dir_all(models_dir).context("创建 OCR 模型目录失败")?;
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(OCR_DOWNLOAD_CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(OCR_DOWNLOAD_REQUEST_TIMEOUT_SECS))
        .user_agent(OCR_DOWNLOAD_USER_AGENT)
        .build()
        .context("创建 OCR 下载客户端失败")?;

    let download_plan = [
        (OCR_DET_MODEL_URL, models_dir.join(OCR_DET_MODEL_FILE), OCR_DET_MODEL_FILE),
        (OCR_REC_MODEL_URL, models_dir.join(OCR_REC_MODEL_FILE), OCR_REC_MODEL_FILE),
        (OCR_CHARSET_URL, models_dir.join(OCR_CHARSET_FILE), OCR_CHARSET_FILE),
    ];

    let mut completed_bytes = 0_u64;
    set_download_status(
        status,
        false,
        0,
        0,
        None,
        "正在获取 OCR 模型文件信息".into(),
    );
    let total_bytes = download_plan
        .iter()
        .map(|(url, target, _)| {
            if target.exists() {
                target
                    .metadata()
                    .map(|meta| meta.len())
                    .with_context(|| format!("读取模型文件大小失败: {}", target.display()))
            } else {
                fetch_content_length(&client, url)
            }
        })
        .collect::<anyhow::Result<Vec<_>>>()?
        .into_iter()
        .sum::<u64>();

    set_download_status(
        status,
        false,
        total_bytes,
        completed_bytes,
        None,
        "正在准备下载本地 OCR 模型".into(),
    );

    for (url, target, file_name) in download_plan {
        if target.exists() {
            completed_bytes += target
                .metadata()
                .map(|meta| meta.len())
                .with_context(|| format!("读取模型文件大小失败: {}", target.display()))?;
            set_download_status(
                status,
                false,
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

fn download_file(
    client: &Client,
    url: &str,
    target: &Path,
    file_name: &str,
    total_bytes: u64,
    completed_bytes: &mut u64,
    status: &Arc<Mutex<OcrModelStatus>>,
) -> anyhow::Result<()> {
    let mut response = client
        .get(url)
        .send()
        .with_context(|| format!("下载 OCR 模型失败: {}", url))?
        .error_for_status()
        .with_context(|| format!("OCR 模型下载返回错误状态: {}", url))?;
    let file_total_bytes = response
        .content_length()
        .ok_or_else(|| anyhow::anyhow!("无法获取模型文件大小: {}", file_name))?;

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).context("创建 OCR 模型父目录失败")?;
    }

    let temp_path = target.with_extension("download");
    let mut file = fs::File::create(&temp_path)
        .with_context(|| format!("创建临时模型文件失败: {}", temp_path.display()))?;
    let mut downloaded_in_file = 0_u64;
    let mut buffer = vec![0_u8; DOWNLOAD_BUFFER_SIZE];

    loop {
        let read = response
            .read(&mut buffer)
            .with_context(|| format!("读取模型下载流失败: {}", file_name))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .with_context(|| format!("写入临时模型文件失败: {}", temp_path.display()))?;
        downloaded_in_file += read as u64;
        set_download_status(
            status,
            false,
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
        false,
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
                .with_context(|| format!("模型大小请求返回错误状态: {}", url))?;
            if let Some(length) = response.content_length() {
                return Ok(length);
            }
        }
        Err(error) => {
            tracing::warn!("head request for ocr model size failed: {}: {}", url, error);
        }
    }

    let response = client
        .get(url)
        .send()
        .with_context(|| format!("获取模型大小失败: {}", url))?
        .error_for_status()
        .with_context(|| format!("模型大小请求返回错误状态: {}", url))?;
    response
        .content_length()
        .ok_or_else(|| anyhow::anyhow!("模型大小缺失: {}", url))
}

fn set_download_status(
    status: &Arc<Mutex<OcrModelStatus>>,
    ready: bool,
    total_bytes: u64,
    downloaded_bytes: u64,
    current_file: Option<String>,
    message: String,
) {
    if let Ok(mut guard) = status.lock() {
        guard.ready = ready;
        guard.downloading = !ready;
        guard.total_bytes = total_bytes;
        guard.downloaded_bytes = downloaded_bytes.min(total_bytes);
        guard.progress_percent = if total_bytes == 0 {
            0.0
        } else {
            ((guard.downloaded_bytes as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0)
        };
        guard.current_file = current_file;
        guard.message = message;
    }
}
