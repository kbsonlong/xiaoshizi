import { Card } from "@/components/ui/card";

export function TransactionPage() {
  return (
    <Card>
      <h1 className="text-2xl font-bold">交易记录</h1>
      <p className="mt-3 text-sm text-muted-foreground">
        Phase 1 MVP 已经在首页提供完整录入和列表。这里预留给后续筛选、搜索和编辑功能。
      </p>
    </Card>
  );
}
