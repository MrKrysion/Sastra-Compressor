//! The test helpers the decoding tests need: a full ffmpeg and ffprobe, the first on the PATH
//! outside `target`, or in the folder `SASTRA_TEST_FFMPEG` names. The app's tests have the same.

use std::path::PathBuf;
use std::process::Command;

pub fn tool(name: &str) -> Command {
    let exe = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let dir = std::env::var_os("SASTRA_TEST_FFMPEG").map(PathBuf::from).or_else(|| {
        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path).find(|d| d.join(&exe).is_file() && !d.components().any(|c| c.as_os_str() == "target"))
    });
    Command::new(dir.unwrap_or_default().join(exe))
}

pub fn have_ffmpeg() -> bool {
    tool("ffmpeg").args(["-hide_banner", "-filters"]).output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("testsrc2"))
}
