use chrono::Utc;
use serde::Serialize;

use crate::cloud::s3_client::S3Client;
use crate::error::{AppError, AppResult};
use crate::models::settings::{
    CloudConfigTestResult, CloudSyncConfig, CloudSyncStatus, SyncActivity,
};
use crate::models::transaction::Transaction;

pub struct CloudSyncService;

impl CloudSyncService {
    pub fn new() -> Self {
        Self
    }

    pub fn get_status(&self, config: &CloudSyncConfig) -> CloudSyncStatus {
        let test = S3Client::validate_config(config);

        if !test.success {
            return CloudSyncStatus {
                configured: false,
                enabled: config.enabled,
                message: "云同步配置未完成".into(),
            };
        }

        CloudSyncStatus {
            configured: true,
            enabled: config.enabled,
            message: if config.enabled {
                "云同步已启用，等待后续接入真实同步任务".into()
            } else {
                "云同步配置已保存，但当前未启用".into()
            },
        }
    }

    pub fn test_config(&self, config: &CloudSyncConfig) -> CloudConfigTestResult {
        S3Client::validate_config(config)
    }

    pub fn run_sync(
        &self,
        config: &CloudSyncConfig,
        transactions: &[Transaction],
    ) -> AppResult<SyncActivity> {
        let validation = S3Client::validate_config(config);
        if !validation.success {
            return Err(AppError::Message(validation.message));
        }
        if !config.enabled {
            return Err(AppError::Message("云同步尚未启用".into()));
        }

        let now = Utc::now();
        let object_key = build_object_key(config, now.format("%Y%m%d-%H%M%S").to_string());
        let payload = serde_json::to_vec(&CloudSyncPayload {
            exported_at: now.to_rfc3339(),
            app: "xiaoshizhi-bookkeeping".into(),
            version: "1.0.0".into(),
            transactions: transactions.to_vec(),
        })?;

        S3Client::upload_json_backup(config, &object_key, payload).map_err(AppError::from)?;

        Ok(SyncActivity {
            last_synced_at: Some(now.to_rfc3339()),
            last_sync_path: Some(object_key.clone()),
            last_sync_message: format!("已成功上传 {} 条交易到 {}", transactions.len(), object_key),
            last_sync_success: true,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CloudSyncPayload {
    exported_at: String,
    app: String,
    version: String,
    transactions: Vec<Transaction>,
}

fn build_object_key(config: &CloudSyncConfig, timestamp: String) -> String {
    let prefix = config.path_prefix.trim().trim_matches('/');
    if prefix.is_empty() {
        format!("backups/ledger-{}.json", timestamp)
    } else {
        format!("{}/backups/ledger-{}.json", prefix, timestamp)
    }
}
