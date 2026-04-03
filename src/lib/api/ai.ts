import { invoke } from "@tauri-apps/api/core";
import { extractErrorMessage } from "@/lib/error-utils";
import type {
  AiAnalyzeRequest,
  AiImageAnalyzeRequest,
  AiTransactionSuggestion,
} from "@/types";

export function getAiStatus() {
  return invoke<string>("get_ai_status");
}

export async function analyzeTransactionText(request: AiAnalyzeRequest) {
  try {
    return await invoke<AiTransactionSuggestion>("analyze_transaction_text", { request });
  } catch (error) {
    throw new Error(extractErrorMessage(error, "AI 识别失败"));
  }
}

export async function analyzeTransactionImage(request: AiImageAnalyzeRequest) {
  try {
    return await invoke<AiTransactionSuggestion>("analyze_transaction_image", { request });
  } catch (error) {
    throw new Error(extractErrorMessage(error, "AI 识别失败"));
  }
}
