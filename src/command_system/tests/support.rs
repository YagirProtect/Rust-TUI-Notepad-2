use crate::clipboard::TextClipboard;
use crate::command_system::CommandSystem;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

pub(crate) fn command_system() -> Rc<RefCell<CommandSystem>> {
    Rc::new(RefCell::new(CommandSystem::editor_defaults().unwrap()))
}

#[derive(Default)]
pub(crate) struct MemoryClipboard {
    pub(crate) text: Option<String>,
    pub(crate) fail_read: bool,
    pub(crate) fail_write: bool,
    pub(crate) reads: usize,
    pub(crate) writes: usize,
}

impl TextClipboard for MemoryClipboard {
    fn read_text(&mut self) -> io::Result<Option<String>> {
        self.reads += 1;
        if self.fail_read {
            return Err(io::Error::other("Clipboard read failed"));
        }
        Ok(self.text.clone())
    }
    fn write_text(&mut self, text: &str) -> io::Result<()> {
        self.writes += 1;
        if self.fail_write {
            return Err(io::Error::other("Clipboard write failed"));
        }
        self.text = Some(text.to_owned());
        Ok(())
    }
}
