use tauri::Manager;

use chat_buddy_lib::{
    commands, config::ConfigFile, hotkey, state::AppState, tray, types::AppConfig,
};

fn main() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let config = ConfigFile::load()
                .map(|f| f.to_app_config())
                .unwrap_or_else(|e| {
                    log::warn!("failed to load config: {e}; using defaults");
                    AppConfig::default()
                });

            app.manage(AppState::new(config));

            if let Err(e) = tray::build_tray(app) {
                log::error!("tray setup failed: {e}");
            }

            if let Err(e) = hotkey::register_hotkeys(app) {
                log::error!("hotkey registration failed: {e}");
            }

            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_capture,
            commands::stop_capture,
            commands::send_to_llm,
            commands::abort_llm,
            commands::list_audio_devices,
            commands::set_config,
            commands::get_config,
            commands::get_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
