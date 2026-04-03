use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::settings::{
    CloudConfigTestResult, CloudSyncConfig, LocalPreferences, SettingsBundle,
    SyncActivity,
};
use crate::repositories::settings_repository::SettingsRepository;
use crate::services::cloud_sync_service::CloudSyncService;

const CLOUD_SYNC_KEY: &str = "cloud_sync_config";
const LOCAL_PREFERENCES_KEY: &str = "local_preferences";
const SYNC_ACTIVITY_KEY: &str = "sync_activity";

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
        let sync_activity = self.get_sync_activity()?;

        Ok(SettingsBundle {
            cloud_sync,
            local_preferences,
            cloud_status,
            sync_activity,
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
        let activity = match self.cloud_sync_service.run_sync(&config, transactions) {
            Ok(activity) => activity,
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

        self.save_sync_activity(activity)?;
        self.get_settings_bundle()
    }
}
