//! Compressing pictures, sound, and video for Sastra games: WebP, Opus in Ogg, and VP9 with
//! Opus in WebM. Pictures go through Rust crates; sound and video through a bundled ffmpeg run
//! as a separate program, with the patented formats decoded by the operating system first
//! (`decode`, `platform`). Shared by Sastra Compressor and Sastra Studio.

pub mod decode;
pub mod ffmpeg;
pub mod formats;
pub mod image_job;
pub mod platform;
pub mod psd;
#[cfg(test)]
mod testing;

use serde::Serialize;

/// Something worth saying about a finished file. `warn` marks something lost.
#[derive(Serialize, Clone, Debug)]
pub struct Note {
    pub text: String,
    pub warn: bool,
}

/// What a sound or video is encoded with.
#[derive(Clone, Copy, Debug)]
pub struct Encode {
    /// Opus bitrate in kbit/s.
    pub audio_bitrate: u32,
    /// VP9 constant rate factor, 0–63 (lower is sharper and larger).
    pub crf: u32,
    /// 0 keeps the width.
    pub video_max_width: u32,
    /// 0 keeps the frame rate.
    pub video_max_fps: u32,
}
