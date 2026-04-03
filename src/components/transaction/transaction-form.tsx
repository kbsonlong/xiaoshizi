import { zodResolver } from "@hookform/resolvers/zod";
import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import type { Category, Transaction, TransactionInput } from "@/types";

const formSchema = z.object({
  title: z.string().min(1, "请输入交易名称"),
  amount: z.coerce.number().positive("金额必须大于 0"),
  category: z.string().min(1, "请选择分类"),
  account: z.string().min(1, "请输入账户"),
  transactionType: z.enum(["expense", "income"]),
  notes: z.string().optional(),
  date: z.string().min(1, "请选择日期"),
});

type FormValues = z.infer<typeof formSchema>;

type TransactionFormProps = {
  accountOptions?: string[];
  categories: Category[];
  loading: boolean;
  initialTransaction?: Transaction;
  draftValues?: Partial<TransactionInput>;
  draftVersion?: number;
  submitLabel: string;
  onSubmit: (input: TransactionInput) => Promise<void>;
  onCancel?: () => void;
  defaultAccount?: string;
};

function toDateInputValue(value?: string) {
  const date = value ? new Date(value) : new Date();
  const offset = date.getTimezoneOffset() * 60_000;
  return new Date(date.getTime() - offset).toISOString().slice(0, 16);
}

export function TransactionForm({
  accountOptions = ["现金", "银行卡", "微信", "支付宝"],
  categories,
  loading,
  initialTransaction,
  draftValues,
  draftVersion,
  submitLabel,
  onSubmit,
  onCancel,
  defaultAccount,
}: TransactionFormProps) {
  const {
    register,
    handleSubmit,
    watch,
    reset,
    formState: { errors, isSubmitting },
  } = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: getDefaultValues(initialTransaction, defaultAccount),
  });

  useEffect(() => {
    reset(getDefaultValues(initialTransaction, defaultAccount));
  }, [defaultAccount, initialTransaction, reset]);

  useEffect(() => {
    if (initialTransaction || !draftValues) {
      return;
    }

    reset(getDefaultValues(undefined, defaultAccount, draftValues));
  }, [defaultAccount, draftValues, draftVersion, initialTransaction, reset]);

  const transactionType = watch("transactionType");
  const visibleCategories = categories.filter(
    (category) => category.kind === transactionType,
  );

  const submit = handleSubmit(async (values) => {
    await onSubmit({
      title: values.title,
      amount: values.amount,
      category: values.category,
      account: values.account,
      transactionType: values.transactionType,
      notes: values.notes || null,
      date: new Date(values.date).toISOString(),
    });
  });

  return (
    <form className="space-y-4" onSubmit={submit}>
      <div className="grid gap-4 md:grid-cols-2">
        <label className="space-y-2 text-sm font-medium">
          交易名称
          <Input placeholder="午餐 / 工资 / 打车" {...register("title")} />
          {errors.title ? (
            <span className="text-xs text-red-500">{errors.title.message}</span>
          ) : null}
        </label>

        <label className="space-y-2 text-sm font-medium">
          金额
          <Input
            step="0.01"
            type="number"
            placeholder="0.00"
            {...register("amount")}
          />
          {errors.amount ? (
            <span className="text-xs text-red-500">{errors.amount.message}</span>
          ) : null}
        </label>
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        <label className="space-y-2 text-sm font-medium">
          日期时间
          <Input type="datetime-local" {...register("date")} />
          {errors.date ? (
            <span className="text-xs text-red-500">{errors.date.message}</span>
          ) : null}
        </label>

        <label className="space-y-2 text-sm font-medium">
          账户
          <Select {...register("account")}>
            {accountOptions.map((account) => (
              <option key={account} value={account}>
                {account}
              </option>
            ))}
          </Select>
          {errors.account ? (
            <span className="text-xs text-red-500">{errors.account.message}</span>
          ) : null}
        </label>
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        <label className="space-y-2 text-sm font-medium">
          类型
          <Select {...register("transactionType")}>
            <option value="expense">支出</option>
            <option value="income">收入</option>
          </Select>
        </label>

        <label className="space-y-2 text-sm font-medium">
          分类
          <Select {...register("category")}>
            <option value="">请选择</option>
            {visibleCategories.map((category) => (
              <option key={category.id} value={category.name}>
                {category.name}
              </option>
            ))}
          </Select>
          {errors.category ? (
            <span className="text-xs text-red-500">{errors.category.message}</span>
          ) : null}
        </label>
      </div>

      <label className="space-y-2 text-sm font-medium">
        备注
        <textarea
          className="min-h-32 w-full rounded-2xl border border-border/70 bg-white/90 px-4 py-3 text-sm text-foreground outline-none transition focus:border-primary/60 focus:ring-2 focus:ring-primary/10"
          placeholder="可选备注"
          {...register("notes")}
        />
      </label>

      <div className="flex flex-col gap-3 border-t border-border/70 pt-4 md:flex-row md:items-center md:justify-between">
        <p className="text-xs text-muted-foreground">
          在任意输入框中按 Enter 可直接提交，按钮也会始终可见。
        </p>
        {onCancel ? (
          <div className="flex justify-end gap-3 md:ml-auto">
            <Button type="button" variant="secondary" onClick={onCancel}>
              取消
            </Button>
            <Button type="submit" disabled={loading || isSubmitting}>
              {submitLabel}
            </Button>
          </div>
        ) : (
          <div className="flex justify-end md:ml-auto">
            <Button type="submit" disabled={loading || isSubmitting}>
              {submitLabel}
            </Button>
          </div>
        )}
      </div>
    </form>
  );
}

function getDefaultValues(
  transaction?: Transaction,
  defaultAccount = "现金",
  draftValues?: Partial<TransactionInput>,
): FormValues {
  return {
    title: transaction?.title ?? draftValues?.title ?? "",
    amount: transaction?.amount ?? draftValues?.amount ?? 0,
    category: transaction?.category ?? draftValues?.category ?? "",
    account: transaction?.account ?? draftValues?.account ?? defaultAccount,
    transactionType:
      transaction?.transactionType ?? draftValues?.transactionType ?? "expense",
    notes: transaction?.notes ?? draftValues?.notes ?? "",
    date: toDateInputValue(transaction?.date ?? draftValues?.date),
  };
}
