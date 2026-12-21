use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

use super::{TerminalDecoder, TerminalInputEvent};

// The sole /dev/tty reader. crossterm still owns raw mode and rendering,
// but Unix no longer uses its event::read/poll functions.
pub(crate) struct UnixTerminalInput {
    terminal: File,
    decoder: TerminalDecoder,
    pending: VecDeque<TerminalInputEvent>,
    escape_started: Option<Instant>,
    size: (u16, u16),
}

impl UnixTerminalInput {
    pub(crate) fn new() -> io::Result<Self> {
        Ok(Self {
            terminal: OpenOptions::new().read(true).open("/dev/tty")?,
            decoder: TerminalDecoder::new(),
            pending: VecDeque::new(),
            escape_started: None,
            size: crossterm::terminal::size()?,
        })
    }

    pub(crate) fn poll_event(
        &mut self,
        timeout: Duration,
    ) -> io::Result<Option<TerminalInputEvent>> {
        const ESCAPE_DELAY: Duration = Duration::from_millis(30);
        let started = Instant::now();
        loop {
            let size = crossterm::terminal::size()?;
            if size != self.size {
                self.size = size;
                return Ok(Some(crossterm::event::Event::Resize(size.0, size.1).into()));
            }
            if let Some(event) = self.pending.pop_front() {
                return Ok(Some(event));
            }
            if self
                .escape_started
                .is_some_and(|time| time.elapsed() >= ESCAPE_DELAY)
            {
                self.pending.extend(self.decoder.flush_escape());
                self.escape_started = None;
                if let Some(event) = self.pending.pop_front() {
                    return Ok(Some(event));
                }
            }
            let mut wait = timeout
                .saturating_sub(started.elapsed())
                .min(Duration::from_millis(50));
            if let Some(time) = self.escape_started {
                wait = wait.min(ESCAPE_DELAY.saturating_sub(time.elapsed()));
            }
            if readable(&self.terminal, wait)? {
                let mut bytes = [0u8; 8192];
                let count = match self.terminal.read(&mut bytes) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    result => result?,
                };
                if count == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "Terminal input closed",
                    ));
                }
                self.pending.extend(self.decoder.feed(&bytes[..count]));
                if self.decoder.has_pending_escape() {
                    self.escape_started.get_or_insert_with(Instant::now);
                } else {
                    self.escape_started = None;
                }
                if let Some(event) = self.pending.pop_front() {
                    return Ok(Some(event));
                }
            }
            if started.elapsed() >= timeout {
                return Ok(None);
            }
        }
    }
}

fn readable(terminal: &File, timeout: Duration) -> io::Result<bool> {
    let mut descriptor = libc::pollfd {
        fd: terminal.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let millis = timeout.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as i32;
    // SAFETY: descriptor points to one valid pollfd, and the File lives until
    // the call returns. poll does not take ownership of the file descriptor.
    let result = unsafe { libc::poll(&mut descriptor, 1, millis) };
    if result < 0 {
        let error = io::Error::last_os_error();
        return if error.kind() == io::ErrorKind::Interrupted {
            Ok(false)
        } else {
            Err(error)
        };
    }
    if descriptor.revents & libc::POLLIN != 0 {
        return Ok(true);
    }
    if descriptor.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Terminal input disconnected",
        ));
    }
    Ok(false)
}
