# Error Demo

## Purpose and activation

An optional diagnostic plugin, disabled in the release template. Enable it after
`default`, restart, and select the Error Demo tab. Ordinary load succeeds; failures
are triggered deliberately from buttons.

## Modules

- `plugin.lua`: hosted tab, trigger buttons, status feedback, optional startup failure.
- `failures.lua`: named functions that produce reproducible errors and a generated bad chunk.

Separating the trigger UI from failures makes source-file/line diagnostics easier to inspect.

## Scenarios

| Button | Expected behavior |
| --- | --- |
| Runtime error | A named function raises an error; the log contains its available traceback. |
| Syntax error | A generated invalid chunk reports `error_demo/generated_syntax`, a chunk name rather than a source file. |
| Timer error (1s) | A delayed error while the hosted tab remains open. |
| Invalid UI command | A nonexistent node update is rejected after the callback; an originating Lua stack may be unavailable. |
| Lua execution limit | An infinite loop is interrupted by the callback budget; the interface briefly pauses. |
| Still working | A subsequent successful callback updates the label. |

Errors are logged beside the executable in `logs/notepad2.log`; they do not automatically
open an error window. The temporary-directory fallback is documented in
[troubleshooting](../../docs/users/troubleshooting.md).

## Startup failure preference

The manifest declares `fail_on_startup = false`. To test a failed load, open this plugin's
Settings, enable Show default settings, set it true, and restart. The tab will not appear;
Settings > Plugins reports the startup failure. Turn it off there and restart to recover.
The saved key is `error_demo.fail_on_startup`. This is a test feature, not a safe-mode switch.

Disable the plugin after testing. Its tests supervise runaway-code checks in child
processes so a regression in loop interruption cannot hang the whole test runner.
