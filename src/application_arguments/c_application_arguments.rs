use std::env;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

/// Immutable startup input. OS strings retain paths that are not valid UTF-8.
#[derive(Default)]
pub(crate) struct ApplicationArguments {
    pub executable: PathBuf,
    pub working_directory: PathBuf,
    pub values: Vec<OsString>,
    pub files: Vec<PathBuf>,
}

impl ApplicationArguments {
    pub(crate) fn capture() -> io::Result<Self> {
        Ok(Self::new(
            env::current_exe()?,
            env::current_dir()?,
            env::args_os().skip(1).collect(),
        ))
    }

    pub(crate) fn new(
        executable: PathBuf,
        working_directory: PathBuf,
        values: Vec<OsString>,
    ) -> Self {
        let mut positional = false;
        let mut files = Vec::new();
        for value in &values {
            if !positional && value == "--" {
                positional = true;
                continue;
            }
            if !positional && value.as_encoded_bytes().starts_with(b"-") {
                continue;
            }
            let path = PathBuf::from(value);
            files.push(if path.is_absolute() {
                path
            } else {
                working_directory.join(path)
            });
        }
        Self {
            executable,
            working_directory,
            values,
            files,
        }
    }
}
