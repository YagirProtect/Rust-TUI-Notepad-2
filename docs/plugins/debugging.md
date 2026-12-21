# Debugging a plugin

[Plugin manual](README.md) · [Error Demo](../../plugins/error_demo/README.md)

1. Install the plugin folder and enable it after its providers.
2. Restart to execute changed files; modules are cached for that runtime.
3. Check Settings → Plugins for startup/metadata errors.
4. Reproduce one action and inspect `logs/notepad2.log` beside the running executable.
5. Fix the reported source/chunk line and restart before testing again.

Ordinary runtime errors include the available Lua traceback; named functions may show
their names, anonymous callbacks their definition line. Syntax errors identify the source
line. Deferred UI rejection may have no originating Lua stack, and a budget error currently
does not retain a complete traceback. Do not assume every error is visible in a popup.

Runtime callback errors are logged, while healthy callbacks continue. The failed callback's
queued effects may be discarded: a label update immediately before `error(...)` is not a
reliable diagnostic. `print` is not redirected into a plugin console and may interfere
with terminal rendering. There is no public `editor.log` API yet. Use contextual error
messages, user-visible error windows for recoverable actions, and small reproducible tests.

The optional Error Demo has buttons for ordinary errors, generated syntax errors, timers,
UI rejection, and the Lua execution limit. It also has a disabled-by-default startup
failure preference to test the plugin list's failed-load state.

## Common mistakes

- Using `#text` as a Unicode document offset.
- Passing a document ID where a view or subscription-owner ID is required.
- Decorating/replacing text using a stale version.
- Creating controls in a later callback without an explicit parent.
- Calling a controller's dot-style method with `:` or vice versa.
- Requiring a provider before it has loaded, or mutating another provider's read-only data.
- Recursively scheduling work after its window/tab has closed.
- Treating an asynchronous request's return as the final result.
- Loading the IDE declaration file as executable plugin code.
