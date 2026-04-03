export type TransactionType = "expense" | "income";

export type Transaction = {
  id: number;
  title: string;
  amount: number;
  date: string;
  category: string;
  account: string;
  transactionType: TransactionType;
  notes: string | null;
  synced: boolean;
  createdAt: string;
};

export type TransactionInput = {
  title: string;
  amount: number;
  date: string;
  category: string;
  account: string;
  transactionType: TransactionType;
  notes: string | null;
};
