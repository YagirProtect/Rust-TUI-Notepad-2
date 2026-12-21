use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMPORARY_FILE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub struct FileSystem {
    root: PathBuf,
}

impl FileSystem {
    /// Uses installed resources beside the executable, or the Cargo project root in development.
    pub(crate) fn for_executable(executable: &Path) -> io::Result<Self> {
        let directory = executable
            .parent()
            .ok_or_else(|| io::Error::other("Executable directory is missing"))?;
        let root = if directory.join("plugins").is_dir() {
            directory
        } else {
            directory
                .ancestors()
                .find(|candidate| {
                    candidate.join("Cargo.toml").is_file() && candidate.join("plugins").is_dir()
                })
                .unwrap_or(directory)
        };
        Self::new(Some(root.to_path_buf()))
    }

    /// Resolves the application root and prepares its plugin directory.
    ///
    /// # Errors
    /// Returns an error if the working directory cannot be resolved or directories cannot be created.
    pub fn new(root: Option<PathBuf>) -> io::Result<Self> {
        let root = match root {
            Some(path) => path,
            None => std::env::current_dir()?,
        };

        let fs = Self { root };
        fs.prepare_directories()?;

        Ok(fs)
    }

    /// Ensures that the application directories exist without replacing existing files.
    ///
    /// # Errors
    /// Returns the underlying directory creation error, including permission and path conflicts.
    pub fn prepare_directories(&self) -> io::Result<()> {
        std::fs::create_dir_all(self.root.join("plugins"))
    }

    #[must_use]
    pub fn plugins_path(&self) -> PathBuf {
        self.root.join("plugins")
    }

    #[must_use]
    pub fn config_path(&self) -> PathBuf {
        self.root.join("editor.config")
    }

    #[must_use]
    pub fn plugin_prefs_path(&self) -> PathBuf {
        self.root.join("plugin_prefs.json")
    }

    /// Writes a synchronized temporary file beside the target, then replaces the target.
    ///
    /// # Errors
    /// Returns an error if the file name is missing or creation, writing, synchronization,
    /// or replacement fails. Cleanup of the temporary file is best-effort.
    pub fn save_text_atomic(&self, path: &Path, text: &str) -> io::Result<()> {
        let temporary = temporary_path(path)?;
        // A create_new error returns before cleanup: an existing file is not ours to remove.
        let file = File::create_new(&temporary)?;
        let result = write_and_replace(file, &temporary, path, text);

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }

        result
    }

    /// Lists immediate child directories in path order.
    ///
    /// # Errors
    /// Returns an error if the directory, an entry, or its file type cannot be read.
    pub fn directories(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        let mut directories = Vec::new();
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                directories.push(entry.path());
            }
        }
        directories.sort();
        Ok(directories)
    }

    /// Reads a UTF-8 file without changing its line endings.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read or contains invalid UTF-8.
    pub fn load_text(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(path)
    }

    /// Writes UTF-8 text, replacing the previous file contents if present.
    ///
    /// # Errors
    /// Returns an error if the file cannot be created, opened, or written.
    pub fn save_text(&self, path: &Path, text: &str) -> io::Result<()> {
        std::fs::write(path, text)
    }

    /// Creates and synchronizes a new UTF-8 file, refusing to overwrite an existing path.
    ///
    /// # Errors
    /// Returns an error if the path exists, or creation, writing, or synchronization fails.
    pub fn save_new_text(&self, path: &Path, text: &str) -> io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    }
}

fn temporary_path(path: &Path) -> io::Result<PathBuf> {
    let mut name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "File name is missing"))?
        .to_os_string();
    let index = NEXT_TEMPORARY_FILE.fetch_add(1, Ordering::Relaxed);
    name.push(format!(".{}-{index}.tmp", std::process::id()));
    Ok(path.with_file_name(name))
}

fn write_and_replace(
    mut file: File,
    temporary: &Path,
    target: &Path,
    text: &str,
) -> io::Result<()> {
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    // Close the file before renaming; earlier errors also drop the File handle.
    drop(file);
    fs::rename(temporary, target)
}
