# Validation and documentation maintenance

[Developer guide](README.md)

Use Python 3.9+ for the documentation/packaging tools and Rust 1.99+ for the application.
The tools use only Python's standard library. From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --bins
python tools/generate_plugin_reference.py --check
python tools/check_docs.py
python -m unittest discover -s tools/tests
```

Install StyLua with Lua 5.4 support, matching CI:

```sh
cargo install stylua --version 2.7.0 --locked --features lua54
```

The `lua54` feature is required: a default Cargo installation supports only Lua 5.1,
so it cannot read the repository's `syntax = "Lua54"` configuration. See
[StyLua's installation instructions](https://github.com/JohnnyMorganz/StyLua/tree/v2.7.0#from-cratesio).

Then run:

```sh
stylua --check --verify lua lua_api plugins examples src/app/tests src/plugins_system/lua_bridge/tests
```

The repository does not require a live desktop, clipboard, native file chooser, or registry
changes to run tests. Tests use temporary stores, fake native services, and Ratatui's test
backend. Lua examples are executed through the actual host API in integration tests. API
coverage checks compare declarations with runtime tables/objects so removed or invented
functions do not survive silently in the reference. Every Lua code fence in the Markdown
documentation is also compiled for syntax; call fragments are not executed as whole programs.

Potentially runaway scripts execute in supervised child processes. Their ignored helper
tests are invoked by parent tests; an ignored helper is not a skipped safety check. The real
Bad Apple frame playback test is separately ignored because it needs locally installed frames.

## Updating a public API

1. Implement and validate behavior at the owning boundary.
2. Update `lua_api/editor.lua`: signature, parameters, returns, options, and lifecycle notes.
3. Add/update the function's example in `tools/generate_plugin_reference.py`.
4. Run `python tools/generate_plugin_reference.py` to refresh generated reference pages.
5. Update the relevant walkthrough, plugin README, and integration tests.
6. Run checks above. Generated pages are committed so readers need no generator to browse them.

The documentation checker validates local Markdown targets and function anchors, API
reference coverage, manifests, and prohibited implementation details in the plugin manual.
It does not crawl the network or promise that external sites remain available.

## Interactive checks before a release

Exercise typing/selection, wide Unicode and combining text, clipboard, mouse drag,
scrollbars, tab overflow, modal focus, unsaved changes, native Open/Save, startup paths,
and terminal restoration. Verify layout-independent shortcuts with the target terminal.
Check terminal-only/SSH behavior and graphical-session fallback separately. Record which
OS/terminal combinations were actually tested; CI compilation is not an interactive test.

On Windows, close a running EXE before rebuilding it. For an independent check build, use
`cargo build --locked --target-dir target/check-build`. Do not terminate a user's editor
just to replace its binary.
