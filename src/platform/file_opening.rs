use std::fs;
use std::io;
use std::path;
use std::path::Path;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use super::desktop as backend;
#[cfg(windows)]
use super::windows as backend;

// Opening an associated file is an OS action, independent of documents and the TUI.
pub(crate) fn open_file(path: &Path) -> io::Result<()> {
    fs::metadata(path)?;
    let absolute = path::absolute(path)?;
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        backend::open_associated(&absolute)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = absolute;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Открытие стандартной программой не поддерживается на этой ОС",
        ))
    }
}
