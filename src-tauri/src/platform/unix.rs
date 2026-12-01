//! macOS and Linux. The system draws the title bar and the Trash takes files from any
//! drive, so most of these do nothing. Compressing's own code is in `sastra_media::platform`.

use std::path::Path;
use tauri::AppHandle;

/// The Trash takes files from any drive.
pub fn can_recycle(_path: &Path) -> bool {
    true
}

pub fn setup(_app: &tauri::App) {}

pub fn notify(app: &AppHandle, title: &str, body: &str) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification().builder().title(title).body(body).show().map_err(|e| e.to_string())
}

/// The system draws the title bar.
pub fn frame_state() -> Option<serde_json::Value> {
    None
}

pub fn set_maximize_button(_right: f64, _width: f64, _height: f64) {}

pub fn system_menu(_app: &AppHandle, _from_keyboard: bool) {}
