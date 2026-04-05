use crate::models::settings::AsrModelStatus;
use anyhow::{anyhow, Result};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::AppHandle;

#[derive(Clone)]
pub struct AsrService {
    status: Arc<Mutex<AsrModelStatus>>,
    _app_handle: AppHandle,
    _default_model_dir: PathBuf,
}

impl AsrService {
    pub fn new(app_handle: AppHandle, default_model_dir: PathBuf) -> Self {
        Self {
            status: Arc::new(Mutex::new(AsrModelStatus {
                ready: false,
                downloading: false,
                progress_percent: 0.0,
                downloaded_bytes: 0,
                total_bytes: 0,
                current_file: None,
                message: "Android 暂不支持本地语音识别".into(),
            })),
            _app_handle: app_handle,
            _default_model_dir: default_model_dir,
        }
    }

    pub fn start(&self, _model_dir: Option<String>) -> Result<()> {
        Err(anyhow!("Android 暂不支持本地语音识别"))
    }

    pub fn stop(&self) -> Result<()> {
        Ok(())
    }

    pub fn get_model_status(&self) -> AsrModelStatus {
        self.status.lock().map(|value| value.clone()).unwrap_or_else(|_| {
            AsrModelStatus {
                ready: false,
                downloading: false,
                progress_percent: 0.0,
                downloaded_bytes: 0,
                total_bytes: 0,
                current_file: None,
                message: "读取语音模型状态失败".into(),
            }
        })
    }
}

