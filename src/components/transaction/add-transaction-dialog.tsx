import { zodResolver } from "@hookform/resolvers/zod";
import { useState } from "react";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import type { Category } from "@/types/category";
import type { TransactionInput } from "@/types/transaction";

const formSchema = z.object({
  title: z.string().min(1, "请输入交易名称"),
  amount: z.coerce.number().positive("金额必须大于 0"),
  category: z.string().min(1, "请选择分类"),
  account: z.string().min(1, "请输入账户"),
  transactionType: z.enum(["expense", "income"]),
  notes: z.string().optional(),
});

type AddTransactionDialogProps = {
  categories: Category[];
  onSubmit: (input: TransactionInput) => Promise<void>;
  loading: boolean;
};

type FormValues = z.infer<typeof formSchema>;

export function AddTransactionDialog({
  categories,
  onSubmit,
  loading,
}: AddTransactionDialogProps) {
  const [open, setOpen] = useState(false);
  const {
    register,
    handleSubmit,
    reset,
    formState: { errors, isSubmitting },
  } = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: {
      transactionType: "expense",
      account: "现金",
    },
  });

  const submit = handleSubmit(async (values) => {
    await onSubmit({
      ...values,
      notes: values.notes || null,
      date: new Date().toISOString(),
    });
    reset({
      title: "",
      amount: undefined,
      category: "",
      account: "现金",
      transactionType: "expense",
      notes: "",
    });
    setOpen(false);
  });

  return (
    <>
      <Button onClick={() => setOpen(true)}>新增交易</Button>
      {open ? (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/20 p-4 backdrop-blur-sm">
          <Card className="w-full max-w-xl">
            <div className="flex items-start justify-between gap-4">
              <div>
                <h3 className="text-xl font-bold">记录一笔账</h3>
                <p className="mt-1 text-sm text-muted-foreground">
                  先完成最小录入流程，后续再扩展表单能力。
                </p>
              </div>
              <Button variant="ghost" onClick={() => setOpen(false)}>
                关闭
              </Button>
            </div>

            <form className="mt-6 space-y-4" onSubmit={submit}>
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

              <div className="grid gap-4 md:grid-cols-3">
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
                    {categories.map((category) => (
                      <option key={category.id} value={category.name}>
                        {category.name}
                      </option>
                    ))}
                  </Select>
                  {errors.category ? (
                    <span className="text-xs text-red-500">{errors.category.message}</span>
                  ) : null}
                </label>

                <label className="space-y-2 text-sm font-medium">
                  账户
                  <Input placeholder="现金 / 招商银行" {...register("account")} />
                  {errors.account ? (
                    <span className="text-xs text-red-500">{errors.account.message}</span>
                  ) : null}
                </label>
              </div>

              <label className="space-y-2 text-sm font-medium">
                备注
                <Input placeholder="可选备注" {...register("notes")} />
              </label>

              <div className="flex justify-end gap-3">
                <Button type="button" variant="secondary" onClick={() => setOpen(false)}>
                  取消
                </Button>
                <Button type="submit" disabled={loading || isSubmitting}>
                  保存交易
                </Button>
              </div>
            </form>
          </Card>
        </div>
      ) : null}
    </>
  );
}
