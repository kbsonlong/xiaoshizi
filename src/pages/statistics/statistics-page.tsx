import { Card } from "@/components/ui/card";

export function StatisticsPage() {
  return (
    <Card>
      <h1 className="text-2xl font-bold">统计分析</h1>
      <p className="mt-3 text-sm text-muted-foreground">
        当前阶段先完成数据采集和本地存储，图表与月度趋势会在后续阶段补齐。
      </p>
    </Card>
  );
}
