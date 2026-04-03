import { useEffect } from "react";
import { AddTransactionDialog } from "@/components/transaction/add-transaction-dialog";
import { SummaryCards } from "@/components/transaction/summary-cards";
import { TransactionList } from "@/components/transaction/transaction-list";
import { Card } from "@/components/ui/card";
import { useTransactionStore } from "@/lib/store/transaction-store";

export function HomePage() {
  const {
    categories,
    error,
    loading,
    transactions,
    addTransaction,
    deleteTransaction,
    fetchBootstrap,
  } = useTransactionStore();

  useEffect(() => {
    void fetchBootstrap();
  }, [fetchBootstrap]);

  return (
    <div className="space-y-6">
      <section className="grid gap-6 xl:grid-cols-[1.15fr_0.85fr]">
        <Card className="bg-gradient-to-br from-white/90 to-orange-50/80">
          <p className="text-sm font-semibold uppercase tracking-[0.25em] text-primary">
            MVP
          </p>
          <h1 className="mt-3 text-4xl font-bold">桌面记账第一阶段已经就位</h1>
          <p className="mt-4 max-w-2xl text-sm leading-7 text-muted-foreground">
            当前版本打通了 Tauri v2、Rust、SQLite 和 React。你现在可以在桌面端新增交易并实时查看本地数据。
          </p>
          <div className="mt-6">
            <AddTransactionDialog
              categories={categories}
              loading={loading}
              onSubmit={addTransaction}
            />
          </div>
        </Card>
        <SummaryCards transactions={transactions} />
      </section>

      {error ? (
        <Card className="border-red-200 bg-red-50 text-sm text-red-600">{error}</Card>
      ) : null}

      <TransactionList transactions={transactions} onDelete={deleteTransaction} />
    </div>
  );
}
