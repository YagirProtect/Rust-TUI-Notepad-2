# Contributing

Start with the [developer guide](docs/development/README.md) and [code style](docs/development/code-style.md).
For Lua extensions, use the separate [plugin manual](docs/plugins/README.md).

1. Describe the problem and the observable behavior being changed.
2. Keep changes within their owning subsystem. Update consumers when moving responsibility.
3. Put tests in separate test modules. Cover behavioral boundaries, errors, and lifetimes.
4. Update the public API declarations and manual when changing a plugin-facing contract.
5. Run the [validation commands](docs/development/testing.md), including documentation checks.
6. Describe what changed, how it was verified, and any platform checks still needed.

Do not commit generated settings, logs, downloaded media, IDE state, or build outputs.
Do not silently change file encodings, line-ending policy, plugin activation, or user defaults.
Contributions to this project are submitted under its MIT License; preserve applicable
third-party notices. No external service, publishing, or registry access is required by tests.
