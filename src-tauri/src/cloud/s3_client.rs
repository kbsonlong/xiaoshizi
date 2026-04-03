use anyhow::{bail, Context};
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::config::Credentials;
use aws_sdk_s3::error::{DisplayErrorContext, ProvideErrorMetadata};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;
use tokio::runtime::Runtime;
use uuid::Uuid;

use crate::models::settings::{CloudConfigTestResult, CloudSyncConfig};

pub struct S3Client;

impl S3Client {
    pub fn validate_config(config: &CloudSyncConfig) -> CloudConfigTestResult {
        if config.endpoint.trim().is_empty() {
            return invalid_result("endpoint 不能为空");
        }

        if !config.endpoint.starts_with("http://") && !config.endpoint.starts_with("https://") {
            return invalid_result("endpoint 需要包含 http:// 或 https://");
        }

        if config.bucket.trim().is_empty() {
            return invalid_result("bucket 不能为空");
        }

        if config.access_key.trim().is_empty() || config.secret_key.trim().is_empty() {
            return invalid_result("access key 和 secret key 不能为空");
        }

        CloudConfigTestResult {
            success: true,
            message: "配置字段校验通过。".into(),
            can_read: false,
            can_write: false,
            read_message: "待检测".into(),
            write_message: "待检测".into(),
        }
    }

    pub fn upload_json_backup(
        config: &CloudSyncConfig,
        object_key: &str,
        payload: Vec<u8>,
    ) -> anyhow::Result<()> {
        let runtime = build_runtime()?;
        runtime.block_on(async {
            let client = build_client(config).await?;
            client
                .put_object()
                .bucket(&config.bucket)
                .key(object_key)
                .body(ByteStream::from(payload))
                .content_type("application/json")
                .send()
                .await
                .with_context(|| format!("failed to upload object {}", object_key))?;
            Ok(())
        })
    }

    pub fn download_object(
        config: &CloudSyncConfig,
        object_key: &str,
    ) -> anyhow::Result<Option<Vec<u8>>> {
        let runtime = build_runtime()?;
        runtime.block_on(async {
            let client = build_client(config).await?;
            match client
                .get_object()
                .bucket(&config.bucket)
                .key(object_key)
                .send()
                .await
            {
                Ok(output) => {
                    let bytes = output
                        .body
                        .collect()
                        .await
                        .context("failed to collect remote object body")?
                        .into_bytes()
                        .to_vec();
                    Ok(Some(bytes))
                }
                Err(error) => {
                    let text = format_sdk_error(&error);
                    if is_missing_object_error(&text) {
                        Ok(None)
                    } else {
                        bail!("download failed: {}", text)
                    }
                }
            }
        })
    }

    pub fn probe_config(config: &CloudSyncConfig) -> anyhow::Result<CloudConfigTestResult> {
        let runtime = build_runtime()?;
        runtime.block_on(async {
            let client = build_client(config).await?;
            let latest_key = build_latest_key(config);

            let (can_read, read_message) = match client
                .head_object()
                .bucket(&config.bucket)
                .key(&latest_key)
                .send()
                .await
            {
                Ok(_) => (true, format!("读取成功，已访问 {}", latest_key)),
                Err(error) => {
                    let text = format_sdk_error(&error);
                    if is_missing_object_error(&text) {
                        (true, format!("读取成功，{} 当前不存在", latest_key))
                    } else {
                        (false, format!("读取探测失败: {}", text))
                    }
                }
            };

            let probe_key = build_probe_key(config);
            let (can_write, write_message) = match client
                .put_object()
                .bucket(&config.bucket)
                .key(&probe_key)
                .body(ByteStream::from_static(b"xiaoshizi-probe"))
                .content_type("text/plain")
                .send()
                .await
            {
                Ok(_) => {
                    let cleanup = client
                        .delete_object()
                        .bucket(&config.bucket)
                        .key(&probe_key)
                        .send()
                        .await;
                    let cleanup_note = if cleanup.is_ok() {
                        "，临时探测文件已清理"
                    } else {
                        "，但临时探测文件清理失败"
                    };
                    (
                        true,
                        format!("写入成功，已验证 PutObject 权限{}", cleanup_note),
                    )
                }
                Err(error) => (false, format!("写入探测失败: {}", format_sdk_error(&error))),
            };

            let success = can_read && can_write;
            let message = if success {
                "远端探测通过，读写权限正常".into()
            } else if can_read && !can_write {
                "远端探测部分通过：可读但不可写".into()
            } else if !can_read && can_write {
                "远端探测部分通过：可写但不可读".into()
            } else {
                "远端探测失败：读写权限都未通过".into()
            };

            Ok(CloudConfigTestResult {
                success,
                message,
                can_read,
                can_write,
                read_message,
                write_message,
            })
        })
    }
}

fn invalid_result(message: &str) -> CloudConfigTestResult {
    CloudConfigTestResult {
        success: false,
        message: message.into(),
        can_read: false,
        can_write: false,
        read_message: "未执行".into(),
        write_message: "未执行".into(),
    }
}

fn build_runtime() -> anyhow::Result<Runtime> {
    Runtime::new().context("failed to create tokio runtime for S3 operations")
}

async fn build_client(config: &CloudSyncConfig) -> anyhow::Result<Client> {
    let credentials = Credentials::new(
        &config.access_key,
        &config.secret_key,
        None,
        None,
        "xiaoshizhi-bookkeeping",
    );

    let shared_config = aws_config::defaults(BehaviorVersion::latest())
        .credentials_provider(credentials)
        .region(Region::new(config.region.clone()))
        .endpoint_url(config.endpoint.trim_end_matches('/'))
        .load()
        .await;

    Ok(Client::new(&shared_config))
}

fn build_latest_key(config: &CloudSyncConfig) -> String {
    let prefix = config.path_prefix.trim().trim_matches('/');
    if prefix.is_empty() {
        "state/latest-ledger.json".into()
    } else {
        format!("{}/state/latest-ledger.json", prefix)
    }
}

fn build_probe_key(config: &CloudSyncConfig) -> String {
    let prefix = config.path_prefix.trim().trim_matches('/');
    let name = format!("probe-{}.txt", Uuid::new_v4());
    if prefix.is_empty() {
        format!("probe/{}", name)
    } else {
        format!("{}/probe/{}", prefix, name)
    }
}

fn is_missing_object_error(text: &str) -> bool {
    text.contains("NoSuchKey")
        || text.contains("NotFound")
        || text.contains("404")
        || text.contains("status: 404")
}

fn format_sdk_error<E>(error: &E) -> String
where
    E: std::fmt::Display + ProvideErrorMetadata + std::error::Error,
{
    let code = error.code().unwrap_or("unknown");
    let message = error.message().unwrap_or("no message");
    let context = DisplayErrorContext(error).to_string();

    if context == error.to_string() {
        format!("code={}, message={}", code, message)
    } else {
        format!("code={}, message={}, detail={}", code, message, context)
    }
}
