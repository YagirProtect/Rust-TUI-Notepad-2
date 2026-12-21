# Editing documents

[Handbook](../README.md) · [Settings](settings.md)

## Documents and tabs

File → New creates a fresh document in a new tab. The title uses the filename or
`Untitled N`; `*` means the contents differ from the last saved text. Undo back to
the saved content clears the marker. Each view keeps its cursor, selection, and scroll.

Click a tab to select it. Drag its title to reorder. The wheel scrolls the tab strip;
the overflow button lists tabs that do not fit. A partly visible tab is clipped.
Use its cross or the middle mouse button to request closing. Closing the last document
creates an empty tab. Dirty documents offer Save / Don't Save / Cancel.

## Keyboard reference

These bindings belong to the shipped default interface and initial command set.
Plugins can register other commands and bindings.

| Shortcut | Action |
| --- | --- |
| Ctrl+N / Ctrl+O | New / Open |
| Ctrl+S / Ctrl+Shift+S | Save / Save As |
| Ctrl+A | Select All |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / Cut / Paste |
| Ctrl+Z | Undo |
| Ctrl+Y or Ctrl+Shift+Z | Redo |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous document tab |
| Ctrl+F / Ctrl+H | Find / Replace |
| Arrows / Shift+Arrows | Move / extend selection |
| Esc | Cancel a focused field or window; otherwise request exit |

Control-based shortcuts are used on macOS as well; a native Command-key keymap is not
shipped. Terminal interception can prevent delivery of a shortcut. Base-layout key
metadata is preferred for layout-independent bindings; legacy fallback coverage is limited.

## Selection and scrolling

Drag to select text, Shift+Arrow to extend, or double-click a word. Cut and either
deletion key remove a selected range before deleting individual characters. Clipboard
availability depends on the desktop session. A clipboard error leaves document text intact.

Vertical/horizontal scrollbars appear when needed and share space with the editor.
Scrolling does not move the selection. Typing or moving the caret brings it back into view.
Tabs are displayed at four-cell stops. Character positions and terminal cell widths
are different for tabs, combining text, and wide characters.

## Find and Replace

Find and Replace are separate draggable windows. Their query/replacement fields accept
multiple lines: Enter and Shift+Enter insert line breaks. F3 selects the next match;
Shift+F3 selects the previous match. Use the Next/Previous buttons if a terminal intercepts
those keys. Match case is optional. Searches are literal text, not regular expressions.
Replace and Replace All operate on the selected document/version and support Undo.

## Saving and exit

Save uses the known file path; unnamed files ask for one. Save As selects another path.
Native dialogs handle overwrite confirmation; manual fallback paths refuse overwriting
an existing file. Read/write errors and cancellation preserve the open document.
Files are read as UTF-8; line endings are normalized to LF and saved as LF.
Encoding detection, binary-file editing, crash recovery, external-file watching,
autosave, and session restoration are not implemented.

File → Exit or unhandled Esc checks every ordinary document. A cancellation or save
failure stops exit. Generated output tabs are read-only and do not require saving.
