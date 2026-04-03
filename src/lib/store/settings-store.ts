import { create } from "zustand";
import {
  getSettingsBundle,
  runCloudSync,
  saveCloudSyncConfig,
  saveLocalPreferences,
  testCloudSyncConfig,
} from "@/lib/api/settings";
import type {
  CloudConfigTestResult,
  CloudSyncConfig,
  LocalPreferences,
  SettingsBundle,
} from "@/types";

type SettingsStore = SettingsBundle & {
  loading: boolean;
  saving: boolean;
  testResult: CloudConfigTestResult | null;
  error: string | null;
  fetchSettings: () => Promise<void>;
  saveCloudSettings: (config: CloudSyncConfig) => Promise<void>;
  savePreferences: (preferences: LocalPreferences) => Promise<void>;
  testCloudSettings: (config: CloudSyncConfig) => Promise<void>;
  syncNow: () => Promise<void>;
};

const defaultBundle: SettingsBundle = {
  cloudSync: {
    enabled: false,
    providerName: "Cloudflare R2",
    endpoint: "",
    region: "auto",
    bucket: "",
    accessKey: "",
    secretKey: "",
    pathPrefix: "xiaoshizi",
    autoSyncOnLaunch: false,
  },
  localPreferences: {
    defaultAccount: "现金",
    defaultPageSize: 10,
    autoOpenAddDialog: false,
  },
  cloudStatus: {
    configured: false,
    enabled: false,
    message: "尚未配置云同步",
  },
  syncActivity: {
    lastSyncedAt: null,
    lastSyncPath: null,
    lastSyncMessage: "尚未执行云同步",
    lastSyncSuccess: false,
  },
};

export const useSettingsStore = create<SettingsStore>((set) => ({
  ...defaultBundle,
  loading: false,
  saving: false,
  testResult: null,
  error: null,

  fetchSettings: async () => {
    set({ loading: true, error: null });
    try {
      const bundle = await getSettingsBundle();
      set({ ...bundle, loading: false });
    } catch (error) {
      set({
        loading: false,
        error: error instanceof Error ? error.message : "加载设置失败",
      });
    }
  },

  saveCloudSettings: async (config) => {
    set({ saving: true, error: null });
    try {
      const bundle = await saveCloudSyncConfig(config);
      set({ ...bundle, saving: false });
    } catch (error) {
      set({
        saving: false,
        error: error instanceof Error ? error.message : "保存云同步设置失败",
      });
    }
  },

  savePreferences: async (preferences) => {
    set({ saving: true, error: null });
    try {
      const bundle = await saveLocalPreferences(preferences);
      set({ ...bundle, saving: false });
    } catch (error) {
      set({
        saving: false,
        error: error instanceof Error ? error.message : "保存本地偏好失败",
      });
    }
  },

  testCloudSettings: async (config) => {
    set({ saving: true, error: null, testResult: null });
    try {
      const result = await testCloudSyncConfig(config);
      set({ saving: false, testResult: result });
    } catch (error) {
      set({
        saving: false,
        error: error instanceof Error ? error.message : "测试云同步配置失败",
      });
    }
  },

  syncNow: async () => {
    set({ saving: true, error: null, testResult: null });
    try {
      const bundle = await runCloudSync();
      set({ ...bundle, saving: false });
    } catch (error) {
      set({
        saving: false,
        error: error instanceof Error ? error.message : "执行云同步失败",
      });
    }
  },
}));
