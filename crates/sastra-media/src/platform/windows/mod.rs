//! The Windows side of `platform`: tying ffmpeg to the app's life, working at a lower
//! priority, and decoding through Media Foundation (`decode`) and WIC (`picture`).

mod decode;
mod picture;

pub use decode::{open_video, plain_h264, read_sound};
pub use picture::read_picture;
use crate::formats::{Format, Kind};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::sync::OnceLock;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

/// What only Windows reads here, through its own decoders.
pub const FORMATS: &[Format] = &[Format {
    kind: Kind::Image,
    name: "HEIF and HEIC",
    ext: &["heic", "heif"],
    common: Some("HEIC"),
    note: Some("Needs Microsoft’s HEIF and HEVC extensions"),
}];

pub const VIDEO_NOTE: Option<&str> =
    Some("HEVC (H.265) video needs Microsoft’s HEVC Video Extensions. ProRes and DNxHD aren’t supported: export those as H.264.");

/// Windows doesn't end a program's child processes with it. Inside this job, ffmpeg
/// dies with the app however the app ends, even in a crash or from Task Manager.
pub fn tie_to_app(child: &Child) {
    static JOB: OnceLock<usize> = OnceLock::new();
    // SAFETY: the job handle lives as long as the app, on purpose: closing it, which Windows
    // does when the app ends, is what ends ffmpeg. The struct is plain data, sized correctly.
    unsafe {
        let job = *JOB.get_or_init(|| {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                std::mem::size_of_val(&limits) as u32,
            );
            job as usize
        });
        AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
    }
}

/// Runs ffmpeg without a console window, behind anything else on the PC: it takes every core.
pub fn background(cmd: &mut Command) {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
}

/// So a batch of images leaves room for whatever else is running on the PC.
pub fn lower_this_thread() {
    // SAFETY: GetCurrentThread returns a stand-in handle that is always valid.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}
