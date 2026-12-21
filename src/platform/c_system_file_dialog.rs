use super::{FileDialog, FileDialogChoice};

pub(crate) struct SystemFileDialog;

impl FileDialog for SystemFileDialog {
    fn choose_open_path(&mut self) -> FileDialogChoice {
        if !graphical_session() {
            return FileDialogChoice::Unavailable;
        }
        match rfd::FileDialog::new()
            .set_title("Open document")
            .pick_file()
        {
            Some(path) => FileDialogChoice::Selected(path),
            None => FileDialogChoice::Cancelled,
        }
    }
    fn choose_save_path(&mut self) -> FileDialogChoice {
        if !graphical_session() {
            return FileDialogChoice::Unavailable;
        }
        // macOS requires native dialogs for console applications to run on the main thread.
        // Run during App request processing without dispatching to a worker thread.
        match rfd::FileDialog::new()
            .set_title("Save document")
            .save_file()
        {
            Some(path) => FileDialogChoice::Selected(path),
            None => FileDialogChoice::Cancelled,
        }
    }
}

fn graphical_session() -> bool {
    if cfg!(target_os = "linux") || cfg!(target_os = "freebsd") {
        has_display(
            std::env::var_os("DISPLAY").as_deref(),
            std::env::var_os("WAYLAND_DISPLAY").as_deref(),
        )
    } else if cfg!(target_os = "macos") || cfg!(windows) {
        std::env::var_os("SSH_CONNECTION").is_none() && std::env::var_os("SSH_TTY").is_none()
    } else {
        true
    }
}

pub(super) fn has_display(
    display: Option<&std::ffi::OsStr>,
    wayland: Option<&std::ffi::OsStr>,
) -> bool {
    display.is_some_and(|value| !value.is_empty()) || wayland.is_some_and(|value| !value.is_empty())
}
