use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

use crate::types::AppConfig;

pub struct AppState {
    pub abort_flag: Arc<AtomicBool>,
    pub is_listening: Arc<Mutex<bool>>,
    pub config: Mutex<AppConfig>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            abort_flag: Arc::new(AtomicBool::new(false)),
            is_listening: Arc::new(Mutex::new(false)),
            config: Mutex::new(config),
        }
    }

    pub fn is_aborted(&self) -> bool {
        self.abort_flag.load(Ordering::Relaxed)
    }

    pub fn set_aborted(&self, value: bool) {
        self.abort_flag.store(value, Ordering::Relaxed);
    }
}
