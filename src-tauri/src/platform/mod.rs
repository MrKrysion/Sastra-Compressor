//! Everything that differs by operating system, behind the same functions on each,
//! so the rest of the app never asks which one it's on:
//!
//! - `can_recycle`: the Recycle Bin.
//! - `setup`, `notify`: notifications.
//!
//! The title bar's native side is the shared `sastra-frame` crate (crates/sastra-frame).
//!
//! Compressing's own platform code (ffmpeg's process, decoding the patented formats) is in
//! `sastra_media::platform`, re-exported here so the app has one `platform`.
//!
//! `unix` covers macOS and Linux (where the tests run) until macOS gets its own.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(not(windows))]
mod unix;
#[cfg(not(windows))]
pub use unix::*;

pub use sastra_media::platform::*;
