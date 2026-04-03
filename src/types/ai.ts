export type AiAnalyzeRequest = {
  text: string;
};

export type AiImageAnalyzeRequest = {
  fileName: string;
  mediaType: string;
  base64Data: string;
};

export type AiTransactionSuggestion = {
  title: string;
  amount: number | null;
  category: string | null;
  account: string | null;
  transactionType: "expense" | "income";
  notes: string | null;
  confidence: number;
  provider: string;
  model: string;
  usedFallback: boolean;
  fallbackReason: string | null;
  sourceText: string | null;
};
