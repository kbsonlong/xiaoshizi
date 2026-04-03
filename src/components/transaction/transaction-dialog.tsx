import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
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
  draftValues?: Partial<TransactionInput>;
  draftVersion?: number;
  onSubmit: (input: TransactionInput) => Promise<void>;
  defaultAccount?: string;
  accountOptions?: string[];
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
  draftValues,
  draftVersion,
  onSubmit,
  defaultAccount,
  accountOptions,
  openSignal,
}: TransactionDialogProps) {
  const [open, setOpen] = useState(false);
  const lastOpenSignalRef = useRef<number | undefined>(undefined);

  useEffect(() => {
    if (
      typeof openSignal === "number" &&
      openSignal > 0 &&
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
      {open && typeof document !== "undefined"
        ? createPortal(
            <div className="fixed inset-0 z-[100] flex items-center justify-center bg-black/20 p-4 backdrop-blur-sm">
              <Card className="max-h-[90vh] w-full max-w-2xl overflow-y-auto">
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
                    accountOptions={accountOptions}
                    categories={categories}
                    defaultAccount={defaultAccount}
                    draftValues={draftValues}
                    draftVersion={draftVersion}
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
            </div>,
            document.body,
          )
        : null}
    </>
  );
}
