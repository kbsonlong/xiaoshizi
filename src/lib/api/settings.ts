import { invoke } from "@tauri-apps/api/core";
import type {
  AiSettings,
  CloudConfigTestResult,
  CloudSyncConfig,
  LocalPreferences,
  SettingsBundle,
} from "@/types";

export function getSettingsBundle() {
  return invoke<SettingsBundle>("get_settings_bundle");
}

export function saveCloudSyncConfig(config: CloudSyncConfig) {
  return invoke<SettingsBundle>("save_cloud_sync_config", { config });
}

export function saveAiSettings(settings: AiSettings) {
  return invoke<SettingsBundle>("save_ai_settings", { settings });
}

export function saveLocalPreferences(preferences: LocalPreferences) {
  return invoke<SettingsBundle>("save_local_preferences", { preferences });
}

export function testCloudSyncConfig(config: CloudSyncConfig) {
  return invoke<CloudConfigTestResult>("test_cloud_sync_config", { config });
}

export function runCloudSync() {
  return invoke<SettingsBundle>("run_cloud_sync");
}
