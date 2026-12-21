use std::io;
use std::time::Duration;

use super::terminal_input::TerminalInputEvent;
#[cfg(unix)]
use super::terminal_input::UnixTerminalInput;
#[cfg(not(unix))]
use crossterm::event;
use crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture,
};
#[cfg(unix)]
use crossterm::event::{
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use ratatui::{DefaultTerminal, Frame};

pub struct TerminalSession {
    terminal: DefaultTerminal,
    #[cfg(unix)]
    input: UnixTerminalInput,
}

impl TerminalSession {
    /// Enters the interactive terminal session and enables mouse, paste, and focus reporting.
    ///
    /// # Errors
    /// Returns an initialization or terminal I/O error. Partial setup is restored before returning.
    pub fn enter() -> io::Result<Self> {
        let terminal = match ratatui::try_init() {
            Ok(terminal) => terminal,
            Err(error) => {
                // Initialization may have changed some terminal modes before failing.
                ratatui::restore();
                return Err(error);
            }
        };

        #[cfg(unix)]
        let input = match UnixTerminalInput::new() {
            Ok(input) => input,
            Err(error) => {
                ratatui::restore();
                return Err(error);
            }
        };
        let mut session = Self {
            terminal,
            #[cfg(unix)]
            input,
        };

        execute!(
            session.terminal.backend_mut(),
            EnableMouseCapture,
            EnableBracketedPaste,
            EnableFocusChange,
        )?;

        #[cfg(unix)]
        execute!(
            session.terminal.backend_mut(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                    | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS,
            )
        )?;

        Ok(session)
    }

    /// Draws one frame through the terminal backend.
    ///
    /// # Errors
    /// Returns an error if the terminal frame cannot be drawn or flushed.
    pub fn draw(&mut self, render: impl FnOnce(&mut Frame<'_>)) -> io::Result<()> {
        self.terminal.draw(render)?;
        Ok(())
    }

    pub(crate) fn poll_event(
        &mut self,
        timeout: Duration,
    ) -> io::Result<Option<TerminalInputEvent>> {
        #[cfg(unix)]
        {
            self.input.poll_event(timeout)
        }
        #[cfg(not(unix))]
        {
            if event::poll(timeout)? {
                Ok(Some(event::read()?.into()))
            } else {
                Ok(None)
            }
        }
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        #[cfg(unix)]
        let _ = execute!(self.terminal.backend_mut(), PopKeyboardEnhancementFlags);
        // Attempt each restoration step independently of earlier failures.
        let _ = execute!(self.terminal.backend_mut(), DisableBracketedPaste,);

        let _ = execute!(self.terminal.backend_mut(), DisableFocusChange);

        let _ = execute!(self.terminal.backend_mut(), DisableMouseCapture,);

        let _ = self.terminal.show_cursor();

        ratatui::restore();
    }
}
