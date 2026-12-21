# Troubleshooting

[Handbook](../README.md)

| Symptom | Check |
| --- | --- |
| Empty terminal | Ensure the `default` plugin is installed, valid, and enabled; inspect the startup log. |
| New plugin does not appear | Use one immediate subfolder containing `data.json` and `plugin.lua`; restart. |
| Plugin reports an unavailable API | Enable its provider and place the provider earlier in `init.json`. |
| File opens in a new process | Expected: single-instance forwarding is not implemented. |
| Clipboard unavailable | Check the graphical session, clipboard service, and SSH/display environment. |
| Shortcut does nothing | The terminal/desktop may intercept it; try the corresponding menu action. |
| Native dialog is unavailable | Use the terminal path prompt. Cancellation is different from unavailability. |
| Text wraps or scrolls unexpectedly | Editor buffers scroll horizontally; form fields and labels have separate layout/wrap rules. |
| Icon appears unchanged | Rebuild after closing the running EXE; Explorer may cache icons, and terminal tabs have their own icons. |

## Logs and plugin failures

The normal log is `logs/notepad2.log` beside the EXE, including for Cargo builds under
`target/debug`. A fallback log uses the OS temporary directory under `NOTEPAD2`, with
the process ID in the filename. If neither log opens, startup prints a diagnostic before
entering the interactive terminal and continues.

Plugin startup/metadata errors also appear in Settings → Plugins. Runtime errors in
buttons, timers, commands, and subscriptions are logged with their available Lua traceback.
They do not automatically open a popup or mark the plugin as failed to load. Syntax errors
identify their source line; anonymous functions may be identified by their definition line.
Generated chunks use their supplied chunk name. Deferred UI validation and budget errors
may not retain an originating source line or full traceback.

For a reproducible error test, enable [Error Demo](../../plugins/error_demo/README.md),
restart, and use its buttons. Disable it again when finished. Share relevant log excerpts
and platform/version information in bug reports; remove private paths and document text.

## Recovery boundaries

Lua instruction/time limits interrupt ordinary loops. Native I/O or OS calls can still
block the UI thread. Completed writes and arbitrary shared nested-table mutations cannot
be rolled back. Do not use untrusted plugins. Documents have no crash-recovery journal;
save valuable work regularly.
