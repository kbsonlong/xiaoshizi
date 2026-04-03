use anyhow::Context;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::region::Region;
use std::str::FromStr;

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

    pub fn upload_json_backup(
        config: &CloudSyncConfig,
        object_key: &str,
        payload: Vec<u8>,
    ) -> anyhow::Result<()> {
        let credentials = Credentials::new(
            Some(&config.access_key),
            Some(&config.secret_key),
            None,
            None,
            None,
        )?;

        let region = if config.endpoint.contains("amazonaws.com") {
            Region::from_str(&config.region)?
        } else {
            Region::Custom {
                region: config.region.clone(),
                endpoint: config.endpoint.clone(),
            }
        };

        let bucket = Bucket::new(&config.bucket, region, credentials)
            .context("failed to build S3 bucket client")?;
        let response = bucket
            .put_object(object_key, &payload)
            .context("failed to upload backup object")?;

        if !(200..300).contains(&response.status_code()) {
            anyhow::bail!("upload failed with status {}", response.status_code());
        }

        Ok(())
    }
}
