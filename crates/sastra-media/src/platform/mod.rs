//! What differs by operating system for compressing, behind the same functions on each:
//!
//! - `background`, `tie_to_app`, `lower_this_thread`: running ffmpeg and the work threads.
//! - `open_video`, `read_sound`, `plain_h264`, `read_picture`: decoding the patented formats (see `crate::decode`).
//! - `FORMATS`, `VIDEO_NOTE`: what only this system reads, for `crate::formats`.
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
