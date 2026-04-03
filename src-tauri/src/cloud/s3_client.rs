use crate::models::settings::{CloudConfigTestResult, CloudSyncConfig};

pub struct S3Client;

impl S3Client {
    pub fn validate_config(config: &CloudSyncConfig) -> CloudConfigTestResult {
        if config.endpoint.trim().is_empty() {
            return CloudConfigTestResult {
                success: false,
                message: "endpoint 不能为空".into(),
            };
        }

        if !config.endpoint.starts_with("http://") && !config.endpoint.starts_with("https://") {
            return CloudConfigTestResult {
                success: false,
                message: "endpoint 需要包含 http:// 或 https://".into(),
            };
        }

        if config.bucket.trim().is_empty() {
            return CloudConfigTestResult {
                success: false,
                message: "bucket 不能为空".into(),
            };
        }

        if config.access_key.trim().is_empty() || config.secret_key.trim().is_empty() {
            return CloudConfigTestResult {
                success: false,
                message: "access key 和 secret key 不能为空".into(),
            };
        }

        CloudConfigTestResult {
            success: true,
            message: "配置字段校验通过。后续接入真实同步后会在此基础上做远端连通性校验。".into(),
        }
    }
}
