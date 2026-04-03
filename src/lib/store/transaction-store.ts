import { create } from "zustand";
import { extractErrorMessage } from "@/lib/error-utils";
import {
  createTransaction,
  deleteTransactionById,
  getAllTransactions,
  getCategories,
  updateTransaction,
} from "@/lib/api/transactions";
import type { Category, Transaction, TransactionInput } from "@/types";

type TransactionStore = {
  transactions: Transaction[];
  categories: Category[];
  loading: boolean;
  error: string | null;
  fetchBootstrap: () => Promise<void>;
  addTransaction: (input: TransactionInput) => Promise<void>;
  updateTransaction: (id: number, input: TransactionInput) => Promise<void>;
  deleteTransaction: (id: number) => Promise<void>;
};

export const useTransactionStore = create<TransactionStore>((set) => ({
  transactions: [],
  categories: [],
  loading: false,
  error: null,

  fetchBootstrap: async () => {
    set({ loading: true, error: null });
    try {
      const [transactions, categories] = await Promise.all([
        getAllTransactions(),
        getCategories(),
      ]);
      set({ transactions, categories, loading: false });
    } catch (error) {
      set({
        loading: false,
        error: extractErrorMessage(error, "初始化数据失败"),
      });
    }
  },

  addTransaction: async (input) => {
    set({ loading: true, error: null });
    try {
      const transaction = await createTransaction(input);
      set((state) => ({
        transactions: [transaction, ...state.transactions],
        loading: false,
      }));
    } catch (error) {
      set({
        loading: false,
        error: extractErrorMessage(error, "创建交易失败"),
      });
    }
  },

  updateTransaction: async (id, input) => {
    set({ loading: true, error: null });
    try {
      const transaction = await updateTransaction(id, input);
      set((state) => ({
        transactions: state.transactions.map((item) =>
          item.id === id ? transaction : item,
        ),
        loading: false,
      }));
    } catch (error) {
      set({
        loading: false,
        error: extractErrorMessage(error, "更新交易失败"),
      });
    }
  },

  deleteTransaction: async (id) => {
    set({ loading: true, error: null });
    try {
      await deleteTransactionById(id);
      set((state) => ({
        transactions: state.transactions.filter((item) => item.id !== id),
        loading: false,
      }));
    } catch (error) {
      set({
        loading: false,
        error: extractErrorMessage(error, "删除交易失败"),
      });
    }
  },
}));
