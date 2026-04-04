import { create } from "zustand";
import { extractErrorMessage } from "@/lib/error-utils";
import {
  getSettingsBundle,
  runCloudSync,
  saveAiSettings,
  saveCloudSyncConfig,
  saveLocalPreferences,
  testCloudSyncConfig,
} from "@/lib/api/settings";
import type {
  AiSettings,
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
  saveAiSettings: (settings: AiSettings) => Promise<void>;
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
  ai: {
    cloud: {
      enabled: false,
      providerName: "OpenAI Compatible",
      baseUrl: "https://api.openai.com/v1",
      apiKey: "",
      model: "gpt-4o-mini",
      timeoutSeconds: 20,
    },
    local: {
      enabled: true,
      modelName: "minilm-classifier",
      modelPath: "models/onnx/nlp/minilm-classifier.onnx",
    },
  },
  nlpModel: {
    ready: false,
    downloading: false,
    progressPercent: 0,
    downloadedBytes: 0,
    totalBytes: 0,
    currentFile: null,
    engine: "rule-engine",
    classifierReady: false,
    tokenizerReady: false,
    nerReady: false,
    intentReady: false,
    modelPath: "models/onnx/nlp/minilm-classifier.onnx",
    message: "当前版本使用内置规则引擎，尚未接入本地 NLP 模型下载与 ONNX 推理",
  },
  localPreferences: {
    defaultAccount: "现金",
    defaultPageSize: 10,
    autoOpenAddDialog: false,
    accountOptions: ["现金", "银行卡", "微信", "支付宝"],
  },
  ocrModel: {
    ready: false,
    downloading: false,
    progressPercent: 0,
    downloadedBytes: 0,
    totalBytes: 0,
    currentFile: null,
    message: "本地 OCR 模型尚未下载",
  },
  asrModel: {
    ready: false,
    downloading: false,
    progressPercent: 0,
    downloadedBytes: 0,
    totalBytes: 0,
    currentFile: null,
    message: "本地语音识别模型尚未下载",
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
      set({ ...normalizeBundle(bundle), loading: false });
    } catch (error) {
      set({
        loading: false,
        error: extractErrorMessage(error, "加载设置失败"),
      });
    }
  },

  saveCloudSettings: async (config) => {
    set({ saving: true, error: null });
    try {
      const bundle = await saveCloudSyncConfig(config);
      set({ ...normalizeBundle(bundle), saving: false });
    } catch (error) {
      set({
        saving: false,
        error: extractErrorMessage(error, "保存云同步设置失败"),
      });
    }
  },

  saveAiSettings: async (settings) => {
    set({ saving: true, error: null });
    try {
      const bundle = await saveAiSettings(settings);
      set({ ...normalizeBundle(bundle), saving: false });
    } catch (error) {
      set({
        saving: false,
        error: extractErrorMessage(error, "保存 AI 设置失败"),
      });
    }
  },

  savePreferences: async (preferences) => {
    set({ saving: true, error: null });
    try {
      const bundle = await saveLocalPreferences(preferences);
      set({ ...normalizeBundle(bundle), saving: false });
    } catch (error) {
      set({
        saving: false,
        error: extractErrorMessage(error, "保存本地偏好失败"),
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
        error: extractErrorMessage(error, "测试云同步配置失败"),
      });
    }
  },

  syncNow: async () => {
    set({ saving: true, error: null, testResult: null });
    try {
      const bundle = await runCloudSync();
      set({ ...normalizeBundle(bundle), saving: false });
    } catch (error) {
      set({
        saving: false,
        error: extractErrorMessage(error, "执行云同步失败"),
      });
    }
  },
}));

function normalizeBundle(bundle: Partial<SettingsBundle>): SettingsBundle {
  const accountOptions = normalizeAccountOptions(
    bundle.localPreferences?.accountOptions,
  );
  const defaultAccount = accountOptions.includes(
    bundle.localPreferences?.defaultAccount ?? "",
  )
    ? (bundle.localPreferences?.defaultAccount as string)
    : accountOptions[0];

  return {
    cloudSync: {
      ...defaultBundle.cloudSync,
      ...bundle.cloudSync,
    },
    ai: {
      cloud: {
        ...defaultBundle.ai.cloud,
        ...bundle.ai?.cloud,
      },
      local: {
        ...defaultBundle.ai.local,
        ...bundle.ai?.local,
      },
    },
    nlpModel: {
      ...defaultBundle.nlpModel,
      ...bundle.nlpModel,
    },
    localPreferences: {
      ...defaultBundle.localPreferences,
      ...bundle.localPreferences,
      defaultAccount,
      accountOptions,
    },
    ocrModel: {
      ...defaultBundle.ocrModel,
      ...bundle.ocrModel,
    },
    asrModel: {
      ...defaultBundle.asrModel,
      ...bundle.asrModel,
    },
    cloudStatus: {
      ...defaultBundle.cloudStatus,
      ...bundle.cloudStatus,
    },
    syncActivity: {
      ...defaultBundle.syncActivity,
      ...bundle.syncActivity,
    },
  };
}

function normalizeAccountOptions(values: string[] | undefined) {
  const source = Array.isArray(values) ? values : defaultBundle.localPreferences.accountOptions;
  const result: string[] = [];
  for (const value of source) {
    const trimmed = String(value ?? "").trim();
    if (trimmed && !result.includes(trimmed)) {
      result.push(trimmed);
    }
  }
  return result.length > 0 ? result : defaultBundle.localPreferences.accountOptions;
}
