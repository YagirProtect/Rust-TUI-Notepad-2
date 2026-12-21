---@meta

-- IDE API declarations. Do not execute this file or load it through require.
-- The host supplies editor automatically when a plugin starts.

editor = {}

---@class TextInputOptions: UiNodeOptions
---@field value? string
---@field multiline? boolean Preserve LF/tab characters and enable vertical navigation. Default false.
---@field select_on_focus? boolean Select all text when the field receives focus.
---@field on_change? fun(value:string) Draft changes; not necessarily valid or saved.
---@field on_cancel? fun() Called after restoring the committed value on Esc.
---@field on_key? fun(key:string, text:string|nil):boolean|nil Return true to consume a key before default editing.

---@class TextInput
---@field root integer
local TextInput = {}
---@return string
function TextInput:get_value() end
--- Replaces the draft and committed value without calling on_change/on_submit.
---@param value string
function TextInput:set_value(value) end
--- Select the whole draft without changing its value or calling on_change.
function TextInput:select_all() end
--- Submit a changed draft. False from on_submit keeps it uncommitted.
---@return boolean accepted
function TextInput:commit() end
--- Restore the last committed value and notify on_change/on_cancel.
function TextInput:cancel() end

--- Reusable form field inside a window. Click or Tab to focus.
--- Supports Unicode, Ctrl+A, selection with Shift, paste and horizontal scrolling.
--- Single-line Enter or blur submits. Multiline Enter/Ctrl+Enter/Alt+Enter inserts a line break; blur submits.
--- Esc cancels editing before a later Esc closes the window. Double-click selects a word.
--- The field has UI state and does not create a editable document or Undo history.
---@param options? TextInputOptions
---@param on_submit? fun(value:string):boolean|nil Return false to reject saving the draft.
---@return TextInput
function editor.text_input(options, on_submit) end

--- Low-level form-field node. Prefer text_input unless implementing a custom field controller.
--- The callback receives key events; it must update the displayed draft/selection explicitly.
---@param text string
---@param options TextInputOptions
---@param callback fun(key:string,text:string|nil)
---@return integer id
function editor.create_text_input(text, options, callback) end

--- Replaces a low-level field's text and zero-based scalar cursor/anchor positions.
--- Rejects out-of-bounds positions and characters not allowed by multiline mode.
---@param id integer
---@param text string
---@param cursor integer
---@param anchor integer
---@param multiline? boolean
function editor.set_text_input(id, text, cursor, anchor, multiline) end

---@class EditorInput
---@field view integer
---@field document_id integer
---@field version integer
---@field kind 'text'|'enter'|'backspace'
---@field text? string One input character for kind='text'.
---@field anchor integer Unicode character offset starting at 0.
---@field head integer
---@field selection_start integer
---@field selection_end integer Exclusive end.
---@field line_before string Text from the start of the selection's first line to selection_start.
---@field line_after string Text from selection_end to the end of the selection's last line.

---@class TextEdit
---@field start integer Unicode character offset starting at 0.
---@field end integer Exclusive end; start=end inserts text.
---@field text string Replacement text; empty text deletes the range.

---@class EditorInputChange
---@field edits? TextEdit[] Sequential edits applied as one Undo transaction.
---@field anchor integer Selection anchor in the resulting document.
---@field head integer Selection head in the resulting document.

--- Transforms input before ordinary editor handling, after shortcuts and modal UI.
--- Return nil to pass input through, or edits and the resulting cursor/selection.
--- One handler per owner. Owners run by ascending node ID; first proposal wins.
--- Invalid proposals and callback errors fall back to ordinary input.
--- Paste, navigation, modified keys, modal fields and generated editors bypass this hook.
--- Removing owner unsubscribes; nil callback unsubscribes explicitly.
---@param owner integer
---@param callback? fun(input:EditorInput):EditorInputChange|nil
function editor.on_editor_input(owner, callback) end

---@class DocumentEvent
---@field kind 'opened'|'changed'|'path_changed'|'closed'
---@field document_id integer
---@field version integer
---@field path? string
---@field read_only boolean

---@class DocumentSnapshot
---@field document_id integer
---@field version integer
---@field text string UTF-8 text with LF line breaks, including unsaved changes.

---@class EditorDocuments
local Documents = {}

--- Initial opened events for existing documents, then lifecycle/version/path changes.
--- One watcher per owner. Removing owner unsubscribes; nil callback unsubscribes explicitly.
--- Multiple edits in one UI update may be combined into one notification of the latest version.
---@param owner integer UI node owning this subscription.
---@param callback? fun(event:DocumentEvent)
function Documents.watch(owner, callback) end

--- Queues a consistent snapshot of the current document version, delivered during a UI update.
--- Callback is released if owner is removed; a closed document produces nil and an error string.
---@param owner integer
---@param document_id integer
---@param callback fun(snapshot:DocumentSnapshot|nil, error:string|nil)
function Documents.read(owner, document_id, callback) end

---@class DocumentMatch
---@field start integer Unicode character offset starting at 0.
---@field end integer Exclusive end.

---@class DocumentSearchResult
---@field document_id integer
---@field version integer
---@field matches DocumentMatch[] Nonoverlapping literal matches in document order.

--- Queues a literal search without copying the whole document to Lua. Empty query has no matches.
--- Case-insensitive matching compares Unicode lowercase characters; this is not regex or full case folding.
--- Removing owner releases the callback; a closed document produces nil and an error.
---@param owner integer
---@param document_id integer
---@param query string
---@param match_case boolean
---@param callback fun(result:DocumentSearchResult|nil, error:string|nil)
function Documents.find(owner, document_id, query, match_case, callback) end

---@class ReplaceResult
---@field document_id integer
---@field version integer Version after the replacement.
---@field count integer Number of original matches processed; inserted text is not searched again.
---@field position integer Character offset after the first replacement.

--- Replace one exact match (range) or all literal matches (no range) in one Undo transaction.
--- Rejects stale versions, closed editors/owners and read-only documents before making changes.
--- LF, CRLF and CR in query/replacement are normalized to LF. Empty replacement deletes matches.
--- Removing owner discards a queued request and its callback.
---@param options {owner:integer,view:integer,document_id:integer,version:integer,query:string,replacement:string,match_case:boolean,range?:DocumentMatch}
---@param callback fun(result:ReplaceResult|nil, error:string|nil)
function Documents.replace(options, callback) end

--- Return word boundaries in Unicode character offsets. Punctuation/whitespace are separate groups.
---@param text string
---@param position integer
---@return integer start
---@return integer end_exclusive
function editor.word_range(text, position) end

--- Select and reveal a range in a visible editor, without modifying text or Undo history.
--- Requests with closed owners/views, outdated versions or invalid offsets are ignored.
---@param options {owner:integer,view:integer,document_id:integer,version:integer,anchor:integer,head:integer}
function editor.set_selection(options) end

---@class FindDialog
---@field window integer
---@field close fun()
---@field is_open fun():boolean

--- Draggable Find window with a multiline query. Enter or Shift+Enter inserts a line break.
--- F3 selects next; Shift+F3 selects previous; Esc closes.
---@param options {view:integer,document_id:integer,version:integer,position:integer,anchor:integer,query?:string,match_case?:boolean,replacement?:string,seed_selection?:boolean,on_switch?:fun(replace:boolean)}
---@param on_closed? fun(query:string, match_case:boolean, replacement:string)
---@return FindDialog
function editor.find_dialog(options, on_closed) end

--- Separate Replace window with multiline query/replacement and Replace/Replace All buttons.
--- Enter/Shift+Enter inserts a line break; F3/Shift+F3 navigates matches; Esc closes.
---@param options {view:integer,document_id:integer,version:integer,position:integer,anchor:integer,query?:string,match_case?:boolean,replacement?:string,seed_selection?:boolean,on_switch?:fun(replace:boolean)}
---@param on_closed? fun(query:string, match_case:boolean, replacement:string)
---@return FindDialog
function editor.replace_dialog(options, on_closed) end

---@type EditorDocuments
editor.documents = Documents

---@class TextDecoration
---@field start integer Unicode character offset starting at 0, including line breaks.
---@field end integer Exclusive end offset.
---@field foreground UiColor

--- Replaces this owner's decorations for one document; an empty array clears them.
--- Ranges must be nonempty, nonoverlapping, and within the document.
--- Closed documents, removed owners, and outdated versions are ignored.
--- Changes neither document text nor Undo; removing owner/document releases its decorations.
---@param owner integer
---@param document_id integer
---@param version integer
---@param spans TextDecoration[]
function editor.set_text_decorations(owner, document_id, version, spans) end

---@class SyntaxPluginApi
local SyntaxPlugin = {}
---@param document_id integer
---@param language 'auto'|'text'|'rs'|'cs'|'yaml'|'ini'|'lua'|'js'|'html'|'toml'|'json'|'c'|'php'
function SyntaxPlugin.set_language(document_id, language) end
---@param document_id integer
---@return string|nil language
---@return boolean|nil manual
function SyntaxPlugin.get_language(document_id) end

---@class SyntaxAnalysis
---@field document_id integer
---@field version integer
---@field language string
---@field text string
---@field spans table[] Lexical spans with start, end and kind; shared for read-only use.

--- Ready analysis for the current document version and selected language, or nil.
--- The returned text/spans are shared read-only data; consumers must not modify spans.
---@param document_id integer
---@return SyntaxAnalysis|nil
function SyntaxPlugin.get_analysis(document_id) end

---@class EditorState
---@field view integer
---@field document_id integer
---@field path? string
---@field dirty boolean
---@field version integer
---@field line integer Line number starting at 1.
---@field column integer Character column starting at 1; not terminal cell width.
---@field position integer Character offset starting at 0; line breaks count as one character.
---@field anchor integer Selection anchor, same units as position.
---@field selected_characters integer
---@field characters integer
---@field lines integer
---@field read_only boolean

--- Active editor-view changes, including cursor/selection and file state.
--- One subscription per owner; nil callback unsubscribes. Removing owner unsubscribes automatically.
--- Initial state is delivered on the next UI update; nil state means no active editor.
---@param owner integer UI node owning the subscription.
---@param callback? fun(state: EditorState|nil)
function editor.on_editor_state(owner, callback) end

---@class StatusItemOptions
---@field text string
---@field width? integer|'fill' Defaults to text width plus two padding cells.
---@field style? UiStyle

---@class StatusItem
---@field root integer
---@field label integer
local StatusItem = {}
---@param text string
function StatusItem:set_text(text) end
---@param style UiStyle
function StatusItem:set_style(style) end
---@return boolean removed
function StatusItem:remove() end

---@class StatusBar
---@field root integer
local StatusBar = {}
---@param options StatusItemOptions
---@return StatusItem
function StatusBar:add_text(options) end
---@param options StatusItemOptions
---@param on_click fun(item: StatusItem)
---@return StatusItem
function StatusBar:add_button(options, on_click) end
function StatusBar:destroy() end

--- One-row container. default exports its instance as editor.plugins.require('default').status_bar.
---@param options? {parent?: integer, region?: string, style?: UiStyle}
---@return StatusBar
function editor.status_bar(options) end

---@class EditorConfig
local Config = {}

---@class EditorSettings
---@field line_numbers boolean

---@class ApplicationSettings
---@field editor EditorSettings

--- Returns an independent copy of the typed settings in editor.config.
---@return ApplicationSettings
function Config.get() end

--- Saves settings. Write failures raise a Lua error and preserve the previous state.
---@param settings ApplicationSettings
function Config.save(settings) end

---@type EditorConfig
editor.config = Config

---@alias PreferenceValue string|number|boolean
---@class PluginPreferences
local Prefs = {}

--- Reads plugin_prefs.json; missing keys return the supplied default or nil.
---@param key string Literal key; dots do not create nested objects. Prefix keys with your plugin name.
---@param default? PreferenceValue
---@return PreferenceValue|nil
function Prefs.get(key, default) end

--- Saves immediately. Tables, nil, functions, and nonfinite numbers are rejected.
---@param key string
---@param value PreferenceValue
function Prefs.set(key, value) end

---@param key string
---@return boolean
function Prefs.has(key) end

---@param key string
---@return boolean removed
function Prefs.delete(key) end

---@type PluginPreferences
editor.prefs = Prefs

---@class PluginInfo
---@field folder string Stable plugin ID from its folder name.
---@field name string
---@field version string
---@field description string At most 255 Unicode characters.
---@field enabled boolean Configured for the next start.
---@field loaded boolean Loaded at this start; unchanged by toggling enabled.
---@field error? string Metadata or startup error; other plugins continue loading.
---@field restart_required boolean
---@field order integer One-based position in the configured load order, including disabled plugins.

---@class PluginSetting
---@field key string Key relative to the plugin's folder prefix.
---@field value PreferenceValue
---@field default? PreferenceValue nil when the manifest does not declare a default.
---@field kind 'boolean'|'integer'|'number'|'string'

---@class PluginsApi
local Plugins = {}

--- All discovered plugins in init.json order, including disabled plugins. Unlisted folders follow.
---@return PluginInfo[]
function Plugins.list() end

--- Saves enabled to plugins/init.json without changing order; takes effect after restart.
---@param folder string
---@param enabled boolean
---@return boolean restart_required
function Plugins.set_enabled(folder, enabled) end

--- Moves a plugin in the global load order and saves init.json without changing enabled.
---@param folder string
---@param index integer One-based destination, including disabled plugins.
---@return boolean changed False when already at that position; invalid index raises an error.
function Plugins.move(folder, index) end

--- Returns saved overrides by default; include_defaults=true adds declared defaults.
---@param folder string
---@param include_defaults? boolean Default false; reading defaults does not save them.
---@return PluginSetting[]
function Plugins.settings(folder, include_defaults) end

--- Saves a value of the declared type. Matching the default removes the override.
---@param folder string
---@param key string
---@param value PreferenceValue
function Plugins.set_setting(folder, key, value) end

---@param folder string
---@param key string
---@return boolean removed
function Plugins.reset_setting(folder, key) end

--- Registers a custom settings window for a loaded plugin.
--- Both the Plugins list and editor.plugin_settings use this factory.
--- Passing nil unregisters the factory; the standard value editor is the fallback.
---@param folder string
---@param factory? fun(plugin:PluginInfo):integer
function Plugins.register_settings(folder, factory) end

--- Publishes an API table for plugins loaded later. Duplicate names raise an error.
---@param name string
---@param api table
function Plugins.export(name, api) end

--- Returns an earlier plugin's API; a missing provider raises a descriptive error.
---@param name string
---@return table
function Plugins.require(name) end

---@type PluginsApi
editor.plugins = Plugins

---@alias UiColor integer|'default'|{ r: integer, g: integer, b: integer }
---@alias UiSize integer|'auto'|'fill'
---@class UiStyle
---@field foreground? UiColor
---@field background? UiColor
---@field selection_foreground? UiColor
---@field selection_background? UiColor
---@field bold? boolean
---@field align? 'left'|'center'|'right'
---@field vertical_align? 'top'|'center'|'bottom'

---@class UiLayoutOptions
---@field width? UiSize
---@field height? UiSize
---@field gap? integer
---@field position? { x: integer, y: integer } Absolute position relative to parent bounds; excludes the node from Row/Column flow.
---@field anchor? integer Anchor node ID; mutually exclusive with position.
---@field placement? 'below_start'|'above_start'

---@class UiNodeOptions: UiLayoutOptions
---@field parent? integer
---@field region? 'top'|'bottom'|'left'|'right'|'center'
---@field root? boolean Use the terminal root; mutually exclusive with parent/region.
---@field z_index? integer Sibling paint order, default 0; equal values preserve creation order.
---@field style? UiStyle

---@class UiEditorOptions: UiNodeOptions
---@field document_id? integer
---@field line_numbers? boolean Show a fixed line-number gutter; default false.
---@field generated? boolean Create a read-only transient document with no Undo; mutually exclusive with document_id.

---@class UiCheckboxOptions: UiNodeOptions
---@field text string
---@field checked? boolean Default false.

---@class UiCheckbox
---@field root integer Button node ID; use it for layout/style/visibility.
local Checkbox = {}

---@return boolean
function Checkbox:checked() end

--- Updates state without invoking on_change.
---@param value boolean
function Checkbox:set_checked(value) end

--- A checkbox built from an ordinary button and text. Space/Enter follow window focus.
--- on_change receives the new value; returning false rejects the toggle.
---@param options UiCheckboxOptions
---@param on_change? fun(checked:boolean):boolean|nil
---@return UiCheckbox
function editor.checkbox(options, on_change) end

---@class UiButtonOptions: UiNodeOptions
---@field draggable? boolean Emit pointer drag events after movement; a simple click still invokes callback.

---@class UiTextOptions: UiNodeOptions
---@field wrap? boolean Wrap text within the allocated width; default false.

---@class UiScrollbarOptions: UiNodeOptions
---@field target integer
---@field orientation 'vertical'|'horizontal'
---@field auto_hide? boolean

---@class UiPopupOptions: UiLayoutOptions
---@field z_index? integer Default 1000.
---@field style? UiStyle Panel style; background is opaque by default.
---@field backdrop_style? UiStyle Fullscreen backdrop; transparent by default.

---@class UiDialogOptions
---@field width? UiSize Default 48.
---@field height? UiSize Default 'auto'.
---@field gap? integer
---@field position? { x: integer, y: integer } Default: centered in the terminal.
---@field z_index? integer Order within the dialog layer; default 0.
---@field style? UiStyle Panel style; opaque background by default.
---@field backdrop_style? UiStyle Fullscreen input capture; transparent by default.
---@field backdrop_dim? integer Darkens existing content by 0..100 percent; default 50. Exact for RGB colors; terminal palette text uses DIM.

---@class UiMessageButton
---@field id string Stable nonempty result ID, unique within this window.
---@field text string
---@field style? UiStyle

---@class UiWindowOptions: UiDialogOptions
---@field title? string Optional title above the content area.
---@field closable? boolean Show the close button; default true. Closing through it invokes on_cancel.
---@field draggable? boolean Allow dragging the title bar with the left mouse button; default true.
---@field header_style? UiStyle Title bar background and foreground.
---@field close_style? UiStyle Close button style; hover/pressed colors apply normally.
---@field title_style? UiStyle
---@field padding? integer Content padding on all sides in terminal cells; default 1.
---@field gap? integer Gap between controls in the content area.

---@class UiMessageBoxOptions: UiWindowOptions
---@field title string
---@field text string Wrapped message text.
---@field buttons UiMessageButton[] At least one button.
---@field cancel? string Escape result; must match a button ID. Default 'cancel'.
---@field button_style? UiStyle Default style for all buttons.

--- Creates text in the current container, or in the top region outside a container block.
---@param text string
---@param options? UiTextOptions
---@return integer id
function editor.create_text(text, options) end

--- Creates a document control with its own cursor, selection, and scrolling.
--- Omitting document_id creates an empty document. Size defaults to fill/fill.
--- Typing, Enter, Backspace/Delete, terminal paste, Ctrl+Z, and Ctrl+Y use the core.
---@param options UiEditorOptions
---@return integer id
function editor.create_editor(options) end

---@class GeneratedEditor
---@field view integer Editor node ID.
local GeneratedEditor = {}

--- Replaces generated content asynchronously. This API cannot modify an ordinary document.
--- Invokes the callback after applying the change; a closed or rebound control returns false/error.
---@param text string
---@param completed? fun(applied:boolean,error:string|nil)
function GeneratedEditor:set_text(text, completed) end

--- Uses a dedicated read-only text buffer for generated text, without user edits or Save.
--- The last view owns the document lifetime; removing that view releases the document.
---@param options? UiEditorOptions
---@return GeneratedEditor
function editor.create_generated_editor(options) end

--- Low-level request; normally called through GeneratedEditor:set_text.
---@param view integer
---@param text string
---@param expected_document integer|nil
---@param completed fun(status:table|nil,error:string|nil)
function editor.set_generated_text(view, text, expected_document, completed) end

--- Changes only this EditorView's display; document text and history are preserved.
---@param id integer Editor node ID.
---@param enabled boolean
function editor.set_line_numbers(id, enabled) end

--- Creates a scrollbar bound to target. Auto-hiding returns its space to layout.
--- foreground colors the thumb; background colors the track. Click and drag are handled automatically.
--- Defaults: vertical uses 1/fill, horizontal uses fill/1, and auto_hide=true.
---@param options UiScrollbarOptions
---@return integer id
function editor.create_scrollbar(options) end

--- Creates a horizontal container and immediately executes the block that adds its children.
--- Defaults to width='fill', height='auto', gap=0. Restores the parent after the block.
---@param options UiNodeOptions
---@param body fun(id: integer)
---@return integer id
function editor.row(options, body) end

--- Creates a vertical container with the same option rules as row.
---@param options UiNodeOptions
---@param body fun(id: integer)
---@return integer id
function editor.column(options, body) end

--- Creates a button container. Add its label with create_text and parent=id.
---@param options UiButtonOptions
---@param callback fun()
---@return integer id
function editor.create_button(options, callback) end

--- A clipped horizontal container. Cells width specifies the original content width
--- even when the parent grants less space. Rendering and hit-testing share the same clip.
---@param options UiNodeOptions
---@param body fun(id:integer)
---@return integer
function editor.masked_row(options, body) end

--- Reorders an existing child while preserving its ID and event handlers.
---@param id integer
---@param index integer One-based index within the current parent.
function editor.move_child(id, index) end

--- Subscribes a node to dragging or the mouse wheel. Drag buttons require draggable=true.
--- wheel=true captures the wheel over the subtree before editor scrolling handles it.
--- Dragging keeps mouse capture until release and suppresses the ordinary click afterward.
---@param id integer
---@param callback fun(event:{kind:'start'|'move'|'end'|'middle_click'|'wheel',x:integer,y:integer,delta_x:integer,delta_y:integer})
---@param options? {wheel?:boolean}
function editor.on_pointer(id, callback, options) end

--- Creates a root popup with a fullscreen input backdrop and a content panel.
--- anchor places the panel relative to a node; position specifies root coordinates.
--- Defaults to width=24 and height='auto'; without anchor/position, starts at (0,0).
--- The body receives the popup ID and creates children inside its panel.
--- Escape or an outside click closes the popup and consumes input. Arrows/Tab select; Enter activates.
---@param options UiPopupOptions
---@param body fun(popup: integer)
---@return integer popup
function editor.popup(options, body) end

--- Closes a popup, its panel, and its content. Repeated calls are allowed.
---@param popup integer
function editor.close_popup(popup) end

--- Creates a modal Dialog above ordinary popups. The body builds the panel content.
--- Consumes outside clicks, typing, and paste. Losing terminal focus does not close the dialog.
--- Escape closes the window and invokes on_cancel when supplied.
--- Tab/Shift+Tab and arrows select buttons; Enter/Space activates the focused button.
---@param options UiDialogOptions
---@param body fun(dialog: integer)
---@param on_cancel? fun()
---@return integer dialog
function editor.dialog(options, body, on_cancel) end

--- Closes a Dialog without invoking on_cancel. Repeated calls are allowed.
---@param dialog integer
function editor.close_dialog(dialog) end

--- A window with a title and content area. The body creates ordinary controls.
--- Dialog manages modality; Window adds a title bar and padding.
--- The body receives the window ID and a content container ID for adding controls later.
---@param options UiWindowOptions
---@param body fun(window: integer, content: integer)
---@param on_cancel? fun()
---@return integer window
---@return integer content
function editor.window(options, body, on_cancel) end

--- Closes a window and its controls without invoking on_cancel.
---@param window integer
function editor.close_window(window) end

--- Low-level Dialog header registration, normally called by editor.window.
--- The header must belong to this window's panel. Its buttons do not initiate dragging.
---@param window integer
---@param header integer
---@param draggable boolean
function editor.set_window_header(window, header, draggable) end

--- A window with a title, message, and buttons. The first choice receives focus.
--- The callback receives the selected button ID, or cancel on Escape, at most once.
--- Callback errors are logged and their queued UI changes rolled back; the window still closes.
--- Programmatic close_dialog/remove does not invoke the result callback.
---@param options UiMessageBoxOptions
---@param callback fun(action: string)
---@return integer dialog
function editor.message_box(options, callback) end

--- Replaces this view's document with a new one. Unsaved changes require
--- confirmation. Saving an unnamed document opens the native Save dialog,
--- or a TUI path prompt when no graphical environment is available.
--- Cancellation or write failure leaves the original document open.
---@param view integer Editor node ID.
---@param completed? fun(status:table|nil,error:string|nil)
function editor.new_document(view, completed) end

--- Opens a UTF-8 file through the native dialog after checking unsaved changes.
--- Prompts for a path in the TUI without a graphical environment. Cancel/read errors preserve the document.
---@param view integer Editor node ID.
---@param completed? fun(status:table|nil,error:string|nil)
---@param path? string Supplied file path; skips the chooser while retaining unsaved-change checks.
function editor.open_document(view, completed, path) end

--- Saves to the current path, or opens a Save dialog for an unnamed document.
--- Preserves the document, cursor, selection, and Undo history.
---@param view integer Editor node ID.
---@param completed? fun(status:table|nil,error:string|nil)
function editor.save_document(view, completed) end

--- Always requests a destination. Updates the document path only after a successful write.
--- Cancellation or failure preserves the original path and unsaved state.
---@param view integer Editor node ID.
---@param completed? fun(status:table|nil,error:string|nil)
function editor.save_document_as(view, completed) end

--- Closes a view, offering Save / Don't Save / Cancel for a modified document.
--- Closes the Document itself once UiTree contains no remaining views of it.
---@param view integer
---@param completed? fun(status:table|nil,error:string|nil)
function editor.close_document(view, completed) end

---@class UiTab
---@field content integer Read-only ID of this tab's content container; valid until remove/destroy.

---@class UiTabsOptions: UiNodeOptions
---@field bar_style? UiStyle
---@field tab_style? UiStyle Default header style for all tabs.
---@field active_tab_style? UiStyle Overrides header style on the active tab.
---@field content_style? UiStyle Inherited style of the content area.
---@field tab_gap? integer Gap between headers, default 1. Root gap is always 0.
---@field on_select? fun(tab:UiTab|nil) Selection changed; nil when the last tab is removed.
---@field on_close? fun(tab:UiTab) Close request; call remove explicitly after confirmation. Without a callback close removes the tab.
---@field on_reorder? fun(tab:UiTab,from:integer,to:integer) One-based indices; mouse and programmatic reordering.

---@class UiTabOptions
---@field title string
---@field select? boolean Select after adding; default true. The first tab is always selected.
---@field closable? boolean Show the close button and allow close requests; default true.
---@field style? UiStyle Overrides the shared tab style.
---@field active_style? UiStyle Overrides the shared active tab style.
---@field content_style? UiStyle Overrides inherited content style.
---@field on_close? fun(tab:UiTab) Overrides the control's close request callback.

---@class UiTabs
---@field root integer Read-only root column ID.
---@field bar integer Read-only header row ID.
---@field content integer Read-only content deck ID; add content through add().
local Tabs = {}

--- Creates a tab strip and an arbitrary content area inside one container.
--- Defaults to fill/fill and works inside row/column/window or a named region.
--- Includes reordering, clipping, wheel scrolling, and an overflow popup. Creates no documents.
---@param options? UiTabsOptions
---@return UiTabs
function editor.tabs(options) end

--- Runs the body once; newly created controls belong to the tab automatically.
--- Use parent=tab.content when adding controls later.
---@param options UiTabOptions
---@param body fun(tab:UiTab)
---@return UiTab
function Tabs:add(options, body) end

---@param tab UiTab
---@return boolean accepted False for a removed tab or a tab from another control.
function Tabs:select(tab) end

---@return UiTab|nil
function Tabs:active() end

--- Returns a copy of the current ordered list. The tab objects themselves are shared.
---@return UiTab[]
function Tabs:items() end

---@param tab UiTab
---@param title string
---@return boolean accepted
function Tabs:set_title(tab, title) end

---@param tab UiTab
---@param index integer One-based destination in this control; invalid index raises an error.
---@return boolean accepted
function Tabs:move(tab, index) end

--- Requests closure. The callback may defer the decision or leave the tab open.
---@param tab UiTab
---@return boolean accepted False for a removed/foreign tab or closable=false.
function Tabs:close(tab) end

--- Removes the tab and its content without on_close. Removing the last tab leaves the control empty.
---@param tab UiTab
---@return boolean removed
function Tabs:remove(tab) end

---@return boolean selected False when empty/destroyed.
function Tabs:next() end

---@return boolean selected
function Tabs:previous() end

--- Removes the entire control and its popup. Repeated calls are allowed; on_close is not invoked.
function Tabs:destroy() end

--- Creates editor.tabs with independent editor views inside parent.
--- Updates file names after Open/Save As. Closing the last document creates an empty tab.
---@param options {parent:integer,editor_style?:UiStyle,scrollbar_style?:UiStyle,style?:UiStyle,bar_style?:UiStyle,tab_style?:UiStyle,active_tab_style?:UiStyle,content_style?:UiStyle,line_numbers?:boolean,startup_files?:string[]}
---@return DocumentTabs controller
function editor.document_tabs(options) end

---@class DocumentTabs
local DocumentTabs = {}
--- Adds arbitrary hosted content to this document-tab host, without creating an editable document.
---@param options {title:string,on_close?:fun(tab:HostedTab):boolean|nil}
---@param body fun(tab:HostedTab)
---@return HostedTab
function DocumentTabs.create_tab(options, body) end
--- Creates a fresh editable document tab.
function DocumentTabs.new() end
--- Opens a supplied path in a new tab, or shows the file chooser when omitted.
---@param path? string
function DocumentTabs.open(path) end
--- Saves the active document tab, asking for a path when unnamed.
function DocumentTabs.save() end
--- Asks for a new path for the active document tab.
function DocumentTabs.save_as() end
--- Selects the next document tab.
function DocumentTabs.next() end
--- Selects the previous document tab.
function DocumentTabs.previous() end
--- Updates existing views and the default for views created by this controller.
---@param enabled boolean
function DocumentTabs.set_line_numbers(enabled) end

---@class HostedTab: UiTab
local HostedTab = {}
---@return boolean
function HostedTab:is_open() end
---@param title string
---@return boolean accepted
function HostedTab:set_title(title) end
---@return boolean selected
function HostedTab:select() end
---@return boolean closed
function HostedTab:close() end

---@class DefaultPluginApi
---@field status_bar StatusBar
local DefaultPlugin = {}

---@class HostedTabOptions: UiTabOptions
---@field on_close? fun(tab:HostedTab):boolean|nil Called before removal; false vetoes closing.

--- The default plugin exports this table: local host=editor.plugins.require('default').
--- Creates a tab with arbitrary controls. Runs the body once with tab.content.
--- Invokes on_close before closing; returning false leaves the tab open.
---@param options HostedTabOptions
---@param body fun(tab:UiTab)
---@return HostedTab
function DefaultPlugin.create_tab(options, body) end

--- Subscribes to a view's document state: ID, version, dirty flag, and path.
--- Receives initial state and changes, including Save/Save As and background edits.
--- Removing the view releases its handler. Only one handler is registered per view.
---@param view integer
---@param callback fun(state:{document_id:integer,version:integer,dirty:boolean,path?:string})
function editor.on_document_state(view, callback) end

---@class UiLayoutSnapshot
---@field x integer
---@field y integer
---@field width integer
---@field height integer
---@field viewport_x integer
---@field viewport_y integer
---@field viewport_width integer
---@field viewport_height integer

--- Invokes the callback after layout and whenever geometry changes, including resize.
--- Dimensions use terminal cells. Hidden nodes report width/height as zero.
--- Removing the UI node releases its handler. Callback UI commands apply on the next frame.
---@param id integer
---@param callback fun(layout:UiLayoutSnapshot)
function editor.on_layout(id, callback) end

--- Unicode text width in terminal cells without line wrapping.
---@param text string
---@return integer
function editor.text_width(text) end

--- Text height when wrapped to the supplied width, as with wrap=true.
---@param text string
---@param width integer
---@return integer
function editor.text_height(text, width) end

--- A plugin list with checkboxes, descriptions, and Settings, built from ordinary controls.
---@param options UiNodeOptions
---@return integer root
function editor.plugin_list(options) end

--- Opens a registered plugin settings window or the standard saved-override editor.
--- The standard editor with Reset is also available to disabled plugins.
---@param plugin PluginInfo
---@return integer window
function editor.plugin_settings(plugin) end

---@param id integer
---@param visible boolean
function editor.set_visible(id, visible) end

--- Removes a UI subtree. Use close_document for document views that need save confirmation.
---@param id integer
function editor.remove(id) end

--- Requests exit after checking every open document. Each modified document
--- offers Save / Don't Save / Cancel. Exits only after all decisions are complete.
--- Cancellation, errors, or document/version changes cancel the exit request.
function editor.request_exit() end

--- Single-line modal input; the callback receives a string, or nil on cancellation.
---@param options UiWindowOptions|{text?:string,value?:string,confirm_text?:string,allow_empty?:boolean}
---@param callback fun(value: string|nil)
---@return integer window
function editor.input_box(options, callback) end

--- Low-level asynchronous document-state and document-operation request.
---@param view integer
---@param options {action:'inspect'|'new'|'open'|'close'|'save'|'save_as'|'inspect_exit'|'save_for_exit'|'exit',document_id?:integer,version?:integer,save?:boolean,path?:string,open_path?:string,documents?:table[]}
---@param callback fun(status: {document_id:integer,version:integer,dirty:boolean,path?:string,outcome:'ready'|'closed'|'needs_path'|'needs_open_path'|'cancelled'|'exit_ready',documents:table[]}|nil, error: string|nil)
function editor.document_request(view, options, callback) end

--- Assigns a single-line input handler to a control inside a Dialog.
---@param window integer
---@param input integer
---@param callback fun(key:string,text:string|nil)
function editor.set_window_input(window, input, callback) end

--- Changes a node's stacking order among siblings without changing layout.
---@param id integer
---@param z_index integer
function editor.set_z_index(id, z_index) end
--- Updates the contents of a text node.
---@param id integer
---@param text string
---@param wrap? boolean Default false.
function editor.set_text(id, text, wrap) end

--- Replaces the entire node style; omitted colors are inherited.
---@param id integer
---@param style UiStyle
function editor.set_style(id, style) end

--- Replaces layout. Defaults to width='fill', height=1, gap=0.
---@param id integer
---@param layout UiLayoutOptions
function editor.set_layout(id, layout) end

--- Invokes the function once after the supplied delay in milliseconds.
---@param delay_ms integer
---@param callback fun()
function editor.after(delay_ms, callback) end

--- Milliseconds since the plugin runtime started. Each call samples the monotonic clock.
---@return integer
function editor.now_ms() end

--- Opens an existing file in the associated Windows, macOS, or Linux application.
--- On macOS/Linux, success means the system launcher was started.
--- Resolves relative paths against the application's working directory.
---@param path string
function editor.open_file(path) end

--- Registers a named command. Empty or duplicate names raise an error.
---@param name string
---@param callback fun()
function editor.register_command(name, callback) end

--- Removes a command, its bindings, and its queued invocations.
---@param name string
---@return boolean removed
function editor.unregister_command(name) end

--- Binds keys to a registered command. Context defaults to 'global'.
--- Existing bindings require replace=true. Key repeat defaults to disabled.
--- Latin bindings also match the terminal's base-layout key.
--- Legacy input uses OS layout tables on Windows and standard RU/UA positions on Linux/macOS.
--- An explicit Unicode key binding takes precedence.
--- Examples: Ctrl+K, Ctrl+Shift+Z, Alt+F5, Shift+Tab, Ctrl+Insert, Ctrl+Plus.
---@param shortcut string
---@param command string
---@param options? { context?: 'global'|'editor', replace?: boolean, allow_repeat?: boolean }
---@return integer binding
function editor.bind_key(shortcut, command, options) end

--- Removes the binding identified by the ID returned from bind_key.
---@param binding integer
---@return boolean removed
function editor.unbind_key(binding) end

--- Queues a command for application execution, including from a button callback.
--- Does not invoke the handler recursively inside the current Lua callback.
---@param command string
function editor.run_command(command) end

---@class ApplicationApi
---@field executable string Native encoded executable path.
---@field working_directory string Original launch directory, before application initialization.
local Application = {}

--- Returns a new array of native encoded arguments, excluding the executable.
---@return string[]
function Application.arguments() end

--- Returns absolute UTF-8 file paths in argument order and errors for unsupported paths.
--- Options use --name=value. Use -- before filenames that start with a dash.
---@return string[] paths
---@return string[] errors
function Application.files() end

--- Resolves an application resource independently of the launch directory.
---@param relative string
---@return string
function Application.resource_path(relative) end

---@type ApplicationApi
editor.app = Application
