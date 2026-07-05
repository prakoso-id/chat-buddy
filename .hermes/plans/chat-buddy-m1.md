# Plan: chat-buddy-m1

## Context
- **Project:** chat-buddy — Tauri 2 desktop voice-to-chat agent
- **Stack:** Tauri 2 (Rust + React/TS), 9router LLM
- **Split:** Agent A (Pi — frontend/UI) + Agent B (Claude Code — backend/Rust)
- **Contract:** CONTRACT.md defines IPC, types, file boundaries
- **Brainstorm findings:** cpal 0.18, whisper-rs 0.16, rubato 3.0, eventsource-stream 0.2, no `tauri-plugin-tray`, model `ocg/deepseek-v4`

## Contract
- Commands: start_capture, stop_capture, send_to_llm, abort_llm, list_audio_devices, set_config
- Events: vad_status, transcript, llm_start, llm_token, llm_end, error
- Types: Message, Device, AppConfig (serde TS/Rust)
- See CONTRACT.md for full spec

## Tasks (priority-ordered)

### Agent A (Pi — combos-frontend)
1. [ ] Scaffold frontend: package.json, vite.config.ts, tsconfig.json, tailwind, postcss, index.html, main.tsx, App.tsx, index.css
2. [ ] ChatWindow component — scrollable message list with streaming token support
3. [ ] MessageBubble component — role-labeled (user/meeting/assistant), dark theme
4. [ ] VAD indicator — colored dot (idle=gray, listening=blue pulse, processing=yellow)
5. [ ] Source selector — dropdown (Mic/System/Both) in header
6. [ ] Zustand store — chat state (messages[], status, isListening)
7. [ ] Tauri event hooks — listen('transcript'), listen('llm_token'), listen('vad_status'), listen('error')
8. [ ] Tauri command hooks — invoke('send_to_llm'), invoke('start_capture'), invoke('stop_capture'), invoke('abort_llm')
9. [ ] Settings dialog — config fields (llm_url, model, hotkeys)
10. [ ] Tray icon manager — status-aware tray icon

### Agent B (Claude Code — combos-backend)
1. [ ] Scaffold Rust: Cargo.toml (cpal 0.18, whisper-rs 0.16, eventsource-stream 0.2, rubato 3.0, reqwest, tokio, serde), build.rs, tauri.conf.json, icons/
2. [ ] AppState — shared state with Arc<AtomicBool> abort_flag, Arc<Mutex<bool>> is_listening, AppConfig
3. [ ] Commands: send_to_llm (9router SSE streaming via eventsource-stream), abort_llm, start_capture, stop_capture
4. [ ] Tray icon — built-in tauri tray with status tooltip
5. [ ] Global hotkeys — tauri-plugin-global-shortcut (toggle_window, toggle_listening, panic)
6. [ ] Config file — read/write ~/.config/chat-buddy/config.toml
7. [ ] Audio capture stub — CPAL mic stream (placeholder for M2)
8. [ ] main.rs — wire everything: plugin, state, commands, tray, setup

## Quality Gates
- Lint: `cargo clippy` (Rust), `npx tsc --noEmit` (TS)
- Build: `cargo check` (Rust), `pnpm build` (frontend)
- Test: `cargo test` (Rust)

## Risks
- cpal 0.18 API changes (StreamConfig by value, explicit play()) → verify in Cargo.toml first
- eventsource-stream 0.2.3 API vs manual SSE → test with 9router
- Tauri 2 tray icon needs RGBA PNG → generate proper RGBA icon
- Global hotkey conflicts → configurable in config.toml
