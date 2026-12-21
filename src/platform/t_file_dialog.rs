use super::FileDialogChoice;

pub(crate) trait FileDialog {
    fn choose_save_path(&mut self) -> FileDialogChoice;
    fn choose_open_path(&mut self) -> FileDialogChoice;
}
