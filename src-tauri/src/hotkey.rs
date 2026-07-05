use std::str::FromStr;

use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{
    GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState,
};

pub fn register_hotkeys<R: tauri::Runtime>(
    app: &mut tauri::App<R>,
) -> Result<(), Box<dyn std::error::Error>> {
    let toggle_mic = Shortcut::from_str("Ctrl+Shift+M")?;
    let toggle_window = Shortcut::from_str("Ctrl+Shift+W")?;

    app.global_shortcut().on_shortcuts(
        [toggle_mic, toggle_window],
        move |app: &tauri::AppHandle<R>, shortcut: &Shortcut, event: ShortcutEvent| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            match shortcut.id() {
                id if id == toggle_mic.id() => {
                    log::info!("hotkey: toggle_mic pressed");
                    let _ = app.emit("vad_status", crate::types::VadStatusPayload {
                        status: crate::types::VADStatus::Listening,
                    });
                }
                id if id == toggle_window.id() => {
                    if let Some(w) = app.get_webview_window("main") {
                        if w.is_visible().unwrap_or(true) {
                            let _ = w.hide();
                        } else {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                }
                _ => {}
            }
        },
    )?;

    Ok(())
}
