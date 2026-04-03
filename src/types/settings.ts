export type CloudSyncConfig = {
  enabled: boolean;
  providerName: string;
  endpoint: string;
  region: string;
  bucket: string;
  accessKey: string;
  secretKey: string;
  pathPrefix: string;
  autoSyncOnLaunch: boolean;
};

export type LocalPreferences = {
  defaultAccount: string;
  defaultPageSize: number;
  autoOpenAddDialog: boolean;
};

export type CloudSyncStatus = {
  configured: boolean;
  enabled: boolean;
  message: string;
};

export type CloudConfigTestResult = {
  success: boolean;
  message: string;
};

export type SettingsBundle = {
  cloudSync: CloudSyncConfig;
  localPreferences: LocalPreferences;
  cloudStatus: CloudSyncStatus;
  syncActivity: SyncActivity;
};

export type SyncActivity = {
  lastSyncedAt: string | null;
  lastSyncPath: string | null;
  lastSyncMessage: string;
  lastSyncSuccess: boolean;
};
