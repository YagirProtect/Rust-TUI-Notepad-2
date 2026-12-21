#[cfg(any(unix, test))]
mod c_terminal_decoder;
mod c_terminal_input_event;
#[cfg(any(unix, test))]
mod decoding;

#[cfg(any(unix, test))]
pub(crate) use c_terminal_decoder::TerminalDecoder;
pub(crate) use c_terminal_input_event::TerminalInputEvent;

#[cfg(unix)]
mod c_unix_terminal_input;
#[cfg(unix)]
pub(crate) use c_unix_terminal_input::UnixTerminalInput;

#[cfg(test)]
mod tests;
