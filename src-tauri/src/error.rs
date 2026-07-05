use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AppError {
    pub message: String,
    pub source: String,
    pub code: i32,
    pub recoverable: bool,
}

impl AppError {
    pub fn new(message: impl Into<String>, source: impl Into<String>, code: i32, recoverable: bool) -> Self {
        Self {
            message: message.into(),
            source: source.into(),
            code,
            recoverable,
        }
    }
}

impl From<AppError> for String {
    fn from(err: AppError) -> Self {
        err.message
    }
}
