use super::TerminalInputEvent;
use super::decoding::alt_key;

// The parser neither reads the terminal nor owns session modes.
// One parser handles the complete byte stream, including mouse events and bracketed paste.
pub(crate) struct TerminalDecoder {
    pub(super) decoder: qwertty::SemanticDecoder,
    pub(super) paste: Vec<u8>,
    pub(super) legacy_ss3: bool,
    pub(super) legacy_alt: bool,
}

impl TerminalDecoder {
    pub(crate) fn new() -> Self {
        Self {
            decoder: qwertty::SemanticDecoder::new(),
            paste: Vec::new(),
            legacy_ss3: false,
            legacy_alt: false,
        }
    }

    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Vec<TerminalInputEvent> {
        let mut decoded = self.decoder.feed(bytes);
        // Complete UTF-8 text is immediately available; incomplete escapes, UTF-8 characters,
        // and paste sequences remain buffered until the next read.
        if self.decoder.has_settled_text() {
            decoded.extend(self.decoder.finish());
        }
        self.convert(decoded)
    }

    pub(crate) fn has_pending_escape(&self) -> bool {
        self.legacy_ss3
            || self.decoder.has_pending_lone_escape()
            || matches!(
                self.decoder.pending_bytes(),
                b"\x1b[" | b"\x1b]" | b"\x1bP" | b"\x1b_" | b"\x1b^" | b"\x1bX"
            )
    }

    pub(crate) fn flush_escape(&mut self) -> Vec<TerminalInputEvent> {
        if self.legacy_ss3 {
            self.legacy_ss3 = false;
            return vec![alt_key('O')];
        }
        if let [0x1b, key] = self.decoder.pending_bytes() {
            let key = *key;
            let _ = self.decoder.finish();
            return vec![alt_key(key as char)];
        }
        let event = self.decoder.flush_pending_escape();
        self.convert(event.into_iter().collect())
    }
}
