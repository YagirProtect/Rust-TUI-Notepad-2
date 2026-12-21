# Terminal input

`TerminalSession` owns raw mode, alternate screen, drawing, and restoration. This module
owns byte input/decoding and optional base-layout-key metadata.

- `c_terminal_input_event.rs`: neutral wrapper around a crossterm event plus base-key data.
- `c_terminal_decoder.rs`: qwertty streaming decoder, paste accumulation, Escape ambiguity.
- `decoding.rs`: protocol-event conversion into the wrapper.
- `c_unix_terminal_input.rs`: Unix terminal polling, resize checks, and Escape timeout.

Unix uses one byte reader, avoiding competing consumers on the terminal descriptor. Crossterm
still controls modes and drawing; Windows uses its native event path with OS layout fallback.
Exact shortcut chords precede base-layout alternatives, and the original text event is retained.
The legacy fallback only covers standard RU/UA mappings; terminals may intercept shortcuts.

Decoder tests exercise split sequences, paste, enhanced keys, and Escape behavior. Compilation
and fake-event tests do not replace interactive checks on each terminal/OS. See
[validation](../../../docs/development/testing.md).
