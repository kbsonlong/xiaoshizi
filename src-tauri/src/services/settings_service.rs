use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::settings::{
    AiSettings, CloudConfigTestResult, CloudSyncConfig, LocalPreferences, SettingsBundle,
    SyncActivity,
};
use crate::repositories::settings_repository::SettingsRepository;
use crate::services::cloud_sync_service::CloudSyncService;
use crate::services::transaction_service::TransactionService;

const CLOUD_SYNC_KEY: &str = "cloud_sync_config";
const AI_SETTINGS_KEY: &str = "ai_settings";
const LOCAL_PREFERENCES_KEY: &str = "local_preferences";
const SYNC_ACTIVITY_KEY: &str = "sync_activity";
const SETTINGS_SCHEMA_VERSION_KEY: &str = "settings_schema_version";
const CURRENT_SETTINGS_SCHEMA_VERSION: u32 = 1;

pub struct SettingsService {
    repo: SettingsRepository,
    cloud_sync_service: CloudSyncService,
    transaction_service: TransactionService,
}

impl SettingsService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: SettingsRepository::new(db.clone()),
            cloud_sync_service: CloudSyncService::new(),
            transaction_service: TransactionService::new(db),
        }
    }

    pub fn get_settings_bundle(&self) -> AppResult<SettingsBundle> {
        let cloud_sync = self.get_cloud_sync_config()?;
        let ai = self.get_ai_settings()?;
        let local_preferences = self.get_local_preferences()?;
        let cloud_status = self.cloud_sync_service.get_status(&cloud_sync);
        let sync_activity = self.get_sync_activity()?;

        Ok(SettingsBundle {
            cloud_sync,
            ai,
            nlp_model: crate::models::settings::NlpModelStatus::default(),
            ocr_model: crate::models::settings::OcrModelStatus::default(),
            asr_model: crate::models::settings::AsrModelStatus::default(),
            local_preferences,
            cloud_status,
            sync_activity,
        })
    }

    pub fn migrate_settings_format(&self) -> AppResult<()> {
        let mut version = self.get_settings_schema_version()?;

        while version < CURRENT_SETTINGS_SCHEMA_VERSION {
            match version {
                0 => self.migrate_settings_v0_to_v1()?,
                _ => break,
            }
            version += 1;
            self.set_settings_schema_version(version)?;
        }

        // Re-normalize on every startup so malformed user data also gets repaired.
        self.migrate_cloud_sync_config()?;
        self.migrate_ai_settings()?;
        self.migrate_local_preferences()?;
        self.migrate_sync_activity()?;
        Ok(())
    }

    pub fn get_cloud_sync_config(&self) -> AppResult<CloudSyncConfig> {
        match self.repo.get_value(CLOUD_SYNC_KEY)? {
            Some(value) => Ok(serde_json::from_str(&value)?),
            None => Ok(CloudSyncConfig::default()),
        }
    }

    pub fn get_local_preferences(&self) -> AppResult<LocalPreferences> {
        match self.repo.get_value(LOCAL_PREFERENCES_KEY)? {
            Some(value) => Ok(normalize_local_preferences(serde_json::from_str(&value)?)),
            None => Ok(LocalPreferences::default()),
        }
    }

    pub fn get_ai_settings(&self) -> AppResult<AiSettings> {
        match self.repo.get_value(AI_SETTINGS_KEY)? {
            Some(value) => Ok(serde_json::from_str(&value)?),
            None => Ok(AiSettings::default()),
        }
    }

    pub fn save_cloud_sync_config(&self, config: CloudSyncConfig) -> AppResult<SettingsBundle> {
        self.repo
            .set_value(CLOUD_SYNC_KEY, &serde_json::to_string(&config)?)?;
        self.get_settings_bundle()
    }

    pub fn save_local_preferences(
        &self,
        preferences: LocalPreferences,
    ) -> AppResult<SettingsBundle> {
        self.repo
            .set_value(LOCAL_PREFERENCES_KEY, &serde_json::to_string(&preferences)?)?;
        self.get_settings_bundle()
    }

    pub fn save_ai_settings(&self, settings: AiSettings) -> AppResult<SettingsBundle> {
        self.repo
            .set_value(AI_SETTINGS_KEY, &serde_json::to_string(&settings)?)?;
        self.get_settings_bundle()
    }

    pub fn get_sync_activity(&self) -> AppResult<SyncActivity> {
        match self.repo.get_value(SYNC_ACTIVITY_KEY)? {
            Some(value) => Ok(serde_json::from_str(&value)?),
            None => Ok(SyncActivity::default()),
        }
    }

    pub fn save_sync_activity(&self, activity: SyncActivity) -> AppResult<()> {
        self.repo
            .set_value(SYNC_ACTIVITY_KEY, &serde_json::to_string(&activity)?)?;
        Ok(())
    }

    pub fn test_cloud_sync_config(
        &self,
        config: CloudSyncConfig,
    ) -> AppResult<CloudConfigTestResult> {
        Ok(self.cloud_sync_service.test_config(&config))
    }

    pub fn run_cloud_sync(
        &self,
        transactions: &[crate::models::transaction::Transaction],
    ) -> AppResult<SettingsBundle> {
        let config = self.get_cloud_sync_config()?;
        let result = match self.cloud_sync_service.run_sync(&config, transactions) {
            Ok(result) => result,
            Err(error) => {
                let failed_activity = SyncActivity {
                    last_synced_at: None,
                    last_sync_path: None,
                    last_sync_message: error.to_string(),
                    last_sync_success: false,
                };
                self.save_sync_activity(failed_activity)?;
                return self.get_settings_bundle();
            }
        };

        for transaction in &result.merged_transactions {
            self.transaction_service
                .upsert_synced_transaction(transaction)?;
        }

        self.save_sync_activity(result.activity)?;
        self.get_settings_bundle()
    }

    fn migrate_cloud_sync_config(&self) -> AppResult<()> {
        let current = self.repo.get_value(CLOUD_SYNC_KEY)?;
        let normalized = match current {
            Some(ref value) => serde_json::from_str::<CloudSyncConfig>(value)?,
            None => CloudSyncConfig::default(),
        };
        let next = serde_json::to_string(&normalized)?;
        if current.as_deref() != Some(next.as_str()) {
            self.repo.set_value(CLOUD_SYNC_KEY, &next)?;
        }
        Ok(())
    }

    fn migrate_ai_settings(&self) -> AppResult<()> {
        let current = self.repo.get_value(AI_SETTINGS_KEY)?;
        let normalized = match current {
            Some(ref value) => serde_json::from_str::<AiSettings>(value)?,
            None => AiSettings::default(),
        };
        let next = serde_json::to_string(&normalized)?;
        if current.as_deref() != Some(next.as_str()) {
            self.repo.set_value(AI_SETTINGS_KEY, &next)?;
        }
        Ok(())
    }

    fn migrate_local_preferences(&self) -> AppResult<()> {
        let current = self.repo.get_value(LOCAL_PREFERENCES_KEY)?;
        let normalized = match current {
            Some(ref value) => {
                normalize_local_preferences(serde_json::from_str::<LocalPreferences>(value)?)
            }
            None => LocalPreferences::default(),
        };
        let next = serde_json::to_string(&normalized)?;
        if current.as_deref() != Some(next.as_str()) {
            self.repo.set_value(LOCAL_PREFERENCES_KEY, &next)?;
        }
        Ok(())
    }

    fn migrate_sync_activity(&self) -> AppResult<()> {
        let current = self.repo.get_value(SYNC_ACTIVITY_KEY)?;
        let normalized = match current {
            Some(ref value) => serde_json::from_str::<SyncActivity>(value)?,
            None => SyncActivity::default(),
        };
        let next = serde_json::to_string(&normalized)?;
        if current.as_deref() != Some(next.as_str()) {
            self.repo.set_value(SYNC_ACTIVITY_KEY, &next)?;
        }
        Ok(())
    }

    fn migrate_settings_v0_to_v1(&self) -> AppResult<()> {
        self.migrate_cloud_sync_config()?;
        self.migrate_ai_settings()?;
        self.migrate_local_preferences()?;
        self.migrate_sync_activity()?;
        Ok(())
    }

    fn get_settings_schema_version(&self) -> AppResult<u32> {
        match self.repo.get_value(SETTINGS_SCHEMA_VERSION_KEY)? {
            Some(value) => Ok(value.parse::<u32>().unwrap_or(0)),
            None => Ok(0),
        }
    }

    fn set_settings_schema_version(&self, version: u32) -> AppResult<()> {
        self.repo
            .set_value(SETTINGS_SCHEMA_VERSION_KEY, &version.to_string())
    }
}

fn normalize_local_preferences(mut preferences: LocalPreferences) -> LocalPreferences {
    let mut normalized = Vec::new();
    let source = if preferences.account_options.is_empty() {
        LocalPreferences::default().account_options
    } else {
        preferences.account_options
    };

    for value in source {
        let trimmed = value.trim();
        if !trimmed.is_empty() && !normalized.iter().any(|item: &String| item == trimmed) {
            normalized.push(trimmed.to_string());
        }
    }

    if normalized.is_empty() {
        normalized = LocalPreferences::default().account_options;
    }

    if !normalized.contains(&preferences.default_account) {
        preferences.default_account = normalized[0].clone();
    }

    preferences.account_options = normalized;
    preferences
}
