import { invoke } from "@tauri-apps/api/core";
import type { AiAnalyzeRequest, AiTransactionSuggestion } from "@/types";

export function getAiStatus() {
  return invoke<string>("get_ai_status");
}

export function analyzeTransactionText(request: AiAnalyzeRequest) {
  return invoke<AiTransactionSuggestion>("analyze_transaction_text", { request });
}
