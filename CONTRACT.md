# Contract: chat-buddy IPC & Shared Types

## Commands (React → Rust)

| Command | Payload | Returns |
|---------|---------|---------|
| `start_capture` | `{ sources: ('mic' \| 'system')[] }` | `void` |
| `stop_capture` | — | `void` |
| `send_to_llm` | `{ messages: Message[] }` | `void` |
| `abort_llm` | — | `void` |
| `list_audio_devices` | — | `Device[]` |
| `set_config` | `{ config: Config }` | `void` |

## Events (Rust → React)

| Event | Payload |
|-------|---------|
| `vad_status` | `'idle' \| 'listening' \| 'processing'` |
| `transcript` | `{ text: string, source: 'mic' \| 'system', segmentId: string }` |
| `llm_start` | `{ segmentId: string }` |
| `llm_token` | `string` |
| `llm_end` | `{ segmentId: string, fullText: string }` |
| `error` | `{ message: string, source: string }` |

## Shared Types

```typescript
// TypeScript (frontend)
interface Message {
  role: 'system' | 'user' | 'assistant' | 'meeting';
  content: string;
}

interface Device {
  name: string;
  id: string;
  is_input: boolean;
  is_loopback: boolean;
}

interface Config {
  llm_url: string;
  llm_model: string;
  max_context_messages: number;
  system_prompt: string;
  vad_positive_threshold: number;
  vad_negative_threshold: number;
  vad_silence_ms: number;
  hotkey_toggle_window: string;
  hotkey_toggle_listening: string;
  hotkey_panic: string;
  always_on_top: boolean;
  hide_from_taskbar: boolean;
}
```

```rust
// Rust (backend) — serde-serializable equivalents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message { pub role: String, pub content: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device { pub name: String, pub id: String, pub is_input: bool, pub is_loopback: bool }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig { /* same fields as Config above */ }
```

## File Boundaries

| Agent | Creates/Modifies |
|-------|-----------------|
| **Agent A (Pi — frontend)** | `src/App.tsx`, `src/main.tsx`, `src/index.css`, `src/components/*`, `src/store/*`, `src/hooks/*`, `index.html`, `package.json`, `vite.config.ts`, `tsconfig.json`, `tailwind.config.ts`, `postcss.config.js` |
| **Agent B (Claude Code — backend)** | `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/state.rs`, `src-tauri/src/audio/*`, `src-tauri/src/stt/*`, `src-tauri/src/llm/*`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/build.rs`, `src-tauri/icons/*` |

## Config File Schema

`~/.config/chat-buddy/config.toml`:
```toml
[llm]
url = "http://192.168.110.81:20128"
model = "ocg/deepseek-v4"
max_context_messages = 10
system_prompt = "You are a helpful assistant listening in on a meeting. Keep answers concise."

[audio]
mic_device = "default"
loopback_device = "default"
capture_mic = true
capture_system = true

[vad]
positive_threshold = 0.8
negative_threshold = 0.35
silence_ms = 1000

[hotkeys]
toggle_window = "Ctrl+Shift+Space"
toggle_listening = "Ctrl+Shift+L"
panic = "Ctrl+Shift+Backspace"

[ui]
always_on_top = false
hide_from_taskbar = true
```

## Milestone Scope

**M1 (this PR):** Tauri skeleton + static chat UI + 9router streaming via text input. No audio capture yet.
- Frontend: ChatWindow, MessageBubble, VAD indicator (static), source selector (UI only)
- Backend: Tauri commands (send_to_llm, abort_llm, start_capture, stop_capture), 9router SSE streaming, tray icon, global hotkeys
- IPC: All commands + events wired
