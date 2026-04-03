import { useEffect } from "react";
import { format, isValid } from "date-fns";
import { useForm } from "react-hook-form";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { useSettingsStore } from "@/lib/store/settings-store";
import type { AiSettings, CloudSyncConfig, LocalPreferences } from "@/types";

export function SettingsPage() {
  const {
    cloudSync,
    ai,
    nlpModel,
    cloudStatus,
    syncActivity,
    ocrModel,
    localPreferences,
    loading,
    saving,
    error,
    testResult,
    fetchSettings,
    saveCloudSettings,
    saveAiSettings,
    savePreferences,
    syncNow,
    testCloudSettings,
  } = useSettingsStore();
  const cloudForm = useForm<CloudSyncConfig>({
    defaultValues: cloudSync,
  });
  const preferenceForm = useForm<LocalPreferences>({
    defaultValues: localPreferences,
  });
  const aiForm = useForm<AiSettings>({
    defaultValues: ai,
  });

  useEffect(() => {
    void fetchSettings();
  }, [fetchSettings]);

  useEffect(() => {
    cloudForm.reset(cloudSync);
  }, [cloudForm, cloudSync]);

  useEffect(() => {
    preferenceForm.reset(localPreferences);
  }, [localPreferences, preferenceForm]);

  useEffect(() => {
    aiForm.reset(ai);
  }, [ai, aiForm]);

  useEffect(() => {
    if (!ocrModel.downloading && !nlpModel.downloading) {
      return;
    }

    const timer = window.setInterval(() => {
      void fetchSettings();
    }, 3000);

    return () => window.clearInterval(timer);
  }, [fetchSettings, nlpModel.downloading, ocrModel.downloading]);

  return (
    <div className="space-y-6">
      <Card>
        <h1 className="text-2xl font-bold">设置</h1>
        <p className="mt-3 text-sm text-muted-foreground">
          第一版先把 S3 兼容云同步配置和本地偏好持久化到本机，后续在此基础上接入真实同步任务。
        </p>
        <div className="mt-5 rounded-2xl bg-secondary/60 px-4 py-4 text-sm">
          <p className="font-semibold">当前云同步状态</p>
          <p className="mt-2 text-muted-foreground">{cloudStatus.message}</p>
        </div>
        <div className="mt-4 grid gap-4 md:grid-cols-3">
          <StatusCard
            label="最近同步"
            value={formatSyncDate(syncActivity.lastSyncedAt)}
          />
          <StatusCard
            label="同步结果"
            value={syncActivity.lastSyncSuccess ? "成功" : "未完成"}
          />
          <StatusCard
            label="最近对象路径"
            value={syncActivity.lastSyncPath ?? "暂无"}
          />
        </div>
        <div className="mt-4 rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
          <p className="font-semibold">最近同步日志</p>
          <p className="mt-2 text-muted-foreground">
            {syncActivity.lastSyncMessage}
          </p>
        </div>
        {error ? (
          <div className="mt-4 rounded-2xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-600">
            {error}
          </div>
        ) : null}
        {testResult ? (
          <div
            className={`mt-4 rounded-2xl px-4 py-3 text-sm ${
              testResult.success
                ? "border border-emerald-200 bg-emerald-50 text-emerald-700"
                : "border border-amber-200 bg-amber-50 text-amber-700"
            }`}
          >
            <p className="font-semibold">{testResult.message}</p>
            <p className="mt-2">读取探测: {testResult.readMessage}</p>
            <p className="mt-1">写入探测: {testResult.writeMessage}</p>
          </div>
        ) : null}
        <div className="mt-4 rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
          <p className="font-semibold">已保存凭证预览</p>
          <p className="mt-2 text-muted-foreground">
            Access Key: {maskAccessKey(cloudSync.accessKey)}
          </p>
          <p className="mt-1 text-muted-foreground">
            Secret Key: {maskSecretKey(cloudSync.secretKey)}
          </p>
        </div>
      </Card>

      <Card>
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="text-xl font-bold">云同步配置</h2>
            <p className="mt-2 text-sm text-muted-foreground">
              支持通用 S3 兼容存储，例如 Cloudflare R2、MinIO、AWS S3。
            </p>
          </div>
          <label className="flex items-center gap-2 text-sm font-medium">
            <input
              {...cloudForm.register("enabled")}
              type="checkbox"
            />
            启用云同步
          </label>
        </div>

        <form className="mt-6 grid gap-4 md:grid-cols-2">
          <Field label="服务名称">
            <Input {...cloudForm.register("providerName")} />
          </Field>
          <Field label="Endpoint">
            <Input
              placeholder="https://<account>.r2.cloudflarestorage.com"
              {...cloudForm.register("endpoint")}
            />
          </Field>
          <Field label="Region">
            <Input {...cloudForm.register("region")} />
          </Field>
          <Field label="Bucket">
            <Input {...cloudForm.register("bucket")} />
          </Field>
          <Field label="Access Key">
            <Input {...cloudForm.register("accessKey")} />
          </Field>
          <Field label="Secret Key">
            <Input type="password" {...cloudForm.register("secretKey")} />
          </Field>
          <Field label="Path Prefix">
            <Input {...cloudForm.register("pathPrefix")} />
          </Field>
          <label className="space-y-2 text-sm font-medium">
            启动时自动尝试同步
            <Select {...cloudForm.register("autoSyncOnLaunch")}>
              <option value="false">否</option>
              <option value="true">是</option>
            </Select>
          </label>
        </form>

        <div className="mt-6 flex flex-wrap justify-end gap-3">
          <Button
            type="button"
            variant="ghost"
            onClick={() => void syncNow()}
            disabled={loading || saving}
          >
            立即同步
          </Button>
          <Button
            type="button"
            variant="secondary"
            onClick={() =>
              void testCloudSettings(normalizeCloudConfig(cloudForm.getValues()))
            }
            disabled={loading || saving}
          >
            测试配置
          </Button>
          <Button
            type="button"
            onClick={() =>
              void saveCloudSettings(normalizeCloudConfig(cloudForm.getValues()))
            }
            disabled={loading || saving}
          >
            保存云同步设置
          </Button>
        </div>
      </Card>

      <Card>
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="text-xl font-bold">AI 配置</h2>
            <p className="mt-2 text-sm text-muted-foreground">
              云端优先使用 OpenAI 兼容接口，调用失败或未配置时自动回退到本地轻量模型。
            </p>
          </div>
          <label className="flex items-center gap-2 text-sm font-medium">
            <input
              {...aiForm.register("cloud.enabled")}
              type="checkbox"
            />
            启用云端 AI
          </label>
        </div>

        <div className="mt-6 grid gap-4 md:grid-cols-2">
          <Field label="云端服务名称">
            <Input {...aiForm.register("cloud.providerName")} />
          </Field>
          <Field label="Base URL">
            <Input
              placeholder="https://api.openai.com/v1"
              {...aiForm.register("cloud.baseUrl")}
            />
          </Field>
          <Field label="API Key">
            <Input type="password" {...aiForm.register("cloud.apiKey")} />
          </Field>
          <Field label="模型名称">
            <Input {...aiForm.register("cloud.model")} />
          </Field>
          <Field label="超时时间（秒）">
            <Input type="number" {...aiForm.register("cloud.timeoutSeconds")} />
          </Field>
          <div className="rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm text-muted-foreground">
            <p className="font-semibold text-foreground">本地兜底模型</p>
            <p className="mt-2">模型名: {ai.local.modelName}</p>
            <p className="mt-1 break-all">模型路径: {ai.local.modelPath}</p>
            <p className="mt-1">当前策略: 云端失败自动回退本地</p>
          </div>
        </div>

        <div className="mt-4 rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
          <p className="font-semibold">已保存 AI 凭证预览</p>
          <p className="mt-2 text-muted-foreground">
            Cloud API Key: {maskSecretKey(ai.cloud.apiKey)}
          </p>
          <p className="mt-1 text-muted-foreground">
            Cloud Model: {ai.cloud.model || "未保存"}
          </p>
        </div>

        <div className="mt-4 rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
          <p className="font-semibold">本地 NLP 引擎</p>
          <p className="mt-2 text-muted-foreground">
            状态：{nlpModel.ready ? "基础模型已就绪" : nlpModel.downloading ? "下载中" : "规则引擎"}
          </p>
          {nlpModel.downloading ? (
            <>
              <div className="mt-3 h-2 overflow-hidden rounded-full bg-secondary/80">
                <div
                  className="h-full rounded-full bg-sky-500 transition-[width] duration-300"
                  style={{ width: `${Math.max(0, Math.min(100, nlpModel.progressPercent))}%` }}
                />
              </div>
              <p className="mt-2 text-muted-foreground">
                进度：{nlpModel.progressPercent.toFixed(1)}%
                {nlpModel.currentFile ? ` · 当前文件：${nlpModel.currentFile}` : ""}
              </p>
            </>
          ) : null}
          <p className="mt-1 text-muted-foreground">引擎：{nlpModel.engine}</p>
          <p className="mt-1 text-muted-foreground">
            基础分类：{nlpModel.classifierReady ? "已就绪" : "未就绪"} · Tokenizer：
            {nlpModel.tokenizerReady ? "已就绪" : "未就绪"} · NER：
            {nlpModel.nerReady ? "已安装" : "预留"} · 意图：
            {nlpModel.intentReady ? "已安装" : "预留"}
          </p>
          <p className="mt-1 break-all text-muted-foreground">
            模型路径：{nlpModel.modelPath || "未配置"}
          </p>
          <p className="mt-1 text-muted-foreground">{nlpModel.message}</p>
        </div>

        <div className="mt-4 rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
          <p className="font-semibold">本地 OCR 模型</p>
          <p className="mt-2 text-muted-foreground">
            状态：{ocrModel.ready ? "已就绪" : ocrModel.downloading ? "下载中" : "未就绪"}
          </p>
          {ocrModel.downloading ? (
            <>
              <div className="mt-3 h-2 overflow-hidden rounded-full bg-secondary/80">
                <div
                  className="h-full rounded-full bg-orange-500 transition-[width] duration-300"
                  style={{ width: `${Math.max(0, Math.min(100, ocrModel.progressPercent))}%` }}
                />
              </div>
              <p className="mt-2 text-muted-foreground">
                进度：{ocrModel.progressPercent.toFixed(1)}%
                {ocrModel.currentFile ? ` · 当前文件：${ocrModel.currentFile}` : ""}
              </p>
            </>
          ) : null}
          <p className="mt-1 text-muted-foreground">{ocrModel.message}</p>
          <p className="mt-1 break-all text-muted-foreground">
            模型目录：~/Library/Application Support/com.xiaoshizi.bookkeeping/models/ocr
          </p>
        </div>

        <div className="mt-6 flex justify-end">
          <Button
            type="button"
            onClick={() => void saveAiSettings(normalizeAiSettings(aiForm.getValues()))}
            disabled={loading || saving}
          >
            保存 AI 设置
          </Button>
        </div>
      </Card>

      <Card>
        <h2 className="text-xl font-bold">本地偏好</h2>
        <p className="mt-2 text-sm text-muted-foreground">
          这些选项只影响本机桌面端行为，不会上传到云端。
        </p>

        <form className="mt-6 grid gap-4 md:grid-cols-2">
          <label className="space-y-2 text-sm font-medium">
            默认账户
            <Select {...preferenceForm.register("defaultAccount")}>
              {watchAccountOptions(preferenceForm.watch("accountOptions")).map((account) => (
                <option key={account} value={account}>
                  {account}
                </option>
              ))}
            </Select>
          </label>
          <label className="space-y-2 text-sm font-medium">
            默认每页条数
            <Select {...preferenceForm.register("defaultPageSize")}>
              <option value="10">10</option>
              <option value="20">20</option>
              <option value="50">50</option>
            </Select>
          </label>
        </form>

        <div className="mt-5 rounded-2xl border border-border/70 bg-white/70 px-4 py-4 text-sm">
          <div className="flex items-center justify-between gap-3">
            <div>
              <p className="font-semibold">账户选项</p>
              <p className="mt-1 text-muted-foreground">
                默认提供现金、银行卡、微信、支付宝，也支持你自己添加。
              </p>
            </div>
            <Button
              type="button"
              variant="secondary"
              onClick={() => appendAccountOption(preferenceForm)}
            >
              新增账户
            </Button>
          </div>
          <div className="mt-4 grid gap-3">
            {watchAccountOptions(preferenceForm.watch("accountOptions")).map((account, index) => (
              <div key={`${account}-${index}`} className="grid gap-3 md:grid-cols-[1fr_auto]">
                <Input
                  value={account}
                  onChange={(event) =>
                    updateAccountOption(
                      preferenceForm,
                      index,
                      event.currentTarget.value,
                    )
                  }
                />
                <Button
                  type="button"
                  variant="ghost"
                  onClick={() => removeAccountOption(preferenceForm, index)}
                  disabled={watchAccountOptions(preferenceForm.watch("accountOptions")).length <= 1}
                >
                  删除
                </Button>
              </div>
            ))}
          </div>
        </div>

        <label className="mt-5 flex items-center gap-2 text-sm font-medium">
          <input
            {...preferenceForm.register("autoOpenAddDialog")}
            type="checkbox"
          />
          进入交易页时自动打开新增弹层
        </label>

        <div className="mt-6 flex justify-end">
          <Button
            type="button"
            onClick={() =>
              void savePreferences(normalizePreferences(preferenceForm.getValues()))
            }
            disabled={loading || saving}
          >
            保存本地偏好
          </Button>
        </div>
      </Card>
    </div>
  );
}

function Field({
  label,
  children,
}: {
  label: string;
  children: React.ReactNode;
}) {
  return (
    <label className="space-y-2 text-sm font-medium">
      {label}
      {children}
    </label>
  );
}

function StatusCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-2xl border border-border/70 bg-white/70 px-4 py-4">
      <p className="text-sm text-muted-foreground">{label}</p>
      <p className="mt-2 break-all text-sm font-semibold">{value}</p>
    </div>
  );
}

function formatSyncDate(value: string | null) {
  if (!value) {
    return "未执行";
  }

  const date = new Date(value);
  if (!isValid(date)) {
    return "时间格式异常";
  }

  return format(date, "yyyy-MM-dd HH:mm");
}

function normalizeCloudConfig(
  values: CloudSyncConfig & { autoSyncOnLaunch?: boolean | string },
): CloudSyncConfig {
  return {
    ...values,
    enabled: Boolean(values.enabled),
    autoSyncOnLaunch: String(values.autoSyncOnLaunch) === "true",
  };
}

function normalizePreferences(
  values: LocalPreferences & { defaultPageSize?: number | string },
): LocalPreferences {
  const accountOptions = uniqueAccounts(values.accountOptions);
  const defaultAccount = accountOptions.includes(values.defaultAccount)
    ? values.defaultAccount
    : accountOptions[0] ?? "现金";

  return {
    ...values,
    defaultAccount,
    defaultPageSize: Number(values.defaultPageSize) || 10,
    autoOpenAddDialog: Boolean(values.autoOpenAddDialog),
    accountOptions,
  };
}

function normalizeAiSettings(
  values: AiSettings & { cloud: AiSettings["cloud"] & { timeoutSeconds?: number | string } },
): AiSettings {
  return {
    cloud: {
      ...values.cloud,
      enabled: Boolean(values.cloud.enabled),
      timeoutSeconds: Number(values.cloud.timeoutSeconds) || 20,
    },
    local: {
      ...values.local,
      enabled: Boolean(values.local.enabled),
    },
  };
}

function maskAccessKey(value: string) {
  const trimmed = value.trim();
  if (!trimmed) {
    return "未保存";
  }
  if (trimmed.length <= 8) {
    return trimmed;
  }
  return `${trimmed.slice(0, 4)}...${trimmed.slice(-4)}`;
}

function maskSecretKey(value: string) {
  const trimmed = value.trim();
  if (!trimmed) {
    return "未保存";
  }
  if (trimmed.length <= 10) {
    return `${trimmed.slice(0, 2)}...${trimmed.slice(-2)}`;
  }
  return `${trimmed.slice(0, 4)}...${trimmed.slice(-6)}`;
}

function appendAccountOption(
  form: ReturnType<typeof useForm<LocalPreferences>>,
) {
  const current = watchAccountOptions(form.getValues("accountOptions"));
  const nextLabel = `自定义账户${current.length - 3}`;
  form.setValue("accountOptions", [...current, nextLabel], {
    shouldDirty: true,
  });
}

function updateAccountOption(
  form: ReturnType<typeof useForm<LocalPreferences>>,
  index: number,
  value: string,
) {
  const current = watchAccountOptions(form.getValues("accountOptions"));
  current[index] = value;
  form.setValue("accountOptions", [...current], { shouldDirty: true });
}

function removeAccountOption(
  form: ReturnType<typeof useForm<LocalPreferences>>,
  index: number,
) {
  const current = watchAccountOptions(form.getValues("accountOptions"));
  const removed = current[index];
  const next = current.filter((_, currentIndex) => currentIndex !== index);
  const safeNext = next.length > 0 ? next : ["现金"];
  form.setValue("accountOptions", safeNext, { shouldDirty: true });
  if (form.getValues("defaultAccount") === removed) {
    form.setValue("defaultAccount", safeNext[0], { shouldDirty: true });
  }
}

function watchAccountOptions(value: string[] | undefined) {
  return uniqueAccounts(value ?? ["现金", "银行卡", "微信", "支付宝"]);
}

function uniqueAccounts(values: string[]) {
  const result: string[] = [];
  for (const value of values) {
    const trimmed = value.trim();
    if (trimmed && !result.includes(trimmed)) {
      result.push(trimmed);
    }
  }
  return result.length > 0 ? result : ["现金", "银行卡", "微信", "支付宝"];
}
