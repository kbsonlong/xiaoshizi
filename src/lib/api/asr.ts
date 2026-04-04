import { invoke } from "@tauri-apps/api/core";

export function asrStartListening(modelDir?: string) {
  return invoke<void>("asr_start_listening", {
    model_dir: modelDir ?? null,
  });
}

export function asrStopListening() {
  return invoke<void>("asr_stop_listening");
}

