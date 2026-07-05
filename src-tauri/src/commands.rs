use tauri::{Emitter, Manager};
use uuid::Uuid;

use crate::config::ConfigFile;
use crate::llm;
use crate::state::AppState;
use crate::types::{
    AppConfig, AudioDeviceInfo, ErrorPayload, LlmEndPayload, LlmEndReason, Message,
    TranscriptPayload, VADStatus, VadStatusPayload,
};

// In-memory conversation history (ponytail: persist to DB when multi-session needed).
static HISTORY: std::sync::Mutex<Vec<Message>> = std::sync::Mutex::new(Vec::new());

#[tauri::command]
pub async fn start_capture(app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut listening = state.is_listening.lock().map_err(|e| e.to_string())?;
    if *listening {
        return Err("ALREADY_CAPTURING".into());
    }
    *listening = true;
    let _ = app.emit("vad_status", VadStatusPayload { status: VADStatus::Listening });
    Ok(())
}

#[tauri::command]
pub async fn stop_capture(app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut listening = state.is_listening.lock().map_err(|e| e.to_string())?;
    if !*listening {
        return Err("NOT_CAPTURING".into());
    }
    *listening = false;
    let _ = app.emit("vad_status", VadStatusPayload { status: VADStatus::Idle });
    let _ = app.emit("transcript", TranscriptPayload {
        text: "not yet implemented".into(),
        is_final: true,
    });
    Ok(())
}

#[tauri::command]
pub async fn send_to_llm(app: tauri::AppHandle, text: String) -> Result<(), String> {
    let state = app.state::<AppState>();
    let config = state.config.lock().map_err(|e| e.to_string())?;

    if config.llm.endpoint.is_empty() || config.llm.model.is_empty() {
        return Err("CONFIG_MISSING".into());
    }

    let busy = false; // ponytail: replace with real busy check when M2 adds stream tracking
    drop(config);
    if busy {
        return Err("LLM_BUSY".into());
    }

    let history = HISTORY.lock().map_err(|e| e.to_string())?;
    let history = history.clone();
    drop(history);

    let user_msg = Message {
        id: Uuid::new_v4().to_string(),
        role: crate::types::MessageRole::User,
        content: text.clone(),
        timestamp: chrono::Utc::now().timestamp_millis(),
        source: Some(crate::types::AudioSource::Mic),
    };
    if let Ok(mut h) = HISTORY.lock() {
        h.push(user_msg);
    }

    // Run stream in background so command returns immediately.
    let app_clone = app.clone();
    tokio::spawn(async move {
        let state = app_clone.state::<AppState>();
        let cfg = state.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let history = HISTORY.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Err(e) = llm::stream_to_llm(app_clone.clone(), text, history, cfg).await {
            log::error!("llm stream failed: {e}");
            let _ = app_clone.emit("error", ErrorPayload {
                message: e.clone(),
                source: "llm".into(),
                code: 3002,
                recoverable: true,
            });
            let _ = app_clone.emit("llm_end", LlmEndPayload {
                reason: LlmEndReason::Error,
                full_text: String::new(),
                error: Some(e),
            });
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn abort_llm(app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    if !state.is_aborted() {
        state.set_aborted(true);
        let _ = app.emit("llm_end", LlmEndPayload {
            reason: LlmEndReason::Aborted,
            full_text: String::new(),
            error: None,
        });
        Ok(())
    } else {
        Err("NO_ACTIVE_STREAM".into())
    }
}

#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<AudioDeviceInfo>, String> {
    Ok(vec![AudioDeviceInfo {
        id: "default".into(),
        name: "System Default".into(),
        is_default: true,
        channels: 1,
        sample_rates: vec![16000],
    }])
}

#[tauri::command]
pub async fn set_config(app: tauri::AppHandle, config: AppConfig) -> Result<(), String> {
    if !(0.0..=2.0).contains(&config.llm.temperature) {
        return Err("INVALID_CONFIG: temperature out of range".into());
    }
    if config.ui.opacity < 0.0 || config.ui.opacity > 1.0 {
        return Err("INVALID_CONFIG: opacity out of range".into());
    }

    let file: ConfigFile = config.clone().into();
    file.save().map_err(|e| format!("CONFIG_WRITE_ERROR: {e}"))?;

    let state = app.state::<AppState>();
    let mut guard = state.config.lock().map_err(|e| e.to_string())?;
    *guard = config;
    Ok(())
}

#[tauri::command]
pub async fn get_config(app: tauri::AppHandle) -> Result<AppConfig, String> {
    let state = app.state::<AppState>();
    let cfg = state.config.lock().map_err(|e| e.to_string())?;
    Ok(cfg.clone())
}

#[tauri::command]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
