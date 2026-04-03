import { Card } from "@/components/ui/card";

type CategoryBreakdownItem = {
  category: string;
  amount: number;
};

type CategoryBreakdownProps = {
  title: string;
  emptyText: string;
  items: CategoryBreakdownItem[];
  toneClassName: string;
};

export function CategoryBreakdown({
  title,
  emptyText,
  items,
  toneClassName,
}: CategoryBreakdownProps) {
  const maxAmount = items[0]?.amount ?? 0;

  return (
    <Card>
      <h2 className="text-lg font-bold">{title}</h2>
      {items.length === 0 ? (
        <p className="mt-4 text-sm text-muted-foreground">{emptyText}</p>
      ) : (
        <div className="mt-5 space-y-4">
          {items.map((item) => {
            const width = maxAmount > 0 ? (item.amount / maxAmount) * 100 : 0;
            return (
              <div key={item.category}>
                <div className="mb-2 flex items-center justify-between text-sm">
                  <span className="font-medium">{item.category}</span>
                  <span className={toneClassName}>¥{item.amount.toFixed(2)}</span>
                </div>
                <div className="h-2 rounded-full bg-secondary">
                  <div
                    className={`h-2 rounded-full ${toneClassName.replace("text-", "bg-")}`}
                    style={{ width: `${Math.max(width, 10)}%` }}
                  />
                </div>
              </div>
            );
          })}
        </div>
      )}
    </Card>
  );
}
