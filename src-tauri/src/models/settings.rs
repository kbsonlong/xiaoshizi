use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncConfig {
    pub enabled: bool,
    pub provider_name: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
    pub path_prefix: String,
    pub auto_sync_on_launch: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPreferences {
    pub default_account: String,
    pub default_page_size: u32,
    pub auto_open_add_dialog: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncStatus {
    pub configured: bool,
    pub enabled: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudConfigTestResult {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncActivity {
    pub last_synced_at: Option<String>,
    pub last_sync_path: Option<String>,
    pub last_sync_message: String,
    pub last_sync_success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsBundle {
    pub cloud_sync: CloudSyncConfig,
    pub local_preferences: LocalPreferences,
    pub cloud_status: CloudSyncStatus,
    pub sync_activity: SyncActivity,
}

impl Default for CloudSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider_name: "Cloudflare R2".into(),
            endpoint: String::new(),
            region: "auto".into(),
            bucket: String::new(),
            access_key: String::new(),
            secret_key: String::new(),
            path_prefix: "xiaoshizi".into(),
            auto_sync_on_launch: false,
        }
    }
}

impl Default for LocalPreferences {
    fn default() -> Self {
        Self {
            default_account: "现金".into(),
            default_page_size: 10,
            auto_open_add_dialog: false,
        }
    }
}

impl Default for SyncActivity {
    fn default() -> Self {
        Self {
            last_synced_at: None,
            last_sync_path: None,
            last_sync_message: "尚未执行云同步".into(),
            last_sync_success: false,
        }
    }
}
