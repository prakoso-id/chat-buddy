import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, AudioDeviceInfo } from "../lib/types";

// CONTRACT.md §1 — typed invoke wrappers.

export const startCapture = (): Promise<void> => invoke("start_capture");
export const stopCapture = (): Promise<void> => invoke("stop_capture");
export const sendToLlm = (text: string): Promise<void> =>
  invoke("send_to_llm", { text });
export const abortLlm = (): Promise<void> => invoke("abort_llm");
export const listAudioDevices = (): Promise<AudioDeviceInfo[]> =>
  invoke("list_audio_devices");
export const setConfig = (config: AppConfig): Promise<void> =>
  invoke("set_config", { config });
export const getConfig = (): Promise<AppConfig> => invoke("get_config");
export const getVersion = (): Promise<string> => invoke("get_version");