# Typed editor configuration

`Configuration` owns a `Settings` value and its `FileSystem`. The schema currently
contains `EditorSettings { line_numbers: bool }`; Serde defaults fill missing fields.
This is independent of the flat plugin-preference store.

Loading is infallible at the service boundary: invalid/unavailable settings use defaults.
The filesystem layer preserves invalid bytes in a sibling `.invalid.<pid>-<counter>.bak`
before replacing them. Failed preservation leaves the original untouched and uses defaults
in memory. A save writes first and updates memory only after success.

The Lua adapter returns a settings copy. The default settings UI is responsible for
applying line-number changes to its current document controls after persistence succeeds.
See [architecture](../../ARCHITECTURE.md) and [developer guide](../../docs/development/README.md).
