use std::io;

use super::TextClipboard;

// Initialize on first use and retain until exit to preserve clipboard ownership
// on Linux. An unavailable clipboard must not prevent application startup.
#[derive(Default)]
pub(crate) struct SystemClipboard {
    clipboard: Option<arboard::Clipboard>,
}

impl SystemClipboard {
    fn clipboard(&mut self) -> io::Result<&mut arboard::Clipboard> {
        match &mut self.clipboard {
            Some(clipboard) => Ok(clipboard),
            slot @ None => Ok(slot.insert(arboard::Clipboard::new().map_err(io::Error::other)?)),
        }
    }
}

impl TextClipboard for SystemClipboard {
    fn read_text(&mut self) -> io::Result<Option<String>> {
        match self.clipboard()?.get_text() {
            Ok(text) => Ok(Some(text)),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(error) => Err(io::Error::other(error)),
        }
    }

    fn write_text(&mut self, text: &str) -> io::Result<()> {
        self.clipboard()?.set_text(text).map_err(io::Error::other)
    }
}
