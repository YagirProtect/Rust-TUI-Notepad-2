mod c_system_file_dialog;
mod e_file_dialog_choice;
mod file_opening;
pub(crate) mod keyboard;
mod t_file_dialog;
pub(crate) use c_system_file_dialog::SystemFileDialog;
pub(crate) use e_file_dialog_choice::FileDialogChoice;
pub(crate) use file_opening::open_file;
pub(crate) use t_file_dialog::FileDialog;

#[cfg(test)]
mod tests;

#[cfg(windows)]
mod windows;

#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod desktop;
