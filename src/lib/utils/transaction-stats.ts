import { format } from "date-fns";
import type { Transaction } from "@/types";

export function getTransactionMetrics(transactions: Transaction[]) {
  const expenseTotal = transactions
    .filter((item) => item.transactionType === "expense")
    .reduce((sum, item) => sum + item.amount, 0);
  const incomeTotal = transactions
    .filter((item) => item.transactionType === "income")
    .reduce((sum, item) => sum + item.amount, 0);

  const byMonth = Object.entries(
    transactions.reduce<Record<string, { expense: number; income: number }>>(
      (accumulator, item) => {
        const key = format(new Date(item.date), "yyyy-MM");
        accumulator[key] ??= { expense: 0, income: 0 };
        accumulator[key][item.transactionType] += item.amount;
        return accumulator;
      },
      {},
    ),
  )
    .sort(([left], [right]) => right.localeCompare(left))
    .slice(0, 6)
    .map(([month, value]) => ({
      month,
      expense: value.expense,
      income: value.income,
      balance: value.income - value.expense,
    }));

  const topExpenseCategories = groupByCategory(transactions, "expense");
  const topIncomeCategories = groupByCategory(transactions, "income");

  return {
    expenseTotal,
    incomeTotal,
    balance: incomeTotal - expenseTotal,
    transactionCount: transactions.length,
    byMonth,
    topExpenseCategories,
    topIncomeCategories,
  };
}

function groupByCategory(
  transactions: Transaction[],
  type: Transaction["transactionType"],
) {
  return Object.entries(
    transactions
      .filter((item) => item.transactionType === type)
      .reduce<Record<string, number>>((accumulator, item) => {
        accumulator[item.category] = (accumulator[item.category] ?? 0) + item.amount;
        return accumulator;
      }, {}),
  )
    .sort(([, left], [, right]) => right - left)
    .slice(0, 5)
    .map(([category, amount]) => ({ category, amount }));
}
