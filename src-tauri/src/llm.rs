use std::sync::{
    atomic::Ordering,
    Arc,
};

use eventsource_stream::Eventsource;
use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{Emitter, Manager};

use crate::state::AppState;
use crate::types::{AppConfig, LlmEndPayload, LlmEndReason, LlmTokenPayload, Message, MessageRole};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SseDelta {
    content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SseChoice {
    delta: SseDelta,
    finish_reason: Option<String>,
    index: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SseData {
    choices: Option<Vec<SseChoice>>,
}

pub async fn stream_to_llm(
    app: tauri::AppHandle,
    text: String,
    history: Vec<Message>,
    config: AppConfig,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let abort_flag = Arc::clone(&state.abort_flag);
    abort_flag.store(false, Ordering::Relaxed);

    let mut messages = vec![json!({
        "role": "system",
        "content": config.llm.system_prompt
    })];
    for m in history {
        let role = match m.role {
            MessageRole::User => "user",
            MessageRole::Assistant => "assistant",
            MessageRole::System => "system",
        };
        messages.push(json!({
            "role": role,
            "content": m.content
        }));
    }
    messages.push(json!({
        "role": "user",
        "content": text
    }));

    let body = json!({
        "model": config.llm.model,
        "messages": messages,
        "temperature": config.llm.temperature,
        "max_tokens": config.llm.max_tokens,
        "stream": true
    });

    let client = Client::new();
    let resp = client
        .post(&config.llm.endpoint)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("LLM connection failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("LLM returned {status}: {body}"));
    }

    let mut stream = resp.bytes_stream().eventsource();
    let mut full_text = String::new();

    while let Some(event) = stream.next().await {
        if abort_flag.load(Ordering::Relaxed) {
            let _ = app.emit("llm_end", LlmEndPayload {
                reason: LlmEndReason::Aborted,
                full_text: full_text.clone(),
                error: None,
            });
            return Ok(());
        }

        match event {
            Ok(ev) => {
                if ev.data == "[DONE]" {
                    break;
                }
                if ev.data.trim().is_empty() {
                    continue;
                }
                match serde_json::from_str::<SseData>(&ev.data) {
                    Ok(data) => {
                        if let Some(choices) = data.choices {
                            for choice in choices {
                                if let Some(content) = choice.delta.content {
                                    full_text.push_str(&content);
                                    let _ = app.emit("llm_token", LlmTokenPayload { token: content });
                                }
                                if choice.finish_reason.as_deref() == Some("stop") {
                                    let _ = app.emit("llm_end", LlmEndPayload {
                                        reason: LlmEndReason::Done,
                                        full_text: full_text.clone(),
                                        error: None,
                                    });
                                    return Ok(());
                                }
                            }
                        }
                    }
                    Err(e) => log::debug!("failed to parse SSE data: {e}: {}", ev.data),
                }
            }
            Err(e) => {
                let msg = format!("LLM stream error: {e}");
                let _ = app.emit("llm_end", LlmEndPayload {
                    reason: LlmEndReason::Error,
                    full_text: full_text.clone(),
                    error: Some(msg.clone()),
                });
                return Err(msg);
            }
        }
    }

    let _ = app.emit("llm_end", LlmEndPayload {
        reason: LlmEndReason::Done,
        full_text,
        error: None,
    });
    Ok(())
}

pub fn set_abort_flag(app: tauri::AppHandle) {
    let state = app.state::<AppState>();
    state.set_aborted(true);
}
