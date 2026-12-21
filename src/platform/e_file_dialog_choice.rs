use std::path::PathBuf;

pub(crate) enum FileDialogChoice {
    // For Save, the backend has also completed overwrite confirmation.
    Selected(PathBuf),
    Cancelled,
    Unavailable,
}
