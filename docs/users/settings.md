# Settings and plugins

[Handbook](../README.md)

Open File → Settings. The Editor page currently controls line numbers. Changes are
saved automatically and update existing and subsequently created document controls.
The default application does not offer an OS default-file-association button.

The Plugins page lists discovered plugin folders, including disabled or failed plugins.
Each entry has a name, description, activation checkbox, settings button, and load-order
arrows. Alternating backgrounds separate entries; long lists are paginated.

## Activation and order

Check/uncheck a plugin or move it using the arrows, then restart. The checkbox describes
the next launch, not hot loading. Providers must load before consumers:

1. `default` supplies document tabs and a status bar.
2. `syntax` supplies language selection, analysis, highlighting, and typing assistance.
3. `syntax_delimiters` adds colored delimiters and can reuse syntax analysis.

Error Demo is disabled in the release template. Bad Apple is an optional example under
`examples/plugins/bad_apple`; install it separately to run it.
The delimiter plugin still needs the installed `syntax` folder's modules even if the
syntax plugin itself is disabled. See the individual [plugin READMEs](../../plugins/README.md).

Deleting a plugin folder does not block startup. Its old initialization entry is skipped;
the next activation/order save persists the normalized list. Unlisted folders remain disabled.

## Plugin preferences

A manifest declares default scalar settings. The plugin's Settings window normally
shows only saved values that differ from defaults. **Show default settings** reveals
defaults for editing. Reset removes an override rather than writing another copy of
the default. Custom plugin settings windows may provide richer controls.

Preferences use flat names such as `syntax_delimiters.palette`; dots are part of the
key, not nested JSON objects. A preference may be a string, boolean, integer, or finite
number. Editing preferences can apply immediately if the plugin observes changes;
activation/order always needs a restart.

Invalid settings JSON is backed up as `.invalid.<pid>-<counter>.bak` before defaults
replace it. If backup/writing fails, the original is preserved and defaults are used
in memory. Settings write failures are reported and do not update the saved choice.
