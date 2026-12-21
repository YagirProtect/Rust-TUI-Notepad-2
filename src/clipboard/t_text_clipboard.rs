use std::io;

pub(crate) trait TextClipboard {
    fn read_text(&mut self) -> io::Result<Option<String>>;
    fn write_text(&mut self, text: &str) -> io::Result<()>;
}
