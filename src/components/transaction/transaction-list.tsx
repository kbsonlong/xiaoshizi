import type { ReactNode } from "react";
import { format } from "date-fns";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import type { Transaction } from "@/types/transaction";

type SortField = "title" | "category" | "date" | "amount";
type SortDirection = "asc" | "desc";

type TransactionListProps = {
  transactions: Transaction[];
  onDelete: (id: number) => Promise<void>;
  onEdit?: (transaction: Transaction) => ReactNode;
  compact?: boolean;
  sortField?: SortField;
  sortDirection?: SortDirection;
  onSort?: (field: SortField) => void;
};

export function TransactionList({
  transactions,
  onDelete,
  onEdit,
  compact = false,
  sortField,
  sortDirection,
  onSort,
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
      <div
        className={`grid gap-3 border-b border-border/70 px-5 py-4 text-xs font-semibold uppercase tracking-[0.2em] text-muted-foreground ${
          compact
            ? "grid-cols-[1.2fr_0.8fr_0.8fr_0.8fr]"
            : "grid-cols-[1.4fr_0.8fr_0.8fr_0.8fr_0.8fr]"
        }`}
      >
        <SortHeader
          active={sortField === "title"}
          compact={compact}
          direction={sortDirection}
          field="title"
          label="名称"
          onSort={onSort}
        />
        <SortHeader
          active={sortField === "category"}
          compact={compact}
          direction={sortDirection}
          field="category"
          label="分类"
          onSort={onSort}
        />
        <SortHeader
          active={sortField === "date"}
          compact={compact}
          direction={sortDirection}
          field="date"
          label="日期"
          onSort={onSort}
        />
        <SortHeader
          active={sortField === "amount"}
          compact={compact}
          direction={sortDirection}
          field="amount"
          label="金额"
          onSort={onSort}
        />
        {compact ? null : <span className="text-right">操作</span>}
      </div>
      <div className="divide-y divide-border/70">
        {transactions.map((transaction) => {
          const isExpense = transaction.transactionType === "expense";
          return (
            <div
              key={transaction.id}
              className={`grid gap-3 px-5 py-4 text-sm ${
                compact
                  ? "grid-cols-[1.2fr_0.8fr_0.8fr_0.8fr]"
                  : "grid-cols-[1.4fr_0.8fr_0.8fr_0.8fr_0.8fr]"
              }`}
            >
              <div>
                <p className="font-semibold text-foreground">{transaction.title}</p>
                <p className="text-xs text-muted-foreground">
                  {transaction.account}
                </p>
              </div>
              <span className="text-muted-foreground">{transaction.category}</span>
              <span className="text-muted-foreground">
                {format(new Date(transaction.date), "yyyy-MM-dd HH:mm")}
              </span>
              <span
                className={isExpense ? "font-semibold text-red-500" : "font-semibold text-emerald-600"}
              >
                {isExpense ? "-" : "+"}¥{transaction.amount.toFixed(2)}
              </span>
              {compact ? null : (
                <div className="flex justify-end gap-1">
                  {onEdit ? onEdit(transaction) : null}
                  <Button
                    variant="ghost"
                    className="px-2 py-1 text-xs text-muted-foreground"
                    onClick={() => onDelete(transaction.id)}
                  >
                    删除
                  </Button>
                </div>
              )}
            </div>
          );
        })}
      </div>
    </Card>
  );
}

function SortHeader({
  active,
  compact,
  direction,
  field,
  label,
  onSort,
}: {
  active: boolean;
  compact: boolean;
  direction?: SortDirection;
  field: SortField;
  label: string;
  onSort?: (field: SortField) => void;
}) {
  if (compact || !onSort) {
    return <span>{label}</span>;
  }

  return (
    <button
      className={`flex items-center gap-1 text-left text-xs font-semibold uppercase tracking-[0.2em] ${
        active ? "text-foreground" : "text-muted-foreground"
      }`}
      onClick={() => onSort(field)}
      type="button"
    >
      <span>{label}</span>
      <span>{active ? (direction === "asc" ? "↑" : "↓") : "↕"}</span>
    </button>
  );
}
