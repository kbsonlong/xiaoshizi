import { useEffect } from "react";
import { CategoryBreakdown } from "@/components/transaction/category-breakdown";
import { Card } from "@/components/ui/card";
import { useTransactionStore } from "@/lib/store/transaction-store";
import { getTransactionMetrics } from "@/lib/utils/transaction-stats";

export function StatisticsPage() {
  const { transactions, fetchBootstrap } = useTransactionStore();

  useEffect(() => {
    void fetchBootstrap();
  }, [fetchBootstrap]);

  const metrics = getTransactionMetrics(transactions);

  return (
    <div className="space-y-6">
      <Card>
        <h1 className="text-2xl font-bold">统计分析</h1>
        <p className="mt-3 text-sm text-muted-foreground">
          这里先用本地交易数据输出阶段性统计，后续再升级成图表和趋势面板。
        </p>
        <div className="mt-6 grid gap-4 md:grid-cols-4">
          <MetricCard label="交易总数" value={String(metrics.transactionCount)} />
          <MetricCard label="总收入" value={`¥${metrics.incomeTotal.toFixed(2)}`} />
          <MetricCard label="总支出" value={`¥${metrics.expenseTotal.toFixed(2)}`} />
          <MetricCard label="结余" value={`¥${metrics.balance.toFixed(2)}`} />
        </div>
      </Card>

      <div className="grid gap-6 xl:grid-cols-2">
        <CategoryBreakdown
          emptyText="还没有支出分类统计。"
          items={metrics.topExpenseCategories}
          title="支出分类排行"
          toneClassName="text-red-500"
        />
        <CategoryBreakdown
          emptyText="还没有收入分类统计。"
          items={metrics.topIncomeCategories}
          title="收入分类排行"
          toneClassName="text-emerald-600"
        />
      </div>

      <Card>
        <h2 className="text-lg font-bold">最近月份</h2>
        {metrics.byMonth.length === 0 ? (
          <p className="mt-4 text-sm text-muted-foreground">还没有月度数据。</p>
        ) : (
          <div className="mt-5 overflow-hidden rounded-2xl border border-border/70">
            <div className="grid grid-cols-4 gap-3 border-b border-border/70 bg-secondary/50 px-4 py-3 text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
              <span>月份</span>
              <span>收入</span>
              <span>支出</span>
              <span>结余</span>
            </div>
            <div className="divide-y divide-border/70">
              {metrics.byMonth.map((item) => (
                <div key={item.month} className="grid grid-cols-4 gap-3 px-4 py-3 text-sm">
                  <span className="font-medium">{item.month}</span>
                  <span className="text-emerald-600">¥{item.income.toFixed(2)}</span>
                  <span className="text-red-500">¥{item.expense.toFixed(2)}</span>
                  <span className={item.balance >= 0 ? "text-foreground" : "text-red-500"}>
                    ¥{item.balance.toFixed(2)}
                  </span>
                </div>
              ))}
            </div>
          </div>
        )}
      </Card>
    </div>
  );
}

function MetricCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-2xl bg-secondary/70 px-4 py-4">
      <p className="text-sm text-muted-foreground">{label}</p>
      <p className="mt-2 text-2xl font-bold">{value}</p>
    </div>
  );
}
