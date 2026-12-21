# Code style

[Developer guide](README.md) · [Contributing](../../CONTRIBUTING.md)

## Priorities

Readability, explicit ownership, and correct responsibility boundaries take priority
over compressed expressions or speculative generality. Follow the general
[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) and Rust API
conventions in the context of an application. Chromium-specific crate layout, async,
threading, and test-framework rules do not apply to this Cargo project.

## Rust

- Run `cargo fmt`; keep normal code within its formatting rules.
- Use `snake_case` modules/functions, `UpperCamelCase` types, and descriptive names.
- Retain the project's file convention: `c_` for type-definition files, `e_` for enums,
  and `t_` for traits. A `mod.rs` declares/re-exports modules; implementations live in leaf files.
- Keep runtime code and tests in separate files, normally under `tests/`.
- Imports should refer to one module per `use`. Import types instead of repeating long
  implementation paths. Qualify free functions with their module where it improves context.
- Prefer borrows to deep copies. `Rc`/`RefCell` at the Lua boundary are justified by deferred
  callbacks; do not replace them with a monolithic shared application object.
- Prefer `&str`, `&[T]`, and `Option<&T>` for borrowed inputs where practical. Do not require
  callers to hold a particular smart-pointer type when a borrow suffices.
- Use `Result` for recoverable failure, `Option` for an expected absence, and a plain return
  type when no error can escape. Error types implement `Display` and `Error`; preserve sources.
- Prefer pattern matching to check-then-unwrap. Internal `expect` must explain an invariant;
  external input is validated before mutation. Tests may use `unwrap` to fail immediately.
- Use meaningful enums instead of opaque mode booleans. Use named fields for persistent
  tuples that require remembering `.0`/`.1`. Simple local pairs and newtypes remain appropriate.
- Keep short iterator chains where they clarify intent. Use a loop for complex branching,
  external-state mutation, or cleanup. Avoid chains that merely hide imperative work.
- Mark guards and important/pure returned values `#[must_use]`. Document error/panic modes
  and non-obvious units, bounds, ownership, and ordering in public APIs.
- Use standard traits and derives when their semantics fit; do not create traits solely to
  split an inherent implementation into files. Avoid new abstractions without a concrete use.
- Each unsafe block needs a `SAFETY:` argument explaining pointer validity, lifetime, and
  OS preconditions. Keep it in platform adapters, separated from editor business logic.

Clippy's configured checks include unused result wrappers, missing error/panic docs, and
must-use candidates. Do not silence warnings to make a mechanical refactor pass.

## Lua

- Lua 5.4, four spaces, width 100, StyLua; see `.stylua.toml`.
- Use local variables/functions/modules. Intentional public APIs use `editor.plugins.export`.
- Use stable plugin-prefixed command/preference names and explicit provider requirements.
- Honor dot/colon method contracts. Do not invent a generic wrapper around all editor calls.
- Keep data/model updates separate from UI construction and persistence. Larger plugins
  split controller, analysis, preferences, settings UI, and data definitions by responsibility.
- Check document identity/version in delayed work and check feature lifetime in recurring timers.
- Avoid synchronous long loops, excessive document copies, implicit globals, and OS side effects
  at load time unless that is the explicit feature behavior.

## Comments and documentation

Write comments and documentation in English. Explain why a check, copy, ordering rule, or
cleanup is necessary. Do not translate obvious syntax into prose on every line. Use `///`
for Rust API contracts and `//!` for module responsibilities. Record coordinate units and
invalidation rules near their contracts. Keep plugin tutorials independent of Rust details.
When behavior changes, update the canonical manual instead of adding contradictory notes.
