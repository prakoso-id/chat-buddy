# Plan: chat-buddy-m1

## Context

**Research findings:**
- cpal 0.18.1: StreamConfig by value, explicit `.play()`, no Send on ALSA, host priority PipeWire>PulseAudio>ALSA, MSRV 1.85
- whisper-rs 0.16.0: generic key removed, model loading blocking → `spawn_blocking`
- rubato 3.0.0: API likely broken, alternative: `sample` crate or manual resample
- Tauri 2 tray: built-in via `features=["tray-icon"]`, NOT `tauri-plugin-tray`
- Tauri 2 traits: `tauri::Manager` for `.manage()`, `tauri::Emitter` for `.emit()`
- GlobalShortcut: `ShortcutState::Pressed` not `ShortcutEvent::Pressed`
- 9router endpoint: `http://192.168.110.81:20128/v1/chat/completions`, model `ocg/deepseek-v4`, no auth
- `eventsource-stream` 0.2.3 active, NOT abandoned
- WASAPI loopback: cpal doesn't support natively, need `cpal-loopback` crate or custom WASAPI bindings
- `voice_activity_detector` crate exists, Silero VAD model needs separate download
- Icon must be RGBA PNG or `tauri build` fails
- **M1 scope: NO cpal/whisper/rubato deps** — only Tauri 2 + serde + tokio + reqwest + futures + eventsource-stream

**Stack:** Tauri 2 (Rust + React/TS), Vite, Tailwind CSS, Zustand, eventsource-stream 0.2.3, 9router LLM

**Split:** Agent A (Pi, `combos-frontend`) = React/TS frontend. Agent B (Pi, `combos-backend`) = Rust backend.

## Contract

See `/home/ai-agent/chat-buddy/CONTRACT.md` for full IPC contract.

Key M1 contract points:
- **Commands:** `send_to_llm({messages})` → `void`, `abort_llm()` → `void`, `start_capture({sources})` → `void` (stub), `stop_capture()` → `void` (stub)
- **Events:** `llm_start({segmentId})`, `llm_token(string)`, `llm_end({segmentId, fullText})`, `error({message, source})`, `vad_status('idle'|'listening'|'processing')`
- **Shared types:** `Message {role, content}`, `Device {name, id, is_input, is_loopback}`, `Config` (full config struct)
- **File boundaries:** Agent A owns `src/` (React), Agent B owns `src-tauri/src/` (Rust) + `src-tauri/Cargo.toml` + `src-tauri/tauri.conf.json` + `src-tauri/build.rs` + `src-tauri/icons/`

## Tasks

### Agent A (Pi — frontend, model: combos-frontend)

1. [ ] **Scaffold React/TS project with Vite + Tailwind** → `package.json`, `vite.config.ts`, `tsconfig.json`, `tsconfig.node.json`, `tailwind.config.ts`, `postcss.config.js`, `index.html`, `src/main.tsx`, `src/index.css`, `src/vite-env.d.ts`
   - Vite 6, React 19, TypeScript 5.7
   - Tailwind CSS v4 (or v3 if v4 unstable)
   - `@tauri-apps/api` v2 for `invoke` + `listen`
   - `zustand` for state management
   - `@tauri-apps/plugin-global-shortcut` for hotkey events (optional M1 — can be pure Rust)

2. [ ] **Create Zustand store** → `src/store/chat.ts`
   - State: `messages: Message[]`, `vadStatus: 'idle'|'listening'|'processing'`, `selectedSource: 'mic'|'system'|'both'`, `isStreaming: boolean`, `error: string|null`
   - Actions: `addMessage(msg)`, `appendToken(token)`, `finalizeMessage(segmentId, fullText)`, `setVadStatus(status)`, `setSource(source)`, `setError(err)`, `clearError()`

3. [ ] **Build ChatWindow component** → `src/components/ChatWindow.tsx`
   - Scrollable message list, auto-scroll to bottom on new content
   - Renders `MessageBubble` for each message
   - Empty state when no messages

4. [ ] **Build MessageBubble component** → `src/components/MessageBubble.tsx`
   - Props: `role`, `content`, `isStreaming?`
   - Styling per role: user (right-aligned, accent), assistant (left-aligned, neutral), system (centered, muted), meeting (left-aligned, italic)
   - Streaming indicator (pulsing cursor) when `isStreaming` is true

5. [ ] **Build VAD indicator component** → `src/components/VadIndicator.tsx`
   - Props: `status: 'idle'|'listening'|'processing'`
   - Visual: colored dot + label (green=idle, red=listening, yellow=processing)
   - Subscribes to `vad_status` event from Tauri

6. [ ] **Build SourceSelector component** → `src/components/SourceSelector.tsx`
   - Props: `selected: 'mic'|'system'|'both'`, `onChange: (source) => void`
   - Toggle buttons: Mic, System Audio, Both
   - M1: UI only, no actual device enumeration

7. [ ] **Create Tauri event hooks** → `src/hooks/useTauriEvents.ts`
   - `useEffect` that registers `listen('llm_token', ...)`, `listen('llm_end', ...)`, `listen('vad_status', ...)`, `listen('error', ...)`
   - Dispatches to Zustand store actions
   - Cleans up listeners on unmount

8. [ ] **Create Tauri command hooks** → `src/hooks/useTauriCommands.ts`
   - `useSendToLlm()` — calls `invoke('send_to_llm', { messages })`
   - `useAbortLlm()` — calls `invoke('abort_llm')`
   - `useStartCapture()` — calls `invoke('start_capture', { sources })`
   - `useStopCapture()` — calls `invoke('stop_capture')`

9. [ ] **Wire App.tsx** → `src/App.tsx`
   - Layout: ChatWindow (main area), SourceSelector (bottom bar), VAD indicator (top bar or overlay)
   - Text input field for M1 (no audio yet — type messages to test SSE streaming)
   - Send button triggers `send_to_llm`
   - Abort button visible during streaming
   - Wire all hooks

### Agent B (Pi — backend, model: combos-backend)

1. [ ] **Create Cargo.toml** → `src-tauri/Cargo.toml`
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
   reqwest = { version = "0.12", features = ["stream"] }
   futures = "0.3"
   eventsource-stream = "0.2.3"
   ```
   - `tauri` with `features=["tray-icon"]` (NOT `tauri-plugin-tray`)
   - NO cpal, whisper-rs, rubato in M1

2. [ ] **Create build.rs** → `src-tauri/build.rs`
   ```rust
   fn main() {
       tauri_build::build()
   }
   ```

3. [ ] **Create tauri.conf.json** → `src-tauri/tauri.conf.json`
   - `identifier`: `com.nousresearch.chat-buddy`
   - `productName`: `chat-buddy`
   - `version`: `0.1.0`
   - `build.frontendDist`: `../dist`
   - `build.devUrl`: `http://localhost:5173`
   - `app.withGlobalTauri`: `true`
   - `app.security.csp`: `default-src 'self'; connect-src 'self' http://192.168.110.81:20128`
   - `bundle.icon`: `["icons/icon.png"]`
   - No `tauri-plugin-tray` — tray is built-in via `features=["tray-icon"]`

4. [ ] **Create state.rs** → `src-tauri/src/state.rs`
   - `AppState` struct with:
     - `llm_client: reqwest::Client`
     - `abort_flag: Arc<AtomicBool>`
     - `llm_url: String` (default: `http://192.168.110.81:20128/v1/chat/completions`)
     - `llm_model: String` (default: `ocg/deepseek-v4`)
   - `impl Default` for `AppState`

5. [ ] **Create commands.rs** → `src-tauri/src/commands.rs`
   - `send_to_llm(app_handle, state, messages: Vec<Message>)`:
     - Sets abort flag to false
     - Emits `llm_start` event with segmentId
     - POST to 9router `/v1/chat/completions` with `stream: true`
     - Reads SSE stream via `eventsource-stream`
     - For each `data` line: parse JSON, extract `choices[0].delta.content`, emit `llm_token` event
     - On stream end: emit `llm_end` event with full text
     - On error: emit `error` event
     - Checks abort flag between tokens
   - `abort_llm(state)`:
     - Sets abort flag to true
   - `start_capture(_app_handle, _state, _sources)`:
     - M1 stub: emits `vad_status('listening')`, then `vad_status('idle')` after 1s
   - `stop_capture(_app_handle, _state)`:
     - M1 stub: emits `vad_status('idle')`

6. [ ] **Create lib.rs** → `src-tauri/src/lib.rs`
   - `mod state; mod commands;`
   - `#[tauri::command]` re-exports for all 4 commands
   - `pub fn run()`:
     - `tauri::Builder::default()`
     - `.manage(AppState::default())`
     - `.invoke_handler(tauri::generate_handler![...])`
     - `.setup(|app| { ... })` — register global shortcuts (Ctrl+Shift+Space toggle window, Ctrl+Shift+L toggle listening, Ctrl+Shift+Backspace panic)
     - `.run(tauri::generate_context!())`

7. [ ] **Create main.rs** → `src-tauri/src/main.rs`
   ```rust
   #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
   fn main() {
       chat_buddy_lib::run()
   }
   ```

8. [ ] **Create RGBA PNG icon** → `src-tauri/icons/icon.png`
   - 512x512 RGBA PNG (required by Tauri 2 build)
   - Simple chat-buddy icon (chat bubble + microphone)
   - Generate via `image_generate` tool or create programmatically with Python PIL

9. [ ] **Wire tray icon + global hotkeys** in `lib.rs` `setup` closure
   - Tray icon with menu: Show/Hide, Toggle Listening, Quit
   - Global shortcuts: `Ctrl+Shift+Space` (toggle window visibility), `Ctrl+Shift+L` (toggle listening), `Ctrl+Shift+Backspace` (panic/abort)
   - Use `tauri::tray::TrayIconBuilder` (Tauri 2 built-in, NOT plugin)
   - Use `tauri_plugin_global_shortcut` for hotkeys (or `GlobalShortcut` from tauri if available)

## Quality Gates

| Gate | Command | Expected |
|------|---------|----------|
| TypeScript typecheck | `npx tsc --noEmit` | Exit 0, no errors |
| Rust compile | `cargo check` | Exit 0, no errors |
| Rust lint | `cargo clippy -- -D warnings` | Exit 0, no warnings |
| Rust tests | `cargo test` | Exit 0, all pass |
| Frontend build | `npm run build` | Exit 0, dist/ created |

## Risks

| Risk | Mitigation |
|------|------------|
| **Tauri 2 tray is built-in, not plugin** | Use `features=["tray-icon"]` in Cargo.toml. Do NOT add `tauri-plugin-tray`. Use `tauri::tray::TrayIconBuilder`. |
| **`eventsource-stream` 0.2.3 is active** | Use it directly. Do NOT replace with manual SSE parsing. Crate is maintained. |
| **Icon must be RGBA PNG** | Generate 512x512 RGBA PNG. `tauri build` fails silently with wrong format. Verify with `file icon.png` → must say "PNG image data, 512x512, 8-bit/color RGBA". |
| **MSRV 1.85 for cpal 0.18.1** | Not relevant for M1 — cpal not included. But note for M2+. |
| **Tauri 2 `GlobalShortcut` API changed** | Use `tauri-plugin-global-shortcut` (official Tauri 2 plugin) for hotkeys. Check `ShortcutState::Pressed` not `ShortcutEvent::Pressed`. |
| **Tauri 2 `Manager`/`Emitter` traits** | Must import `tauri::Manager` for `.manage()`, `tauri::Emitter` for `.emit()`. These are traits, not methods on AppHandle directly. |
| **9router no auth** | No `Authorization` header needed. Endpoint is open. CSP must allow `connect-src http://192.168.110.81:20128`. |
| **SSE streaming with reqwest** | Use `reqwest::Response::bytes_stream()` + `eventsource-stream` parser. Must handle partial chunks. |
| **Vite dev URL mismatch** | `tauri.conf.json` `devUrl` must match Vite dev server port (5173 default). Tauri 2 uses `devUrl` not `devPath`. |
| **Tauri 2 `build.frontendDist`** | Must be `../dist` (relative to `src-tauri/`). Tauri 2 changed from `distDir` to `frontendDist`. |
