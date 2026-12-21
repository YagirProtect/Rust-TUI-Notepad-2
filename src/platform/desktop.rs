use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn open_associated(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    let launcher = OsStr::new("/usr/bin/open");
    #[cfg(target_os = "linux")]
    let launcher = OsStr::new("xdg-open");

    spawn_launcher(launcher_command(launcher, path))
}

pub(super) fn launcher_command(launcher: &OsStr, path: &Path) -> Command {
    // Pass the absolute path as one argument, without a shell or substitutions.
    let mut command = Command::new(launcher);
    command
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

pub(super) fn spawn_launcher(mut command: Command) -> io::Result<()> {
    let mut child = command.spawn()?;
    // Some xdg-open handlers run until the media player closes.
    // Wait off the TUI thread to avoid blocking input or leaving a zombie process.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    // Success means the launcher started, not that the target application opened the file.
    Ok(())
}
