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
  accountOptions: string[];
};

export type CloudAiConfig = {
  enabled: boolean;
  providerName: string;
  baseUrl: string;
  apiKey: string;
  model: string;
  timeoutSeconds: number;
};

export type LocalAiConfig = {
  enabled: boolean;
  modelName: string;
  modelPath: string;
};

export type AiSettings = {
  cloud: CloudAiConfig;
  local: LocalAiConfig;
};

export type OcrModelStatus = {
  ready: boolean;
  downloading: boolean;
  progressPercent: number;
  downloadedBytes: number;
  totalBytes: number;
  currentFile: string | null;
  message: string;
};

export type AsrModelStatus = {
  ready: boolean;
  downloading: boolean;
  progressPercent: number;
  downloadedBytes: number;
  totalBytes: number;
  currentFile: string | null;
  message: string;
};

export type NlpModelStatus = {
  ready: boolean;
  downloading: boolean;
  progressPercent: number;
  downloadedBytes: number;
  totalBytes: number;
  currentFile: string | null;
  engine: string;
  classifierReady: boolean;
  tokenizerReady: boolean;
  nerReady: boolean;
  intentReady: boolean;
  modelPath: string;
  message: string;
};

export type CloudSyncStatus = {
  configured: boolean;
  enabled: boolean;
  message: string;
};

export type CloudConfigTestResult = {
  success: boolean;
  message: string;
  canRead: boolean;
  canWrite: boolean;
  readMessage: string;
  writeMessage: string;
};

export type SettingsBundle = {
  cloudSync: CloudSyncConfig;
  ai: AiSettings;
  nlpModel: NlpModelStatus;
  ocrModel: OcrModelStatus;
  asrModel: AsrModelStatus;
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
