use super::c_file_system::FileSystem;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_BACKUP: AtomicU64 = AtomicU64::new(0);

impl FileSystem {
    /// Recover settings without making an unavailable or corrupt file fatal to startup.
    pub(crate) fn load_json_or_default<T: DeserializeOwned + Serialize>(
        &self,
        path: &Path,
        default: T,
    ) -> T {
        match fs::read(path) {
            Ok(bytes) => match decode::<T>(&bytes) {
                Ok(value) => return value,
                Err(error) => {
                    let _ = yaglog::Logger::log_warn(format_args!(
                        "{}: {error}; using default settings",
                        path.display()
                    ));
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                let _ = yaglog::Logger::log_warn(format_args!(
                    "Could not read {}: {error}; using default settings",
                    path.display()
                ));
                return default;
            }
        }
        if let Err(error) = self.save_json(path, &default) {
            let _ = yaglog::Logger::log_warn(format_args!(
                "Could not persist defaults for {}: {error}",
                path.display()
            ));
        }
        default
    }

    /// Preserve invalid existing data before replacing it, including after an earlier recovery failed.
    pub(crate) fn save_json<T: DeserializeOwned + Serialize>(
        &self,
        path: &Path,
        value: &T,
    ) -> io::Result<()> {
        match fs::read(path) {
            Ok(bytes) if decode::<T>(&bytes).is_err() => {
                let backup = backup(path, &bytes)?;
                let _ = yaglog::Logger::log_warn(format_args!(
                    "Preserved invalid settings {} in {}",
                    path.display(),
                    backup.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        self.save_text_atomic(path, &serde_json::to_string_pretty(value)?)
    }
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
}

fn backup(path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let mut name = path
        .file_name()
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "Settings file name is missing")
        })?
        .to_os_string();
    name.push(format!(
        ".invalid.{}-{}.bak",
        std::process::id(),
        NEXT_BACKUP.fetch_add(1, Ordering::Relaxed)
    ));
    let destination = path.with_file_name(name);
    let mut file = fs::File::create_new(&destination)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(destination)
}
