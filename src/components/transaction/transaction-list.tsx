import { format } from "date-fns";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import type { Transaction } from "@/types/transaction";

type TransactionListProps = {
  transactions: Transaction[];
  onDelete: (id: number) => Promise<void>;
};

export function TransactionList({
  transactions,
  onDelete,
}: TransactionListProps) {
  if (transactions.length === 0) {
    return (
      <Card className="flex min-h-64 items-center justify-center text-muted-foreground">
        还没有交易记录，先添加一笔支出或收入。
      </Card>
    );
  }

  return (
    <Card className="overflow-hidden p-0">
      <div className="grid grid-cols-[1.4fr_0.8fr_0.8fr_0.8fr_0.5fr] gap-3 border-b border-border/70 px-5 py-4 text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground">
        <span>名称</span>
        <span>分类</span>
        <span>日期</span>
        <span>金额</span>
        <span className="text-right">操作</span>
      </div>
      <div className="divide-y divide-border/70">
        {transactions.map((transaction) => {
          const isExpense = transaction.transactionType === "expense";
          return (
            <div
              key={transaction.id}
              className="grid grid-cols-[1.4fr_0.8fr_0.8fr_0.8fr_0.5fr] gap-3 px-5 py-4 text-sm"
            >
              <div>
                <p className="font-semibold text-foreground">{transaction.title}</p>
                <p className="text-xs text-muted-foreground">
                  {transaction.account}
                </p>
              </div>
              <span className="text-muted-foreground">{transaction.category}</span>
              <span className="text-muted-foreground">
                {format(new Date(transaction.date), "MM-dd HH:mm")}
              </span>
              <span
                className={isExpense ? "font-semibold text-red-500" : "font-semibold text-emerald-600"}
              >
                {isExpense ? "-" : "+"}¥{transaction.amount.toFixed(2)}
              </span>
              <div className="text-right">
                <Button
                  variant="ghost"
                  className="px-2 py-1 text-xs text-muted-foreground"
                  onClick={() => onDelete(transaction.id)}
                >
                  删除
                </Button>
              </div>
            </div>
          );
        })}
      </div>
    </Card>
  );
}
