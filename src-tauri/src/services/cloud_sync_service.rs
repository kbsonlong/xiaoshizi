use std::collections::HashMap;

use chrono::Utc;

use crate::cloud::s3_client::S3Client;
use crate::error::{AppError, AppResult};
use crate::models::settings::{
    CloudConfigTestResult, CloudSyncConfig, CloudSyncStatus, SyncActivity,
};
use crate::models::sync::CloudLedger;
use crate::models::transaction::Transaction;

pub struct CloudSyncService;

pub struct CloudSyncRunResult {
    pub activity: SyncActivity,
    pub merged_transactions: Vec<Transaction>,
}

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
                "云同步已启用，可执行双向同步".into()
            } else {
                "云同步配置已保存，但当前未启用".into()
            },
        }
    }

    pub fn test_config(&self, config: &CloudSyncConfig) -> CloudConfigTestResult {
        let validation = S3Client::validate_config(config);
        if !validation.success {
            return validation;
        }

        match S3Client::probe_config(config) {
            Ok(result) => result,
            Err(error) => CloudConfigTestResult {
                success: false,
                message: "远端探测失败".into(),
                can_read: false,
                can_write: false,
                read_message: format!("探测异常: {}", error),
                write_message: "未执行".into(),
            },
        }
    }

    pub fn run_sync(
        &self,
        config: &CloudSyncConfig,
        transactions: &[Transaction],
    ) -> AppResult<CloudSyncRunResult> {
        let validation = S3Client::validate_config(config);
        if !validation.success {
            return Err(AppError::Message(validation.message));
        }
        if !config.enabled {
            return Err(AppError::Message("云同步尚未启用".into()));
        }

        let now = Utc::now();
        let latest_key = build_latest_object_key(config);
        let backup_key = build_backup_object_key(config, now.format("%Y%m%d-%H%M%S").to_string());

        let remote_transactions = self
            .download_remote_ledger(config, &latest_key)?
            .map(|ledger| ledger.transactions)
            .unwrap_or_default();
        let merged_transactions = merge_transactions(transactions, &remote_transactions);

        let payload = serde_json::to_vec(&CloudLedger {
            exported_at: now.to_rfc3339(),
            app: "xiaoshizhi-bookkeeping".into(),
            version: "1.0.0".into(),
            transactions: merged_transactions.clone(),
        })?;

        S3Client::upload_json_backup(config, &latest_key, payload.clone())
            .map_err(AppError::from)?;
        S3Client::upload_json_backup(config, &backup_key, payload).map_err(AppError::from)?;

        Ok(CloudSyncRunResult {
            activity: SyncActivity {
                last_synced_at: Some(now.to_rfc3339()),
                last_sync_path: Some(latest_key.clone()),
                last_sync_message: format!(
                    "双向同步完成，合并后共有 {} 条记录，最新状态已上传到 {}",
                    merged_transactions.len(),
                    latest_key
                ),
                last_sync_success: true,
            },
            merged_transactions,
        })
    }

    fn download_remote_ledger(
        &self,
        config: &CloudSyncConfig,
        object_key: &str,
    ) -> AppResult<Option<CloudLedger>> {
        match S3Client::download_object(config, object_key).map_err(AppError::from)? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }
}

fn merge_transactions(local: &[Transaction], remote: &[Transaction]) -> Vec<Transaction> {
    let mut merged: HashMap<String, Transaction> = HashMap::new();

    for transaction in remote.iter().chain(local.iter()) {
        match merged.get(&transaction.uid) {
            Some(existing) if existing.updated_at >= transaction.updated_at => {}
            _ => {
                merged.insert(transaction.uid.clone(), transaction.clone());
            }
        }
    }

    let mut values = merged.into_values().collect::<Vec<_>>();
    values.sort_by(|left, right| {
        right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| right.date.cmp(&left.date))
    });
    values
}

fn build_latest_object_key(config: &CloudSyncConfig) -> String {
    let prefix = config.path_prefix.trim().trim_matches('/');
    if prefix.is_empty() {
        "state/latest-ledger.json".into()
    } else {
        format!("{}/state/latest-ledger.json", prefix)
    }
}

fn build_backup_object_key(config: &CloudSyncConfig, timestamp: String) -> String {
    let prefix = config.path_prefix.trim().trim_matches('/');
    if prefix.is_empty() {
        format!("backups/ledger-{}.json", timestamp)
    } else {
        format!("{}/backups/ledger-{}.json", prefix, timestamp)
    }
}
