//! macOS and Linux. Decoding the patented formats isn't supported here yet: on macOS it
//! will go through AVFoundation.

use crate::decode::{Failure, Frames};
use crate::formats::Format;
use std::path::Path;
use std::process::{Child, Command};
use std::sync::atomic::AtomicBool;

/// Nothing extra yet: HEIC and ProRes come with decoding through the system's own frameworks.
pub const FORMATS: &[Format] = &[];

pub const VIDEO_NOTE: Option<&str> = Some("H.264, HEVC, and ProRes video can’t be read here yet: export them as VP9 or AV1.");

pub fn background(_cmd: &mut Command) {}

pub fn tie_to_app(_child: &Child) {}

pub fn lower_this_thread() {}

pub fn open_video(_path: &Path) -> Result<Box<dyn Frames>, Failure> {
    Err(Failure::NoDecoder)
}

pub fn read_sound(_path: &Path, _wav: &Path, _cancel: &AtomicBool) -> Result<bool, Failure> {
    Err(Failure::NoDecoder)
}

pub fn plain_h264(_path: &Path) -> Option<bool> {
    None
}

pub fn read_picture(_path: &Path) -> Result<(image::DynamicImage, Option<Vec<u8>>), Failure> {
    Err(Failure::NoDecoder)
}
