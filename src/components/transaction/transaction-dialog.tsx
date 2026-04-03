import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { TransactionForm } from "@/components/transaction/transaction-form";
import type { Category, Transaction, TransactionInput } from "@/types";

type TransactionDialogProps = {
  categories: Category[];
  loading: boolean;
  title: string;
  description: string;
  submitLabel: string;
  triggerLabel: string;
  triggerVariant?: "primary" | "secondary" | "ghost";
  initialTransaction?: Transaction;
  onSubmit: (input: TransactionInput) => Promise<void>;
  defaultAccount?: string;
  openSignal?: number;
};

export function TransactionDialog({
  categories,
  loading,
  title,
  description,
  submitLabel,
  triggerLabel,
  triggerVariant = "primary",
  initialTransaction,
  onSubmit,
  defaultAccount,
  openSignal,
}: TransactionDialogProps) {
  const [open, setOpen] = useState(false);
  const lastOpenSignalRef = useRef<number | undefined>(undefined);

  useEffect(() => {
    if (
      typeof openSignal === "number" &&
      openSignal !== lastOpenSignalRef.current
    ) {
      lastOpenSignalRef.current = openSignal;
      setOpen(true);
    }
  }, [openSignal]);

  return (
    <>
      <Button variant={triggerVariant} onClick={() => setOpen(true)}>
        {triggerLabel}
      </Button>
      {open ? (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/20 p-4 backdrop-blur-sm">
          <Card className="w-full max-w-2xl">
            <div className="flex items-start justify-between gap-4">
              <div>
                <h3 className="text-xl font-bold">{title}</h3>
                <p className="mt-1 text-sm text-muted-foreground">{description}</p>
                <p className="mt-2 text-xs font-medium uppercase tracking-[0.2em] text-primary">
                  桌面端快速录入
                </p>
              </div>
              <Button variant="ghost" onClick={() => setOpen(false)}>
                关闭
              </Button>
            </div>

            <div className="mt-6">
              <TransactionForm
                categories={categories}
                defaultAccount={defaultAccount}
                initialTransaction={initialTransaction}
                loading={loading}
                submitLabel={submitLabel}
                onCancel={() => setOpen(false)}
                onSubmit={async (input) => {
                  await onSubmit(input);
                  setOpen(false);
                }}
              />
            </div>
          </Card>
        </div>
      ) : null}
    </>
  );
}
