import { invoke } from "@tauri-apps/api/core";
import type {
  AiAnalyzeRequest,
  AiImageAnalyzeRequest,
  AiTransactionSuggestion,
} from "@/types";

export function getAiStatus() {
  return invoke<string>("get_ai_status");
}

export function analyzeTransactionText(request: AiAnalyzeRequest) {
  return invoke<AiTransactionSuggestion>("analyze_transaction_text", { request });
}

export function analyzeTransactionImage(request: AiImageAnalyzeRequest) {
  return invoke<AiTransactionSuggestion>("analyze_transaction_image", { request });
}
