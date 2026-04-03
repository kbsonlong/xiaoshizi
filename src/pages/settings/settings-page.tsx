import { useEffect, useState } from "react";
import { format } from "date-fns";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { useSettingsStore } from "@/lib/store/settings-store";
import type { CloudSyncConfig, LocalPreferences } from "@/types";

export function SettingsPage() {
  const {
    cloudSync,
    cloudStatus,
    syncActivity,
    localPreferences,
    loading,
    saving,
    error,
    testResult,
    fetchSettings,
    saveCloudSettings,
    savePreferences,
    syncNow,
    testCloudSettings,
  } = useSettingsStore();
  const [cloudForm, setCloudForm] = useState<CloudSyncConfig>(cloudSync);
  const [preferenceForm, setPreferenceForm] =
    useState<LocalPreferences>(localPreferences);

  useEffect(() => {
    void fetchSettings();
  }, [fetchSettings]);

  useEffect(() => {
    setCloudForm(cloudSync);
  }, [cloudSync]);

  useEffect(() => {
    setPreferenceForm(localPreferences);
  }, [localPreferences]);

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
            value={
              syncActivity.lastSyncedAt
                ? format(new Date(syncActivity.lastSyncedAt), "yyyy-MM-dd HH:mm")
                : "未执行"
            }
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
            {testResult.message}
          </div>
        ) : null}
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
              checked={cloudForm.enabled}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  enabled: event.currentTarget.checked,
                }))
              }
              type="checkbox"
            />
            启用云同步
          </label>
        </div>

        <div className="mt-6 grid gap-4 md:grid-cols-2">
          <Field label="服务名称">
            <Input
              value={cloudForm.providerName}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  providerName: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <Field label="Endpoint">
            <Input
              placeholder="https://<account>.r2.cloudflarestorage.com"
              value={cloudForm.endpoint}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  endpoint: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <Field label="Region">
            <Input
              value={cloudForm.region}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  region: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <Field label="Bucket">
            <Input
              value={cloudForm.bucket}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  bucket: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <Field label="Access Key">
            <Input
              value={cloudForm.accessKey}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  accessKey: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <Field label="Secret Key">
            <Input
              type="password"
              value={cloudForm.secretKey}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  secretKey: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <Field label="Path Prefix">
            <Input
              value={cloudForm.pathPrefix}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  pathPrefix: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <label className="space-y-2 text-sm font-medium">
            启动时自动尝试同步
            <Select
              value={cloudForm.autoSyncOnLaunch ? "true" : "false"}
              onChange={(event) =>
                setCloudForm((current) => ({
                  ...current,
                  autoSyncOnLaunch: event.currentTarget.value === "true",
                }))
              }
            >
              <option value="false">否</option>
              <option value="true">是</option>
            </Select>
          </label>
        </div>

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
            onClick={() => void testCloudSettings(cloudForm)}
            disabled={loading || saving}
          >
            测试配置
          </Button>
          <Button
            type="button"
            onClick={() => void saveCloudSettings(cloudForm)}
            disabled={loading || saving}
          >
            保存云同步设置
          </Button>
        </div>
      </Card>

      <Card>
        <h2 className="text-xl font-bold">本地偏好</h2>
        <p className="mt-2 text-sm text-muted-foreground">
          这些选项只影响本机桌面端行为，不会上传到云端。
        </p>

        <div className="mt-6 grid gap-4 md:grid-cols-2">
          <Field label="默认账户">
            <Input
              value={preferenceForm.defaultAccount}
              onChange={(event) =>
                setPreferenceForm((current) => ({
                  ...current,
                  defaultAccount: event.currentTarget.value,
                }))
              }
            />
          </Field>
          <label className="space-y-2 text-sm font-medium">
            默认每页条数
            <Select
              value={String(preferenceForm.defaultPageSize)}
              onChange={(event) =>
                setPreferenceForm((current) => ({
                  ...current,
                  defaultPageSize: Number(event.currentTarget.value),
                }))
              }
            >
              <option value="10">10</option>
              <option value="20">20</option>
              <option value="50">50</option>
            </Select>
          </label>
        </div>

        <label className="mt-5 flex items-center gap-2 text-sm font-medium">
          <input
            checked={preferenceForm.autoOpenAddDialog}
            onChange={(event) =>
              setPreferenceForm((current) => ({
                ...current,
                autoOpenAddDialog: event.currentTarget.checked,
              }))
            }
            type="checkbox"
          />
          进入交易页时自动打开新增弹层
        </label>

        <div className="mt-6 flex justify-end">
          <Button
            type="button"
            onClick={() => void savePreferences(preferenceForm)}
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
