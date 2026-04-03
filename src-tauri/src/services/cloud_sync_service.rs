use crate::cloud::s3_client::S3Client;
use crate::models::settings::{CloudConfigTestResult, CloudSyncConfig, CloudSyncStatus};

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
}
