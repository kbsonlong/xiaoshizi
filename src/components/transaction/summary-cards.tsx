import { Card } from "@/components/ui/card";
import { getTransactionMetrics } from "@/lib/utils/transaction-stats";
import type { Transaction } from "@/types/transaction";

type SummaryCardsProps = {
  transactions: Transaction[];
};

export function SummaryCards({ transactions }: SummaryCardsProps) {
  const { expenseTotal, incomeTotal, balance } = getTransactionMetrics(transactions);

  const cards = [
    { label: "总支出", value: expenseTotal, tone: "text-red-500" },
    { label: "总收入", value: incomeTotal, tone: "text-emerald-600" },
    { label: "结余", value: balance, tone: "text-foreground" },
  ];

  return (
    <div className="grid gap-4 md:grid-cols-3">
      {cards.map((card) => (
        <Card key={card.label}>
          <p className="text-sm text-muted-foreground">{card.label}</p>
          <p className={`mt-3 text-3xl font-bold ${card.tone}`}>
            ¥{card.value.toFixed(2)}
          </p>
        </Card>
      ))}
    </div>
  );
}
