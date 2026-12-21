# Lua types and options

[API index](README.md) · [Functions](reference.md)

Generated from the public contracts. `?` means optional; `|` denotes alternatives. An inherited
type also accepts fields of its base type. Omitted values follow the notes/defaults below.

## `TextInputOptions: UiNodeOptions`

- `value? string`
- `multiline? boolean Preserve LF/tab characters and enable vertical navigation. Default false.`
- `select_on_focus? boolean Select all text when the field receives focus.`
- `on_change? fun(value:string) Draft changes; not necessarily valid or saved.`
- `on_cancel? fun() Called after restoring the committed value on Esc.`
- `on_key? fun(key:string, text:string|nil):boolean|nil Return true to consume a key before default editing.`

## `TextInput`

- `root integer`

## `EditorInput`

- `view integer`
- `document_id integer`
- `version integer`
- `kind 'text'|'enter'|'backspace'`
- `text? string One input character for kind='text'.`
- `anchor integer Unicode character offset starting at 0.`
- `head integer`
- `selection_start integer`
- `selection_end integer Exclusive end.`
- `line_before string Text from the start of the selection's first line to selection_start.`
- `line_after string Text from selection_end to the end of the selection's last line.`

## `TextEdit`

- `start integer Unicode character offset starting at 0.`
- `end integer Exclusive end; start=end inserts text.`
- `text string Replacement text; empty text deletes the range.`

## `EditorInputChange`

- `edits? TextEdit[] Sequential edits applied as one Undo transaction.`
- `anchor integer Selection anchor in the resulting document.`
- `head integer Selection head in the resulting document.`

## `DocumentEvent`

- `kind 'opened'|'changed'|'path_changed'|'closed'`
- `document_id integer`
- `version integer`
- `path? string`
- `read_only boolean`

## `DocumentSnapshot`

- `document_id integer`
- `version integer`
- `text string UTF-8 text with LF line breaks, including unsaved changes.`

## `EditorDocuments`

API object; see its methods in the [function reference](reference.md).

## `DocumentMatch`

- `start integer Unicode character offset starting at 0.`
- `end integer Exclusive end.`

## `DocumentSearchResult`

- `document_id integer`
- `version integer`
- `matches DocumentMatch[] Nonoverlapping literal matches in document order.`

## `ReplaceResult`

- `document_id integer`
- `version integer Version after the replacement.`
- `count integer Number of original matches processed; inserted text is not searched again.`
- `position integer Character offset after the first replacement.`

## `FindDialog`

- `window integer`
- `close fun()`
- `is_open fun():boolean`

## `TextDecoration`

- `start integer Unicode character offset starting at 0, including line breaks.`
- `end integer Exclusive end offset.`
- `foreground UiColor`

## `SyntaxPluginApi`

API object; see its methods in the [function reference](reference.md).

## `SyntaxAnalysis`

- `document_id integer`
- `version integer`
- `language string`
- `text string`
- `spans table[] Lexical spans with start, end and kind; shared for read-only use.`

## `EditorState`

- `view integer`
- `document_id integer`
- `path? string`
- `dirty boolean`
- `version integer`
- `line integer Line number starting at 1.`
- `column integer Character column starting at 1; not terminal cell width.`
- `position integer Character offset starting at 0; line breaks count as one character.`
- `anchor integer Selection anchor, same units as position.`
- `selected_characters integer`
- `characters integer`
- `lines integer`
- `read_only boolean`

## `StatusItemOptions`

- `text string`
- `width? integer|'fill' Defaults to text width plus two padding cells.`
- `style? UiStyle`

## `StatusItem`

- `root integer`
- `label integer`

## `StatusBar`

- `root integer`

## `EditorConfig`

API object; see its methods in the [function reference](reference.md).

## `EditorSettings`

- `line_numbers boolean`

## `ApplicationSettings`

- `editor EditorSettings`

```lua
---@alias PreferenceValue string|number|boolean
```

## `PluginPreferences`

API object; see its methods in the [function reference](reference.md).

## `PluginInfo`

- `folder string Stable plugin ID from its folder name.`
- `name string`
- `version string`
- `description string At most 255 Unicode characters.`
- `enabled boolean Configured for the next start.`
- `loaded boolean Loaded at this start; unchanged by toggling enabled.`
- `error? string Metadata or startup error; other plugins continue loading.`
- `restart_required boolean`
- `order integer One-based position in the configured load order, including disabled plugins.`

## `PluginSetting`

- `key string Key relative to the plugin's folder prefix.`
- `value PreferenceValue`
- `default? PreferenceValue nil when the manifest does not declare a default.`
- `kind 'boolean'|'integer'|'number'|'string'`

## `PluginsApi`

API object; see its methods in the [function reference](reference.md).

```lua
---@alias UiColor integer|'default'|{ r: integer, g: integer, b: integer }
```

```lua
---@alias UiSize integer|'auto'|'fill'
```

## `UiStyle`

- `foreground? UiColor`
- `background? UiColor`
- `selection_foreground? UiColor`
- `selection_background? UiColor`
- `bold? boolean`
- `align? 'left'|'center'|'right'`
- `vertical_align? 'top'|'center'|'bottom'`

## `UiLayoutOptions`

- `width? UiSize`
- `height? UiSize`
- `gap? integer`
- `position? { x: integer, y: integer } Absolute position relative to parent bounds; excludes the node from Row/Column flow.`
- `anchor? integer Anchor node ID; mutually exclusive with position.`
- `placement? 'below_start'|'above_start'`

## `UiNodeOptions: UiLayoutOptions`

- `parent? integer`
- `region? 'top'|'bottom'|'left'|'right'|'center'`
- `root? boolean Use the terminal root; mutually exclusive with parent/region.`
- `z_index? integer Sibling paint order, default 0; equal values preserve creation order.`
- `style? UiStyle`

## `UiEditorOptions: UiNodeOptions`

- `document_id? integer`
- `line_numbers? boolean Show a fixed line-number gutter; default false.`
- `generated? boolean Create a read-only transient document with no Undo; mutually exclusive with document_id.`

## `UiCheckboxOptions: UiNodeOptions`

- `text string`
- `checked? boolean Default false.`

## `UiCheckbox`

- `root integer Button node ID; use it for layout/style/visibility.`

## `UiButtonOptions: UiNodeOptions`

- `draggable? boolean Emit pointer drag events after movement; a simple click still invokes callback.`

## `UiTextOptions: UiNodeOptions`

- `wrap? boolean Wrap text within the allocated width; default false.`

## `UiScrollbarOptions: UiNodeOptions`

- `target integer`
- `orientation 'vertical'|'horizontal'`
- `auto_hide? boolean`

## `UiPopupOptions: UiLayoutOptions`

- `z_index? integer Default 1000.`
- `style? UiStyle Panel style; background is opaque by default.`
- `backdrop_style? UiStyle Fullscreen backdrop; transparent by default.`

## `UiDialogOptions`

- `width? UiSize Default 48.`
- `height? UiSize Default 'auto'.`
- `gap? integer`
- `position? { x: integer, y: integer } Default: centered in the terminal.`
- `z_index? integer Order within the dialog layer; default 0.`
- `style? UiStyle Panel style; opaque background by default.`
- `backdrop_style? UiStyle Fullscreen input capture; transparent by default.`
- `backdrop_dim? integer Darkens existing content by 0..100 percent; default 50. Exact for RGB colors; terminal palette text uses DIM.`

## `UiMessageButton`

- `id string Stable nonempty result ID, unique within this window.`
- `text string`
- `style? UiStyle`

## `UiWindowOptions: UiDialogOptions`

- `title? string Optional title above the content area.`
- `closable? boolean Show the close button; default true. Closing through it invokes on_cancel.`
- `draggable? boolean Allow dragging the title bar with the left mouse button; default true.`
- `header_style? UiStyle Title bar background and foreground.`
- `close_style? UiStyle Close button style; hover/pressed colors apply normally.`
- `title_style? UiStyle`
- `padding? integer Content padding on all sides in terminal cells; default 1.`
- `gap? integer Gap between controls in the content area.`

## `UiMessageBoxOptions: UiWindowOptions`

- `title string`
- `text string Wrapped message text.`
- `buttons UiMessageButton[] At least one button.`
- `cancel? string Escape result; must match a button ID. Default 'cancel'.`
- `button_style? UiStyle Default style for all buttons.`

## `GeneratedEditor`

- `view integer Editor node ID.`

## `UiTab`

- `content integer Read-only ID of this tab's content container; valid until remove/destroy.`

## `UiTabsOptions: UiNodeOptions`

- `bar_style? UiStyle`
- `tab_style? UiStyle Default header style for all tabs.`
- `active_tab_style? UiStyle Overrides header style on the active tab.`
- `content_style? UiStyle Inherited style of the content area.`
- `tab_gap? integer Gap between headers, default 1. Root gap is always 0.`
- `on_select? fun(tab:UiTab|nil) Selection changed; nil when the last tab is removed.`
- `on_close? fun(tab:UiTab) Close request; call remove explicitly after confirmation. Without a callback close removes the tab.`
- `on_reorder? fun(tab:UiTab,from:integer,to:integer) One-based indices; mouse and programmatic reordering.`

## `UiTabOptions`

- `title string`
- `select? boolean Select after adding; default true. The first tab is always selected.`
- `closable? boolean Show the close button and allow close requests; default true.`
- `style? UiStyle Overrides the shared tab style.`
- `active_style? UiStyle Overrides the shared active tab style.`
- `content_style? UiStyle Overrides inherited content style.`
- `on_close? fun(tab:UiTab) Overrides the control's close request callback.`

## `UiTabs`

- `root integer Read-only root column ID.`
- `bar integer Read-only header row ID.`
- `content integer Read-only content deck ID; add content through add().`

## `DocumentTabs`

API object; see its methods in the [function reference](reference.md).

## `HostedTab: UiTab`

API object; see its methods in the [function reference](reference.md).

## `DefaultPluginApi`

- `status_bar StatusBar`

## `HostedTabOptions: UiTabOptions`

- `on_close? fun(tab:HostedTab):boolean|nil Called before removal; false vetoes closing.`

## `UiLayoutSnapshot`

- `x integer`
- `y integer`
- `width integer`
- `height integer`
- `viewport_x integer`
- `viewport_y integer`
- `viewport_width integer`
- `viewport_height integer`

## `ApplicationApi`

- `executable string Native encoded executable path.`
- `working_directory string Original launch directory, before application initialization.`
