# Chat-Buddy IPC Contract

> Tauri 2 desktop app — voice-to-chat AI co-pilot for meetings.
> M1 scope: scaffold, IPC, tray, hotkey, 9router SSE streaming. No audio capture deps.

---

## 1. Tauri Commands (`invoke`)

### `start_capture`
Begin audio capture from selected source(s).

```rust
// Rust — src-tauri/src/commands.rs
#[tauri::command]
async fn start_capture(app: tauri::AppHandle) -> Result<(), String>;
```

```typescript
// TypeScript — src/lib/commands.ts
export async function startCapture(): Promise<void>;
```

**Errors:** `"ALREADY_CAPTURING"` if capture already running. `"NO_DEVICE"` if no audio device available.

---

### `stop_capture`
Stop audio capture.

```rust
#[tauri::command]
async fn stop_capture(app: tauri::AppHandle) -> Result<(), String>;
```

```typescript
export async function stopCapture(): Promise<void>;
```

**Errors:** `"NOT_CAPTURING"` if no active capture.

---

### `send_to_llm`
Send text to 9router SSE endpoint. Returns nothing — results stream via `llm_token` / `llm_end` events.

```rust
#[tauri::command]
async fn send_to_llm(app: tauri::AppHandle, text: String) -> Result<(), String>;
```

```typescript
export async function sendToLlm(text: string): Promise<void>;
```

**Errors:** `"LLM_BUSY"` if a stream is already in-flight. `"CONFIG_MISSING"` if endpoint/model not configured.

---

### `abort_llm`
Abort in-flight 9router SSE stream.

```rust
#[tauri::command]
async fn abort_llm(app: tauri::AppHandle) -> Result<(), String>;
```

```typescript
export async function abortLlm(): Promise<void>;
```

**Errors:** `"NO_ACTIVE_STREAM"` if nothing to abort.

---

### `list_audio_devices`
List available audio input devices.

```rust
#[tauri::command]
async fn list_audio_devices() -> Result<Vec<AudioDeviceInfo>, String>;
```

```typescript
export async function listAudioDevices(): Promise<AudioDeviceInfo[]>;
```

**Returns:**
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub id: String,          // device host ID
    pub name: String,        // human-readable name
    pub is_default: bool,    // system default input
    pub channels: u16,       // input channel count
    pub sample_rates: Vec<u32>, // supported sample rates
}
```

```typescript
interface AudioDeviceInfo {
  id: string;
  name: string;
  is_default: boolean;
  channels: number;
  sample_rates: number[];
}
```

---

### `set_config`
Update app config at runtime. Persisted to TOML config file.

```rust
#[tauri::command]
async fn set_config(app: tauri::AppHandle, config: AppConfig) -> Result<(), String>;
```

```typescript
export async function setConfig(config: AppConfig): Promise<void>;
```

**Errors:** `"INVALID_CONFIG"` with validation details.

---

### `get_config`
Read current app config.

```rust
#[tauri::command]
async fn get_config(app: tauri::AppHandle) -> Result<AppConfig, String>;
```

```typescript
export async function getConfig(): Promise<AppConfig>;
```

---

### `get_version`
Get app version from Cargo.toml.

```rust
#[tauri::command]
fn get_version() -> String;
```

```typescript
export function getVersion(): string;
```

---

## 2. Tauri Events (`listen`)

### `transcript`
Fired when speech-to-text produces a transcript chunk.

```rust
// Rust emit
app.emit("transcript", TranscriptPayload { text: "...", is_final: true })
    .expect("failed to emit transcript");
```

```typescript
// TypeScript listen
import { listen } from "@tauri-apps/api/event";

interface TranscriptPayload {
  text: string;
  is_final: boolean;  // true = finalised utterance, false = interim
}

const unlisten = await listen<TranscriptPayload>("transcript", (event) => {
  console.log(event.payload.text, event.payload.is_final);
});
```

---

### `llm_token`
Fired for each token received from 9router SSE stream.

```rust
app.emit("llm_token", LlmTokenPayload { token: "..." })
    .expect("failed to emit llm_token");
```

```typescript
interface LlmTokenPayload {
  token: string;
}

const unlisten = await listen<LlmTokenPayload>("llm_token", (event) => {
  // append token to output buffer
});
```

---

### `llm_end`
Fired when 9router SSE stream completes (success, error, or abort).

```rust
app.emit("llm_end", LlmEndPayload { reason: LlmEndReason::Done })
    .expect("failed to emit llm_end");
```

```typescript
type LlmEndReason = "done" | "error" | "aborted";

interface LlmEndPayload {
  reason: LlmEndReason;
  full_text: string;   // complete accumulated response
  error?: string;      // present when reason === "error"
}

const unlisten = await listen<LlmEndPayload>("llm_end", (event) => {
  // finalise UI state
});
```

---

### `vad_status`
Fired when voice activity detection state changes.

```rust
app.emit("vad_status", VadStatusPayload { status: VADStatus::Listening })
    .expect("failed to emit vad_status");
```

```typescript
type VADStatus = "idle" | "listening" | "processing";

interface VadStatusPayload {
  status: VADStatus;
}

const unlisten = await listen<VadStatusPayload>("vad_status", (event) => {
  // update mic indicator / UI state
});
```

---

### `error`
Fired on non-fatal runtime errors.

```rust
app.emit("error", ErrorPayload {
    message: "Audio device disconnected".into(),
    source: "cpal".into(),
    code: 1001,
    recoverable: true,
}).expect("failed to emit error");
```

```typescript
interface ErrorPayload {
  message: string;
  source: string;     // e.g. "cpal", "whisper", "llm", "config"
  code: number;       // app-specific error code
  recoverable: boolean;
}

const unlisten = await listen<ErrorPayload>("error", (event) => {
  // show toast / status bar error
});
```

---

## 3. Shared Data Types

### `Message`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,           // UUID v4
    pub role: MessageRole,    // user | assistant | system
    pub content: String,
    pub timestamp: i64,       // Unix millis
    pub source: Option<AudioSource>, // present if voice-originated
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    User,
    Assistant,
    System,
}
```

```typescript
type MessageRole = "user" | "assistant" | "system";

interface Message {
  id: string;
  role: MessageRole;
  content: string;
  timestamp: number;  // Unix millis
  source?: AudioSource;
}
```

---

### `AppConfig`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub llm: LlmConfig,
    pub audio: AudioConfig,
    pub hotkey: HotkeyConfig,
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub endpoint: String,           // default: "http://192.168.110.81:20128/v1/chat/completions"
    pub model: String,              // default: "ocg/deepseek-v4"
    pub system_prompt: String,      // default: "You are a helpful assistant."
    pub temperature: f64,           // default: 0.7
    pub max_tokens: u32,            // default: 2048
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub source: AudioSource,        // default: "mic"
    pub device_id: Option<String>,  // None = system default
    pub sample_rate: u32,           // default: 16000
    pub vad_threshold: f64,         // default: 0.5
    pub silence_timeout_ms: u64,    // default: 1500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub toggle_mic: String,         // default: "Ctrl+Shift+M"
    pub push_to_talk: String,       // default: "Ctrl+Shift+Space"
    pub toggle_window: String,      // default: "Ctrl+Shift+W"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub always_on_top: bool,        // default: true
    pub opacity: f64,               // default: 0.9, range 0.0-1.0
    pub theme: String,              // default: "dark"
}
```

```typescript
interface AppConfig {
  llm: LlmConfig;
  audio: AudioConfig;
  hotkey: HotkeyConfig;
  ui: UiConfig;
}

interface LlmConfig {
  endpoint: string;
  model: string;
  system_prompt: string;
  temperature: number;
  max_tokens: number;
}

interface AudioConfig {
  source: AudioSource;
  device_id: string | null;
  sample_rate: number;
  vad_threshold: number;
  silence_timeout_ms: number;
}

interface HotkeyConfig {
  toggle_mic: string;
  push_to_talk: string;
  toggle_window: string;
}

interface UiConfig {
  always_on_top: boolean;
  opacity: number;
  theme: string;
}
```

---

### `AudioSource`

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AudioSource {
    Mic,
    System,
    Both,
}
```

```typescript
type AudioSource = "mic" | "system" | "both";
```

---

### `VADStatus`

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VADStatus {
    Idle,
    Listening,
    Processing,
}
```

```typescript
type VADStatus = "idle" | "listening" | "processing";
```

---

### `ErrorPayload`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPayload {
    pub message: String,
    pub source: String,     // "cpal" | "whisper" | "llm" | "config" | "system"
    pub code: i32,          // app-specific error code
    pub recoverable: bool,
}
```

```typescript
interface ErrorPayload {
  message: string;
  source: string;
  code: number;
  recoverable: boolean;
}
```

---

## 4. Config File Format (TOML)

**Path:** Platform config dir / `chat-buddy/config.toml`

| Platform | Path |
|----------|------|
| Linux    | `$XDG_CONFIG_HOME/chat-buddy/config.toml` or `~/.config/chat-buddy/config.toml` |
| macOS    | `~/Library/Application Support/chat-buddy/config.toml` |
| Windows  | `%APPDATA%/chat-buddy/config.toml` |

```toml
[llm]
endpoint = "http://192.168.110.81:20128/v1/chat/completions"
model = "ocg/deepseek-v4"
system_prompt = "You are a helpful assistant."
temperature = 0.7
max_tokens = 2048

[audio]
source = "mic"
# device_id = "default"    # uncomment to override
sample_rate = 16000
vad_threshold = 0.5
silence_timeout_ms = 1500

[hotkey]
toggle_mic = "Ctrl+Shift+M"
push_to_talk = "Ctrl+Shift+Space"
toggle_window = "Ctrl+Shift+W"

[ui]
always_on_top = true
opacity = 0.9
theme = "dark"
```

**Rust deserialization:**
```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct ConfigFile {
    pub llm: LlmConfig,
    pub audio: AudioConfig,
    pub hotkey: HotkeyConfig,
    pub ui: UiConfig,
}

impl ConfigFile {
    pub fn path() -> PathBuf {
        let base = dirs::config_dir().expect("no config dir");
        base.join("chat-buddy").join("config.toml")
    }

    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path();
        let content = std::fs::read_to_string(&path)
            .map_err(|e| ConfigError::Io(path.clone(), e))?;
        toml::from_str(&content)
            .map_err(|e| ConfigError::Parse(path, e))
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Io(PathBuf, std::io::Error),
    Parse(PathBuf, toml::de::Error),
}
```

---

## 5. File Structure

### Backend (Rust — `src-tauri/`)

```
src-tauri/
├── Cargo.toml
├── build.rs
├── icons/
│   └── icon.png                 # RGBA PNG, required for tray
├── src/
│   ├── main.rs                  # tauri::Builder setup, plugin registration
│   ├── lib.rs                   # #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
│   ├── commands.rs              # #[tauri::command] functions
│   ├── config.rs                # ConfigFile load/save, ConfigError
│   ├── types.rs                 # Shared serde types (Message, AppConfig, etc.)
│   ├── tray.rs                  # TrayIconBuilder, menu, click handlers
│   ├── hotkey.rs                # GlobalShortcut registration + handlers
│   ├── llm.rs                   # 9router SSE client (reqwest + eventsource-stream)
│   ├── audio/
│   │   └── mod.rs               # M1: stub only — "not yet implemented"
│   └── error.rs                 # AppError enum, Into<InvokeError>
├── capabilities/
│   └── default.json             # Tauri 2 capability permissions
└── tauri.conf.json              # Tauri 2 config (identifier, window, tray, security)
```

### Frontend (React/TypeScript — `src/`)

```
src/
├── main.tsx                     # React entry
├── App.tsx                      # Root component, event listeners
├── lib/
│   ├── commands.ts              # invoke wrappers (typed)
│   ├── events.ts                # listen wrappers (typed)
│   └── types.ts                 # Shared TS types
├── components/
│   ├── ChatView.tsx             # Message list
│   ├── MessageBubble.tsx        # Single message display
│   ├── MicButton.tsx            # Toggle capture
│   ├── StatusBar.tsx            # VAD status, connection state
│   ├── SettingsPanel.tsx         # Config editor
│   └── TitleBar.tsx             # Custom titlebar (drag region)
├── hooks/
│   ├── useTranscript.ts         # listen("transcript")
│   ├── useLlmStream.ts          # listen("llm_token") + listen("llm_end")
│   ├── useVadStatus.ts          # listen("vad_status")
│   └── useError.ts              # listen("error")
├── styles/
│   └── global.css
├── index.html
├── package.json
├── tsconfig.json
└── vite.config.ts
```

---

## 6. Cargo.toml (M1)

```toml
[package]
name = "chat-buddy"
version = "0.1.0"
edition = "2021"

[lib]
name = "chat_buddy_lib"
crate-type = ["lib", "cdylib", "staticlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json", "stream"] }
eventsource-stream = "0.2.3"
futures = "0.3"
dirs = "5"
toml = "0.8"
uuid = { version = "1", features = ["v4"] }
log = "0.4"
env_logger = "0.11"

# M2+ (declared for awareness, not compiled in M1)
# cpal = "0.18.1"
# whisper-rs = "0.16.0"
# rubato = "3.0.0"
```

---

## 7. Tauri 2 Gotchas (M1)

| Gotcha | Resolution |
|--------|-----------|
| Tray requires feature flag | `features = ["tray-icon"]` in Cargo.toml |
| `app.manage()` needs `Manager` trait | `use tauri::Manager;` |
| `app.emit()` needs `Emitter` trait | `use tauri::Emitter;` |
| `GlobalShortcut` event state | `event.state` is `ShortcutState::Pressed`, not `ShortcutEvent::Pressed` |
| Capabilities system | Every command/event needs a capability entry in `capabilities/default.json` |
| Icon must be RGBA PNG | `icons/icon.png` — 32x32 minimum, RGBA, or `tauri build` fails |
| Window config in JSON | `tauri.conf.json` → `app.windows[].visible` controls initial show |
| `tauri::Builder::default()` | No longer takes a closure — use `.setup(\|app\| { ... })` |
| `tauri::AppHandle` in commands | Pass as first param, Tauri injects it automatically |

---

## 8. Capabilities (M1)

`src-tauri/capabilities/default.json`:

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Default capability set for chat-buddy",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:default",
    "core:window:allow-show",
    "core:window:allow-hide",
    "core:window:allow-set-always-on-top",
    "core:event:default",
    "core:event:allow-listen",
    "core:event:allow-emit",
    "core:global-shortcut:default",
    "core:global-shortcut:allow-register",
    "core:global-shortcut:allow-unregister"
  ]
}
```

---

## 9. Error Codes

| Code | Name | Source | Recoverable |
|------|------|--------|-------------|
| 1001 | DeviceDisconnected | cpal | yes |
| 1002 | DeviceNotAvailable | cpal | yes |
| 1003 | StreamError | cpal | yes |
| 2001 | ModelLoadFailed | whisper | no |
| 2002 | InferenceFailed | whisper | yes |
| 3001 | ConnectionFailed | llm | yes |
| 3002 | StreamError | llm | yes |
| 3003 | Timeout | llm | yes |
| 4001 | ConfigParseError | config | no |
| 4002 | ConfigWriteError | config | no |
| 5001 | HotkeyRegistrationFailed | system | yes |
| 5002 | TraySetupFailed | system | no |
| 9999 | Unknown | system | no |

---

## 10. M1 Implementation Order

1. **Scaffold** — `cargo init`, `npm create vite`, Tauri 2 init
2. **Types** — `types.rs` + `types.ts` with all shared types
3. **Config** — `config.rs` load/save TOML, `ConfigError`
4. **Tray** — `tray.rs` with icon, menu (Show/Hide/Quit), click handler
5. **Hotkey** — `hotkey.rs` register global shortcuts, match `ShortcutState::Pressed`
6. **Commands** — `commands.rs` all 7 commands (audio stubs return `"not yet implemented"`)
7. **LLM** — `llm.rs` 9router SSE client via reqwest + eventsource-stream
8. **Events** — Wire `Emitter` trait emits in command handlers
9. **Frontend** — React app with event listeners, invoke wrappers, basic UI
10. **Capabilities** — `capabilities/default.json` permissions
