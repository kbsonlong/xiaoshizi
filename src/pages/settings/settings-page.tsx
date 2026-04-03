import { Card } from "@/components/ui/card";

export function SettingsPage() {
  return (
    <Card>
      <h1 className="text-2xl font-bold">设置</h1>
      <p className="mt-3 text-sm text-muted-foreground">
        云同步、AI 能力包和偏好设置会在后续阶段接入，这里先保留页面入口。
      </p>
    </Card>
  );
}
