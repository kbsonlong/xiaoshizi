import { invoke } from "@tauri-apps/api/core";
import type { Category, Transaction, TransactionInput } from "@/types";

export function getAllTransactions() {
  return invoke<Transaction[]>("get_all_transactions");
}

export function createTransaction(input: TransactionInput) {
  return invoke<Transaction>("create_transaction", { input });
}

export function updateTransaction(id: number, input: TransactionInput) {
  return invoke<Transaction>("update_transaction", { id, input });
}

export function deleteTransactionById(id: number) {
  return invoke<void>("delete_transaction", { id });
}

export function getCategories() {
  return invoke<Category[]>("get_categories");
}
