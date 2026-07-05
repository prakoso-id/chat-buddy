use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AudioSource {
    Mic,
    System,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VADStatus {
    Idle,
    Listening,
    Processing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: i64,
    pub source: Option<AudioSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub llm: LlmConfig,
    pub audio: AudioConfig,
    pub hotkey: HotkeyConfig,
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub endpoint: String,
    pub model: String,
    pub system_prompt: String,
    pub temperature: f64,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub source: AudioSource,
    pub device_id: Option<String>,
    pub sample_rate: u32,
    pub vad_threshold: f64,
    pub silence_timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub toggle_mic: String,
    pub push_to_talk: String,
    pub toggle_window: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub always_on_top: bool,
    pub opacity: f64,
    pub theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            llm: LlmConfig {
                endpoint: "http://192.168.110.81:20128/v1/chat/completions".into(),
                model: "ocg/deepseek-v4".into(),
                system_prompt: "You are a helpful assistant.".into(),
                temperature: 0.7,
                max_tokens: 2048,
            },
            audio: AudioConfig {
                source: AudioSource::Mic,
                device_id: None,
                sample_rate: 16000,
                vad_threshold: 0.5,
                silence_timeout_ms: 1500,
            },
            hotkey: HotkeyConfig {
                toggle_mic: "Ctrl+Shift+M".into(),
                push_to_talk: "Ctrl+Shift+Space".into(),
                toggle_window: "Ctrl+Shift+W".into(),
            },
            ui: UiConfig {
                always_on_top: true,
                opacity: 0.9,
                theme: "dark".into(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub channels: u16,
    pub sample_rates: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPayload {
    pub message: String,
    pub source: String,
    pub code: i32,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmEndReason {
    Done,
    Error,
    Aborted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmTokenPayload {
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmEndPayload {
    pub reason: LlmEndReason,
    pub full_text: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptPayload {
    pub text: String,
    pub is_final: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VadStatusPayload {
    pub status: VADStatus,
}
