//! The native side of a custom desktop title bar (Krysion design language §4.60), shared by
//! Sastra Compressor and Sastra Studio. The interface draws the bar and its window controls;
//! this makes the frameless window still behave like a Windows window: snap layouts when
//! hovering maximise, and the system menu on right-click or Alt+Space.
//!
//! Elsewhere the system draws the window's frame (macOS keeps its traffic lights), so every
//! function does nothing and `state` is `None`.

use serde::Serialize;
use tauri::{Emitter, Runtime, WebviewWindow};

#[cfg(windows)]
mod windows;

/// The event the interface listens to for `FrameState`.
pub const EVENT: &str = "frame";

/// What the interface draws differently.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct FrameState {
    pub maximized: bool,
    pub active: bool,
    /// The pointer is over the maximise button, or pressing it.
    pub hover: bool,
    pub pressed: bool,
}

/// Sets up the main window, once, at start. If this fails, the title bar still works: the
/// interface's own button handles clicks, and only the snap layouts on hover are missing.
/// It fails unless the app's manifest declares Windows 8 or later (`supportedOS`), as Windows
/// only allows the layered child window it adds for apps that do; see the Compressor's
/// `src-tauri/app.manifest`.
pub fn attach<R: Runtime>(window: &WebviewWindow<R>) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        let window = window.clone();
        windows::attach(hwnd.0 as isize, Box::new(move |state| {
            let _ = window.emit(EVENT, state);
        }));
    }
    #[cfg(not(windows))]
    let _ = window;
}

/// How the window looks right now. `None` where the system draws the frame.
pub fn state() -> Option<FrameState> {
    #[cfg(windows)]
    return Some(windows::state());
    #[cfg(not(windows))]
    None
}

/// Where the interface's maximise button is, in CSS pixels from the window's right edge.
pub fn set_maximize_button(right: f64, width: f64, height: f64) {
    #[cfg(windows)]
    windows::set_button(right, width, height);
    #[cfg(not(windows))]
    let _ = (right, width, height);
}

/// Opens the window's system menu, as right-clicking a title bar or pressing Alt+Space does.
pub fn system_menu<R: Runtime>(window: &WebviewWindow<R>, from_keyboard: bool) {
    #[cfg(windows)]
    let _ = window.run_on_main_thread(move || windows::show_system_menu(from_keyboard));
    #[cfg(not(windows))]
    let _ = (window, from_keyboard);
}
