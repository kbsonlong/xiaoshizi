import { useEffect, useState } from "react";
import { TransactionDialog } from "@/components/transaction/transaction-dialog";
import {
  TransactionFilters,
  type TransactionFiltersValue,
} from "@/components/transaction/transaction-filters";
import { TransactionList } from "@/components/transaction/transaction-list";
import { Card } from "@/components/ui/card";
import { Select } from "@/components/ui/select";
import { useSettingsStore } from "@/lib/store/settings-store";
import { useTransactionStore } from "@/lib/store/transaction-store";

type SortField = "date" | "amount" | "title" | "category";
type SortDirection = "asc" | "desc";

const PAGE_SIZE_OPTIONS = [10, 20, 50];

export function TransactionPage() {
  const {
    transactions,
    categories,
    loading,
    fetchBootstrap,
    addTransaction,
    deleteTransaction,
    updateTransaction,
  } = useTransactionStore();
  const { fetchSettings, localPreferences } = useSettingsStore();
  const [filters, setFilters] = useState<TransactionFiltersValue>({
    query: "",
    type: "all",
    category: "all",
  });
  const [sortField, setSortField] = useState<SortField>("date");
  const [sortDirection, setSortDirection] = useState<SortDirection>("desc");
  const [pageSize, setPageSize] = useState<number>(10);
  const [page, setPage] = useState<number>(1);
  const [addDialogOpenSignal, setAddDialogOpenSignal] = useState<number>(0);

  useEffect(() => {
    void fetchBootstrap();
    void fetchSettings();
  }, [fetchBootstrap, fetchSettings]);

  useEffect(() => {
    setPageSize(localPreferences.defaultPageSize);
  }, [localPreferences.defaultPageSize]);

  useEffect(() => {
    if (localPreferences.autoOpenAddDialog) {
      setAddDialogOpenSignal((value) => value + 1);
    }
  }, [localPreferences.autoOpenAddDialog]);

  const filteredTransactions = transactions.filter((transaction) => {
    const query = filters.query.trim().toLowerCase();
    const matchesQuery =
      query.length === 0 ||
      transaction.title.toLowerCase().includes(query) ||
      transaction.account.toLowerCase().includes(query) ||
      (transaction.notes ?? "").toLowerCase().includes(query);
    const matchesType =
      filters.type === "all" || transaction.transactionType === filters.type;
    const matchesCategory =
      filters.category === "all" || transaction.category === filters.category;

    return matchesQuery && matchesType && matchesCategory;
  });

  const sortedTransactions = [...filteredTransactions].sort((left, right) => {
    const multiplier = sortDirection === "asc" ? 1 : -1;
    switch (sortField) {
      case "category":
        return left.category.localeCompare(right.category, "zh-CN") * multiplier;
      case "amount":
        return (left.amount - right.amount) * multiplier;
      case "title":
        return left.title.localeCompare(right.title, "zh-CN") * multiplier;
      case "date":
      default:
        return (
          (new Date(left.date).getTime() - new Date(right.date).getTime()) *
          multiplier
        );
    }
  });

  const totalPages = Math.max(1, Math.ceil(sortedTransactions.length / pageSize));
  const currentPage = Math.min(page, totalPages);
  const startIndex = (currentPage - 1) * pageSize;
  const pagedTransactions = sortedTransactions.slice(
    startIndex,
    startIndex + pageSize,
  );

  useEffect(() => {
    setPage(1);
  }, [filters, sortField, sortDirection, pageSize]);

  return (
    <div className="space-y-6">
      <Card>
        <div className="flex flex-col gap-3 lg:flex-row lg:items-end lg:justify-between">
          <div>
            <h1 className="text-2xl font-bold">交易记录</h1>
            <p className="mt-3 text-sm text-muted-foreground">
              现在已经支持新增、搜索、筛选、排序、分页和直接编辑已有交易。
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <div className="text-sm text-muted-foreground">
              共 {filteredTransactions.length} / {transactions.length} 条
            </div>
            <TransactionDialog
              categories={categories}
              defaultAccount={localPreferences.defaultAccount}
              description="在这里快速录入新交易。按 Enter 可以直接保存。"
              loading={loading}
              openSignal={addDialogOpenSignal}
              submitLabel="保存交易"
              title="新增交易"
              triggerLabel="新增交易"
              onSubmit={addTransaction}
            />
          </div>
        </div>
        <div className="mt-5">
          <TransactionFilters
            categories={categories}
            value={filters}
            onChange={setFilters}
          />
        </div>
        <div className="mt-4 grid gap-3 md:grid-cols-[1fr_auto]">
          <p className="text-sm text-muted-foreground">
            直接点击表头的名称、分类、日期、金额即可切换排序方向。
          </p>
          <Select
            value={String(pageSize)}
            onChange={(event) => setPageSize(Number(event.currentTarget.value))}
          >
            {PAGE_SIZE_OPTIONS.map((size) => (
              <option key={size} value={size}>
                每页 {size} 条
              </option>
            ))}
          </Select>
        </div>
      </Card>

      <TransactionList
        transactions={pagedTransactions}
        onDelete={deleteTransaction}
        onSort={(field) => {
          if (sortField === field) {
            setSortDirection((value) => (value === "asc" ? "desc" : "asc"));
            return;
          }
          setSortField(field);
          setSortDirection(field === "title" || field === "category" ? "asc" : "desc");
        }}
        onEdit={(transaction) => (
          <TransactionDialog
            categories={categories}
            description="更新名称、金额、分类、账户和时间。"
            initialTransaction={transaction}
            loading={loading}
            submitLabel="保存修改"
            title="编辑交易"
            triggerLabel="编辑"
            triggerVariant="ghost"
            onSubmit={(input) => updateTransaction(transaction.id, input)}
          />
        )}
        sortDirection={sortDirection}
        sortField={sortField}
      />

      <Card>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <p className="text-sm text-muted-foreground">
            第 {currentPage} / {totalPages} 页，当前显示第{" "}
            {pagedTransactions.length === 0 ? 0 : startIndex + 1} -{" "}
            {startIndex + pagedTransactions.length} 条
          </p>
          <div className="flex gap-3">
            <button
              className="rounded-lg border border-border bg-white px-4 py-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
              disabled={currentPage <= 1}
              onClick={() => setPage((value) => Math.max(1, value - 1))}
              type="button"
            >
              上一页
            </button>
            <button
              className="rounded-lg border border-border bg-white px-4 py-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
              disabled={currentPage >= totalPages}
              onClick={() => setPage((value) => Math.min(totalPages, value + 1))}
              type="button"
            >
              下一页
            </button>
          </div>
        </div>
      </Card>
    </div>
  );
}
