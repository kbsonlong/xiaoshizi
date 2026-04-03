use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::settings::{
    CloudConfigTestResult, CloudSyncConfig, LocalPreferences, SettingsBundle,
};
use crate::repositories::settings_repository::SettingsRepository;
use crate::services::cloud_sync_service::CloudSyncService;

const CLOUD_SYNC_KEY: &str = "cloud_sync_config";
const LOCAL_PREFERENCES_KEY: &str = "local_preferences";

pub struct SettingsService {
    repo: SettingsRepository,
    cloud_sync_service: CloudSyncService,
}

impl SettingsService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: SettingsRepository::new(db),
            cloud_sync_service: CloudSyncService::new(),
        }
    }

    pub fn get_settings_bundle(&self) -> AppResult<SettingsBundle> {
        let cloud_sync = self.get_cloud_sync_config()?;
        let local_preferences = self.get_local_preferences()?;
        let cloud_status = self.cloud_sync_service.get_status(&cloud_sync);

        Ok(SettingsBundle {
            cloud_sync,
            local_preferences,
            cloud_status,
        })
    }

    pub fn get_cloud_sync_config(&self) -> AppResult<CloudSyncConfig> {
        match self.repo.get_value(CLOUD_SYNC_KEY)? {
            Some(value) => Ok(serde_json::from_str(&value)?),
            None => Ok(CloudSyncConfig::default()),
        }
    }

    pub fn get_local_preferences(&self) -> AppResult<LocalPreferences> {
        match self.repo.get_value(LOCAL_PREFERENCES_KEY)? {
            Some(value) => Ok(serde_json::from_str(&value)?),
            None => Ok(LocalPreferences::default()),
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
        self.repo.set_value(
            LOCAL_PREFERENCES_KEY,
            &serde_json::to_string(&preferences)?,
        )?;
        self.get_settings_bundle()
    }

    pub fn test_cloud_sync_config(
        &self,
        config: CloudSyncConfig,
    ) -> AppResult<CloudConfigTestResult> {
        Ok(self.cloud_sync_service.test_config(&config))
    }
}
