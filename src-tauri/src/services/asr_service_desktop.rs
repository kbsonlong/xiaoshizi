use crate::ai::asr_engine::Zipformer2CtcOnlineRecognizer;
use crate::models::settings::AsrModelStatus;
use anyhow::{anyhow, Result};
use bzip2::read::BzDecoder;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use reqwest::blocking::Client;
use serde::Serialize;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use tar::Archive;
use tauri::AppHandle;
use tauri::Emitter;

const ASR_DOWNLOAD_NOTICE: &str =
    "ASR_MODEL_DOWNLOAD_STARTED::本地语音识别模型缺失，已开始后台下载。下载完成后再试一次语音记账。";
const READY_MARKER: &str = ".rust_asr_ready.json";
const DOWNLOAD_BUFFER_SIZE: usize = 64 * 1024;
const ASR_DOWNLOAD_CONNECT_TIMEOUT_SECS: u64 = 10;
const ASR_DOWNLOAD_REQUEST_TIMEOUT_SECS: u64 = 30;
const ASR_DOWNLOAD_USER_AGENT: &str = "xiaoshizi-bookkeeping/1.0";

const DEFAULT_MODEL_ARCHIVE_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-streaming-zipformer-small-ctc-zh-int8-2025-04-01.tar.bz2";

#[derive(Clone)]
pub struct AsrService {
    app_handle: AppHandle,
    default_model_dir: PathBuf,
    session: Arc<Mutex<Option<AsrSession>>>,
    status: Arc<Mutex<AsrModelStatus>>,
}

struct AsrSession {
    stop: Arc<std::sync::atomic::AtomicBool>,
    join: JoinHandle<()>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AsrTextEvent {
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AsrErrorEvent {
    pub message: String,
}

impl AsrService {
    pub fn new(app_handle: AppHandle, default_model_dir: PathBuf) -> Self {
        let status = Arc::new(Mutex::new(AsrModelStatus::default()));
        refresh_status(&default_model_dir, &status);

        Self {
            app_handle,
            default_model_dir,
            session: Arc::new(Mutex::new(None)),
            status,
        }
    }

    pub fn start(&self, model_dir: Option<String>) -> Result<()> {
        let mut session_guard = self.session.lock().map_err(|_| anyhow!("ASR 状态锁异常"))?;
        if session_guard.is_some() {
            return Err(anyhow!("语音识别正在运行"));
        }

        let model_dir = model_dir
            .map(PathBuf::from)
            .unwrap_or_else(|| self.default_model_dir.clone());

        if !models_ready(&model_dir) {
            ensure_models_download_started(model_dir.clone(), self.status.clone())?;
            return Err(anyhow!(ASR_DOWNLOAD_NOTICE));
        }

        let app_handle = self.app_handle.clone();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_for_thread = stop.clone();

        let join = std::thread::spawn(move || {
            if let Err(error) = run_asr_session(app_handle.clone(), &model_dir, stop_for_thread) {
                let _ = app_handle.emit(
                    "asr_error",
                    AsrErrorEvent {
                        message: format!("{error:#}"),
                    },
                );
            }
        });

        *session_guard = Some(AsrSession { stop, join });
        Ok(())
    }

    pub fn stop(&self) -> Result<()> {
        let mut session_guard = self.session.lock().map_err(|_| anyhow!("ASR 状态锁异常"))?;
        let Some(session) = session_guard.take() else {
            return Ok(());
        };

        session
            .stop
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = session.join.join();
        Ok(())
    }

    pub fn get_model_status(&self) -> AsrModelStatus {
        self.status
            .lock()
            .map(|value| value.clone())
            .unwrap_or_else(|_| AsrModelStatus {
                ready: false,
                downloading: false,
                progress_percent: 0.0,
                downloaded_bytes: 0,
                total_bytes: 0,
                current_file: None,
                message: "读取语音模型状态失败".into(),
            })
    }
}

fn run_asr_session(
    app_handle: AppHandle,
    model_dir: &Path,
    stop: Arc<std::sync::atomic::AtomicBool>,
) -> Result<()> {
    let model_path = resolve_model_path(model_dir)?;
    let tokens_path = model_dir.join("tokens.txt");
    if !tokens_path.exists() {
        return Err(anyhow!(
            "未找到 tokens.txt：{}",
            tokens_path.to_string_lossy()
        ));
    }

    let recognizer = Zipformer2CtcOnlineRecognizer::new(
        model_path.to_string_lossy().as_ref(),
        tokens_path.to_string_lossy().as_ref(),
    )?;

    let stream = recognizer.create_stream();
    if stream.is_null() {
        return Err(anyhow!("创建 ASR stream 失败"));
    }

    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| anyhow!("未检测到默认麦克风输入设备"))?;

    let supported = device.default_input_config()?;
    let config: cpal::StreamConfig = supported.clone().into();
    let sample_rate = config.sample_rate.0 as i32;
    let channels = config.channels as usize;
    let device_name = device.name().unwrap_or_else(|_| "<unknown>".into());
    let sample_format = supported.sample_format();
    let audio_context = build_audio_context(&device_name, sample_format, sample_rate, channels);

    let (tx, rx) = std::sync::mpsc::channel::<Vec<f32>>();

    let app_handle_for_errors = app_handle.clone();
    let err_fn = move |err| {
        let _ = app_handle_for_errors.emit(
            "asr_error",
            AsrErrorEvent {
                message: format!("音频输入错误：{err}"),
            },
        );
    };

    let input_stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                let frame = downmix_to_mono_f32(data, channels);
                let _ = tx.send(frame);
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                let frame = downmix_to_mono_f32(data, channels);
                let _ = tx.send(frame);
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::U16 => device.build_input_stream(
            &config,
            move |data: &[u16], _| {
                let frame = downmix_to_mono_f32(data, channels);
                let _ = tx.send(frame);
            },
            err_fn,
            None,
        ),
        _ => {
            return Err(anyhow!("不支持的音频采样格式"));
        }
    };

    let input_stream = input_stream
        .map_err(|error| map_audio_backend_error(error.to_string(), &audio_context))?;
    input_stream.play()?;

    let mut last_text = String::new();
    while !stop.load(std::sync::atomic::Ordering::SeqCst) {
        let Ok(frame) = rx.recv_timeout(Duration::from_millis(200)) else {
            continue;
        };

        recognizer.accept_waveform(stream, sample_rate, &frame);
        recognizer.decode_until_not_ready(stream);
        let text = recognizer.get_result_text(stream);

        if text != last_text {
            last_text = text.clone();
            let _ = app_handle.emit("asr_partial", AsrTextEvent { text });
        }

        if recognizer.is_endpoint(stream) && !last_text.trim().is_empty() {
            let _ = app_handle.emit(
                "asr_final",
                AsrTextEvent {
                    text: last_text.clone(),
                },
            );
            break;
        }
    }

    recognizer.input_finished(stream);
    recognizer.decode_until_not_ready(stream);
    let final_text = recognizer.get_result_text(stream);
    if !final_text.trim().is_empty() && final_text != last_text {
        let _ = app_handle.emit("asr_final", AsrTextEvent { text: final_text });
    }

    recognizer.destroy_stream(stream);
    Ok(())
}

fn map_audio_backend_error(raw: String, audio_context: &str) -> anyhow::Error {
    let lower = raw.to_lowercase();
    if lower.contains("coreaudio")
        || lower.contains("microphone")
        || lower.contains("backend-specific")
    {
        return anyhow!(
            "无法访问麦克风。\n{audio_context}\n- 如果你是在开发模式（npm run tauri dev / cargo 运行）启动：请在系统设置 → 隐私与安全性 → 麦克风 中允许“终端/Terminal”（或你使用的 iTerm/IDE）。\n- 如果你是打包后的应用：请允许“小柿子记账”。\n原始错误：{raw}"
        );
    }

    anyhow!("无法启动麦克风输入。\n{audio_context}\n原始错误：{raw}")
}

fn build_audio_context(
    device_name: &str,
    sample_format: cpal::SampleFormat,
    sample_rate: i32,
    channels: usize,
) -> String {
    let exe_path = std::env::current_exe()
        .ok()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| "<unknown>".into());
    let is_bundle = exe_path.contains(".app/Contents/MacOS/");

    format!(
        "- 进程：{}\n- 是否 .app：{}\n- 默认输入设备：{}\n- 音频格式：{:?}\n- 采样率：{} Hz\n- 声道：{}",
        exe_path,
        if is_bundle { "是" } else { "否" },
        device_name,
        sample_format,
        sample_rate,
        channels
    )
}

fn resolve_model_path(model_dir: &Path) -> Result<PathBuf> {
    let candidates = [model_dir.join("model.int8.onnx"), model_dir.join("model.onnx")];

    for candidate in candidates {
        if candidate.exists() {
            return Ok(candidate);
        }
    }

    let mut first_onnx: Option<PathBuf> = None;
    for entry in std::fs::read_dir(model_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("onnx") {
            first_onnx = Some(path);
            break;
        }
    }

    first_onnx.ok_or_else(|| anyhow!("未找到 .onnx 模型文件：{}", model_dir.to_string_lossy()))
}

fn models_ready(model_dir: &Path) -> bool {
    if !model_dir.join(READY_MARKER).exists() {
        return false;
    }

    if !model_dir.join("tokens.txt").exists() {
        return false;
    }

    model_dir.join("model.int8.onnx").exists()
        || model_dir.join("model.onnx").exists()
        || std::fs::read_dir(model_dir)
            .ok()
            .and_then(|mut iter| {
                iter.find(|item| {
                    item.as_ref()
                        .ok()
                        .and_then(|e| {
                            e.path()
                                .extension()
                                .and_then(|s| s.to_str())
                                .map(|s| s == "onnx")
                        })
                        .unwrap_or(false)
                })
            })
            .is_some()
}

fn refresh_status(model_dir: &Path, status: &Arc<Mutex<AsrModelStatus>>) {
    if let Ok(mut guard) = status.lock() {
        if models_ready(model_dir) {
            guard.ready = true;
            guard.downloading = false;
            guard.progress_percent = 100.0;
            guard.message = "本地语音识别模型已就绪".into();
            return;
        }

        if !guard.downloading {
            guard.ready = false;
            guard.progress_percent = 0.0;
            guard.downloaded_bytes = 0;
            guard.total_bytes = 0;
            guard.current_file = None;
            guard.message = "本地语音识别模型尚未下载".into();
        }
    }
}

fn ensure_models_download_started(model_dir: PathBuf, status: Arc<Mutex<AsrModelStatus>>) -> Result<()> {
    if let Ok(mut guard) = status.lock() {
        if guard.downloading {
            return Ok(());
        }
        guard.ready = false;
        guard.downloading = true;
        guard.progress_percent = 0.0;
        guard.downloaded_bytes = 0;
        guard.total_bytes = 0;
        guard.current_file = Some("asr-models".into());
        guard.message = "本地语音识别模型缺失，已开始后台下载".into();
    }

    std::fs::create_dir_all(&model_dir)?;

    tauri::async_runtime::spawn_blocking(move || {
        let result = download_asr_model(&model_dir, &status);
        if let Ok(mut guard) = status.lock() {
            match result {
                Ok(()) => {
                    guard.ready = true;
                    guard.downloading = false;
                    guard.progress_percent = 100.0;
                    guard.current_file = None;
                    guard.message = "本地语音识别模型下载完成".into();
                }
                Err(error) => {
                    guard.ready = false;
                    guard.downloading = false;
                    guard.current_file = None;
                    guard.message = format!("本地语音识别模型下载失败: {error:#}");
                }
            }
        }
    });

    Ok(())
}

fn download_asr_model(model_dir: &Path, status: &Arc<Mutex<AsrModelStatus>>) -> Result<()> {
    let client = Client::builder()
        .user_agent(ASR_DOWNLOAD_USER_AGENT)
        .connect_timeout(Duration::from_secs(ASR_DOWNLOAD_CONNECT_TIMEOUT_SECS))
        .timeout(Duration::from_secs(ASR_DOWNLOAD_REQUEST_TIMEOUT_SECS))
        .build()?;

    let archive_path = model_dir.join("asr_model.tar.bz2.download");
    let final_archive_path = model_dir.join("asr_model.tar.bz2");

    let total_bytes = client
        .head(DEFAULT_MODEL_ARCHIVE_URL)
        .send()
        .ok()
        .and_then(|resp| {
            resp.headers()
                .get(reqwest::header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
        })
        .unwrap_or(0);

    if let Ok(mut guard) = status.lock() {
        guard.total_bytes = total_bytes;
        guard.current_file = Some("下载模型包".into());
        guard.message = "正在下载语音识别模型包".into();
    }

    let mut response = client.get(DEFAULT_MODEL_ARCHIVE_URL).send()?;
    let mut file = std::fs::File::create(&archive_path)?;
    let mut downloaded = 0u64;
    let mut buffer = vec![0u8; DOWNLOAD_BUFFER_SIZE];

    loop {
        let n = response.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n])?;
        downloaded += n as u64;

        if let Ok(mut guard) = status.lock() {
            guard.downloaded_bytes = downloaded;
            guard.total_bytes = total_bytes.max(guard.total_bytes);
            guard.progress_percent = if guard.total_bytes > 0 {
                (downloaded as f64 / guard.total_bytes as f64 * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            guard.current_file = Some("下载模型包".into());
            guard.message = "正在下载语音识别模型包".into();
        }
    }

    file.flush()?;
    std::fs::rename(&archive_path, &final_archive_path)?;

    if let Ok(mut guard) = status.lock() {
        guard.current_file = Some("解压模型包".into());
        guard.message = "正在解压语音识别模型包".into();
    }

    let unpack_dir = model_dir.join("unpacked.download");
    if unpack_dir.exists() {
        let _ = std::fs::remove_dir_all(&unpack_dir);
    }
    std::fs::create_dir_all(&unpack_dir)?;

    let tar_file = std::fs::File::open(&final_archive_path)?;
    let decoder = BzDecoder::new(tar_file);
    let mut archive = Archive::new(decoder);
    archive.unpack(&unpack_dir)?;

    let extracted_root = std::fs::read_dir(&unpack_dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| path.is_dir())
        .unwrap_or(unpack_dir.clone());

    let extracted_model = extracted_root.join("model.int8.onnx");
    let extracted_tokens = extracted_root.join("tokens.txt");

    if !extracted_model.exists() || !extracted_tokens.exists() {
        return Err(anyhow!("模型包结构不符合预期，未找到 model.int8.onnx/tokens.txt"));
    }

    std::fs::copy(&extracted_model, model_dir.join("model.int8.onnx"))?;
    std::fs::copy(&extracted_tokens, model_dir.join("tokens.txt"))?;
    if extracted_root.join("bpe.model").exists() {
        let _ = std::fs::copy(extracted_root.join("bpe.model"), model_dir.join("bpe.model"));
    }

    std::fs::write(model_dir.join(READY_MARKER), "{}")?;
    let _ = std::fs::remove_dir_all(&unpack_dir);

    Ok(())
}

fn downmix_to_mono_f32<T>(data: &[T], channels: usize) -> Vec<f32>
where
    T: cpal::Sample + Copy,
    f32: cpal::FromSample<T>,
{
    if channels <= 1 {
        return data.iter().map(|item| item.to_sample::<f32>()).collect();
    }

    let mut out = Vec::with_capacity(data.len() / channels);
    for frame in data.chunks(channels) {
        let mut sum = 0.0f32;
        for sample in frame {
            sum += sample.to_sample::<f32>();
        }
        out.push(sum / channels as f32);
    }
    out
}

