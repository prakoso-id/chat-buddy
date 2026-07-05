// CONTRACT.md §3 — shared types. Frontend-local copy.

export type MessageRole = "user" | "assistant" | "system";
export type AudioSource = "mic" | "system" | "both";
export type VADStatus = "idle" | "listening" | "processing";
export type LlmEndReason = "done" | "error" | "aborted";

export interface Message {
  id: string;
  role: MessageRole;
  content: string;
  timestamp: number; // Unix millis
  source?: AudioSource;
}

export interface LlmConfig {
  endpoint: string;
  model: string;
  system_prompt: string;
  temperature: number;
  max_tokens: number;
}

export interface AudioConfig {
  source: AudioSource;
  device_id: string | null;
  sample_rate: number;
  vad_threshold: number;
  silence_timeout_ms: number;
}

export interface HotkeyConfig {
  toggle_mic: string;
  push_to_talk: string;
  toggle_window: string;
}

export interface UiConfig {
  always_on_top: boolean;
  opacity: number;
  theme: string;
}

export interface AppConfig {
  llm: LlmConfig;
  audio: AudioConfig;
  hotkey: HotkeyConfig;
  ui: UiConfig;
}

export interface AudioDeviceInfo {
  id: string;
  name: string;
  is_default: boolean;
  channels: number;
  sample_rates: number[];
}

export interface TranscriptPayload {
  text: string;
  is_final: boolean;
}

export interface LlmTokenPayload {
  token: string;
}

export interface LlmEndPayload {
  reason: LlmEndReason;
  full_text: string;
  error?: string;
}

export interface VadStatusPayload {
  status: VADStatus;
}

export interface ErrorPayload {
  message: string;
  source: string;
  code: number;
  recoverable: boolean;
}