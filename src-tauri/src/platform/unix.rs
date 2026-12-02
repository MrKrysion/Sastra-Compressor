//! macOS and Linux. The Trash takes files from any drive, so most of these do nothing. Compressing's own code is in `sastra_media::platform`.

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
