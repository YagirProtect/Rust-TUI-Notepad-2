# Bad Apple: generated-output plugin example

## What this demonstrates

A real-time ASCII animation hosted in a tab created by another plugin. This example uses
only the public Lua API: `default.create_tab`, a generated editor, monotonic time,
completion callbacks, timers, and explicit resource cleanup. It is not an installed
feature and has no active video-player integration or plugin settings.

## Install

1. Copy this folder to the application's `plugins/bad_apple` directory.
2. Ensure `default` is enabled earlier in `plugins/init.json`.
3. Obtain frames separately, then enable `bad_apple` and restart.

The optional downloader runs from the installed folder:

```powershell
powershell -File plugins/bad_apple/download_frames.ps1
```

It downloads a pinned revision of the frame source, validates frame names/count/byte
length, and concatenates them into `frames.txt`. A standalone Lua interpreter is not
needed. The downloader requires network access; normal playback does not. Frames and
media are not shipped in source/release archives. Review [third-party notices](../../../THIRD_PARTY.md).

## Files and frame format

- `plugin.lua`: playback state, host tab, frame selection, output updates, and teardown.
- `data.json`: example name/version/description.
- `download_frames.ps1`: optional frame preparation tool.
- `frames.txt`: local downloaded data, ignored by Git.

Frames contain 96 ASCII columns and 36 LF-terminated rows: 3,492 bytes per frame.
Playback targets 30 FPS. The frame file must be nonempty and its size divisible by
that byte count. Resource paths resolve against the installed application root,
not the directory from which a user launched the editor.

## Scheduling and ownership

Elapsed monotonic time selects a frame; late updates can skip frames instead of making
an ever-growing queue. Only one generated-text update is pending at a time. Its completion
callback schedules the next timer. The generated buffer is read-only and keeps only its
latest frame, without a per-frame Undo history or dirty-file prompts.

Closing the hosted tab stops playback and closes the frame file once. Read errors also
stop and close it. Missing frames produce an instructional tab; malformed frame layout
fails the plugin load with a contextual error. Scheduled callbacks check tab lifetime.

## Opening an external companion file

The entry script contains an intentionally **commented-out** `editor.open_file` example.
It explains how another feature could launch a user-supplied companion file through its
OS-associated application. ASCII playback never executes that block. No MP4 is supplied,
required, or automatically launched. The general `editor.open_file` API remains available
for plugins that need it.

Source of converted frames: [trung-kieen/bad-apple-ascii](https://github.com/trung-kieen/bad-apple-ascii).
Availability of a download is not a grant of rights to the original animation/music.
