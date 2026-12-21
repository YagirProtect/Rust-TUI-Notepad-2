# Lua function reference

[API index](README.md) · [Types/options](types.md) · [Manual](../README.md)

Generated from the public API declarations and reviewed call examples. Do not edit this page by hand.

Examples are call fragments, not complete entry scripts. `owner`, `label`, `view`, `panel`, and `button`
are retained live node IDs; `state` is a current editor snapshot and `snapshot` a document read result.
Objects such as `input`, `tabs`, `documents`, `bar`, `item`, `output`, and `tab` come from their documented
constructors. `host` and `syntax` come from `editor.plugins.require` and require their providers.
Never replace these variables with invented numeric IDs. See the walkthroughs for complete lifecycles.

## Functions

- [input:get_value()](#api-textinput-get-value)
- [input:set_value(value)](#api-textinput-set-value)
- [input:select_all()](#api-textinput-select-all)
- [input:commit()](#api-textinput-commit)
- [input:cancel()](#api-textinput-cancel)
- [editor.text_input(options, on_submit)](#api-editor-text-input)
- [editor.create_text_input(text, options, callback)](#api-editor-create-text-input)
- [editor.set_text_input(id, text, cursor, anchor, multiline)](#api-editor-set-text-input)
- [editor.on_editor_input(owner, callback)](#api-editor-on-editor-input)
- [editor.documents.watch(owner, callback)](#api-documents-watch)
- [editor.documents.read(owner, document_id, callback)](#api-documents-read)
- [editor.documents.find(owner, document_id, query, match_case, callback)](#api-documents-find)
- [editor.documents.replace(options, callback)](#api-documents-replace)
- [editor.word_range(text, position)](#api-editor-word-range)
- [editor.set_selection(options)](#api-editor-set-selection)
- [editor.find_dialog(options, on_closed)](#api-editor-find-dialog)
- [editor.replace_dialog(options, on_closed)](#api-editor-replace-dialog)
- [editor.set_text_decorations(owner, document_id, version, spans)](#api-editor-set-text-decorations)
- [syntax.set_language(document_id, language)](#api-syntaxplugin-set-language)
- [syntax.get_language(document_id)](#api-syntaxplugin-get-language)
- [syntax.get_analysis(document_id)](#api-syntaxplugin-get-analysis)
- [editor.on_editor_state(owner, callback)](#api-editor-on-editor-state)
- [item:set_text(text)](#api-statusitem-set-text)
- [item:set_style(style)](#api-statusitem-set-style)
- [item:remove()](#api-statusitem-remove)
- [bar:add_text(options)](#api-statusbar-add-text)
- [bar:add_button(options, on_click)](#api-statusbar-add-button)
- [bar:destroy()](#api-statusbar-destroy)
- [editor.status_bar(options)](#api-editor-status-bar)
- [editor.config.get()](#api-config-get)
- [editor.config.save(settings)](#api-config-save)
- [editor.prefs.get(key, default)](#api-prefs-get)
- [editor.prefs.set(key, value)](#api-prefs-set)
- [editor.prefs.has(key)](#api-prefs-has)
- [editor.prefs.delete(key)](#api-prefs-delete)
- [editor.plugins.list()](#api-plugins-list)
- [editor.plugins.set_enabled(folder, enabled)](#api-plugins-set-enabled)
- [editor.plugins.move(folder, index)](#api-plugins-move)
- [editor.plugins.settings(folder, include_defaults)](#api-plugins-settings)
- [editor.plugins.set_setting(folder, key, value)](#api-plugins-set-setting)
- [editor.plugins.reset_setting(folder, key)](#api-plugins-reset-setting)
- [editor.plugins.register_settings(folder, factory)](#api-plugins-register-settings)
- [editor.plugins.export(name, api)](#api-plugins-export)
- [editor.plugins.require(name)](#api-plugins-require)
- [checkbox:checked()](#api-checkbox-checked)
- [checkbox:set_checked(value)](#api-checkbox-set-checked)
- [editor.checkbox(options, on_change)](#api-editor-checkbox)
- [editor.create_text(text, options)](#api-editor-create-text)
- [editor.create_editor(options)](#api-editor-create-editor)
- [output:set_text(text, completed)](#api-generatededitor-set-text)
- [editor.create_generated_editor(options)](#api-editor-create-generated-editor)
- [editor.set_generated_text(view, text, expected_document, completed)](#api-editor-set-generated-text)
- [editor.set_line_numbers(id, enabled)](#api-editor-set-line-numbers)
- [editor.create_scrollbar(options)](#api-editor-create-scrollbar)
- [editor.row(options, body)](#api-editor-row)
- [editor.column(options, body)](#api-editor-column)
- [editor.create_button(options, callback)](#api-editor-create-button)
- [editor.masked_row(options, body)](#api-editor-masked-row)
- [editor.move_child(id, index)](#api-editor-move-child)
- [editor.on_pointer(id, callback, options)](#api-editor-on-pointer)
- [editor.popup(options, body)](#api-editor-popup)
- [editor.close_popup(popup)](#api-editor-close-popup)
- [editor.dialog(options, body, on_cancel)](#api-editor-dialog)
- [editor.close_dialog(dialog)](#api-editor-close-dialog)
- [editor.window(options, body, on_cancel)](#api-editor-window)
- [editor.close_window(window)](#api-editor-close-window)
- [editor.set_window_header(window, header, draggable)](#api-editor-set-window-header)
- [editor.message_box(options, callback)](#api-editor-message-box)
- [editor.new_document(view, completed)](#api-editor-new-document)
- [editor.open_document(view, completed, path)](#api-editor-open-document)
- [editor.save_document(view, completed)](#api-editor-save-document)
- [editor.save_document_as(view, completed)](#api-editor-save-document-as)
- [editor.close_document(view, completed)](#api-editor-close-document)
- [editor.tabs(options)](#api-editor-tabs)
- [tabs:add(options, body)](#api-tabs-add)
- [tabs:select(tab)](#api-tabs-select)
- [tabs:active()](#api-tabs-active)
- [tabs:items()](#api-tabs-items)
- [tabs:set_title(tab, title)](#api-tabs-set-title)
- [tabs:move(tab, index)](#api-tabs-move)
- [tabs:close(tab)](#api-tabs-close)
- [tabs:remove(tab)](#api-tabs-remove)
- [tabs:next()](#api-tabs-next)
- [tabs:previous()](#api-tabs-previous)
- [tabs:destroy()](#api-tabs-destroy)
- [editor.document_tabs(options)](#api-editor-document-tabs)
- [documents.create_tab(options, body)](#api-documenttabs-create-tab)
- [documents.new()](#api-documenttabs-new)
- [documents.open(path)](#api-documenttabs-open)
- [documents.save()](#api-documenttabs-save)
- [documents.save_as()](#api-documenttabs-save-as)
- [documents.next()](#api-documenttabs-next)
- [documents.previous()](#api-documenttabs-previous)
- [documents.set_line_numbers(enabled)](#api-documenttabs-set-line-numbers)
- [tab:is_open()](#api-hostedtab-is-open)
- [tab:set_title(title)](#api-hostedtab-set-title)
- [tab:select()](#api-hostedtab-select)
- [tab:close()](#api-hostedtab-close)
- [host.create_tab(options, body)](#api-defaultplugin-create-tab)
- [editor.on_document_state(view, callback)](#api-editor-on-document-state)
- [editor.on_layout(id, callback)](#api-editor-on-layout)
- [editor.text_width(text)](#api-editor-text-width)
- [editor.text_height(text, width)](#api-editor-text-height)
- [editor.plugin_list(options)](#api-editor-plugin-list)
- [editor.plugin_settings(plugin)](#api-editor-plugin-settings)
- [editor.set_visible(id, visible)](#api-editor-set-visible)
- [editor.remove(id)](#api-editor-remove)
- [editor.request_exit()](#api-editor-request-exit)
- [editor.input_box(options, callback)](#api-editor-input-box)
- [editor.document_request(view, options, callback)](#api-editor-document-request)
- [editor.set_window_input(window, input, callback)](#api-editor-set-window-input)
- [editor.set_z_index(id, z_index)](#api-editor-set-z-index)
- [editor.set_text(id, text, wrap)](#api-editor-set-text)
- [editor.set_style(id, style)](#api-editor-set-style)
- [editor.set_layout(id, layout)](#api-editor-set-layout)
- [editor.after(delay_ms, callback)](#api-editor-after)
- [editor.now_ms()](#api-editor-now-ms)
- [editor.open_file(path)](#api-editor-open-file)
- [editor.register_command(name, callback)](#api-editor-register-command)
- [editor.unregister_command(name)](#api-editor-unregister-command)
- [editor.bind_key(shortcut, command, options)](#api-editor-bind-key)
- [editor.unbind_key(binding)](#api-editor-unbind-key)
- [editor.run_command(command)](#api-editor-run-command)
- [editor.app.arguments()](#api-application-arguments)
- [editor.app.files()](#api-application-files)
- [editor.app.resource_path(relative)](#api-application-resource-path)

<a id="api-textinput-get-value"></a>

## `input:get_value()`

**Returns**

- `string`

**Call example**

```lua
local value = input:get_value()
```

<a id="api-textinput-set-value"></a>

## `input:set_value(value)`

Replaces the draft and committed value without calling on_change/on_submit.

**Parameters**

- `value string`

**Call example**

```lua
input:set_value("New draft")
```

<a id="api-textinput-select-all"></a>

## `input:select_all()`

Select the whole draft without changing its value or calling on_change.

**Call example**

```lua
input:select_all()
```

<a id="api-textinput-commit"></a>

## `input:commit()`

Submit a changed draft. False from on_submit keeps it uncommitted.

**Returns**

- `boolean accepted`

**Call example**

```lua
local accepted = input:commit()
```

<a id="api-textinput-cancel"></a>

## `input:cancel()`

Restore the last committed value and notify on_change/on_cancel.

**Call example**

```lua
input:cancel()
```

<a id="api-editor-text-input"></a>

## `editor.text_input(options, on_submit)`

Reusable form field inside a window. Click or Tab to focus.
Supports Unicode, Ctrl+A, selection with Shift, paste and horizontal scrolling.
Single-line Enter or blur submits. Multiline Enter/Ctrl+Enter/Alt+Enter inserts a line break; blur submits.
Esc cancels editing before a later Esc closes the window. Double-click selects a word.
The field has UI state and does not create a editable document or Undo history.

**Parameters**

- `options? TextInputOptions`
- `on_submit? fun(value:string):boolean|nil Return false to reject saving the draft.`

**Returns**

- `TextInput`

**Call example**

```lua
local input = editor.text_input({value = "Draft"}, function(value)
    return value ~= ""
end)
```

<a id="api-editor-create-text-input"></a>

## `editor.create_text_input(text, options, callback)`

Low-level form-field node. Prefer text_input unless implementing a custom field controller.
The callback receives key events; it must update the displayed draft/selection explicitly.

**Parameters**

- `text string`
- `options TextInputOptions`
- `callback fun(key:string,text:string|nil)`

**Returns**

- `integer id`

**Call example**

```lua
local field = editor.create_text_input("Draft", {parent=panel}, function(key, text)
    -- Implement key handling and call set_text_input to display the new draft.
end)
```

<a id="api-editor-set-text-input"></a>

## `editor.set_text_input(id, text, cursor, anchor, multiline)`

Replaces a low-level field's text and zero-based scalar cursor/anchor positions.
Rejects out-of-bounds positions and characters not allowed by multiline mode.

**Parameters**

- `id integer`
- `text string`
- `cursor integer`
- `anchor integer`
- `multiline? boolean`

**Call example**

```lua
editor.set_text_input(field, "Draft", 5, 5, false)
```

<a id="api-editor-on-editor-input"></a>

## `editor.on_editor_input(owner, callback)`

Transforms input before ordinary editor handling, after shortcuts and modal UI.
Return nil to pass input through, or edits and the resulting cursor/selection.
One handler per owner. Owners run by ascending node ID; first proposal wins.
Invalid proposals and callback errors fall back to ordinary input.
Paste, navigation, modified keys, modal fields and generated editors bypass this hook.
Removing owner unsubscribes; nil callback unsubscribes explicitly.

**Parameters**

- `owner integer`
- `callback? fun(input:EditorInput):EditorInputChange|nil`

**Call example**

```lua
editor.on_editor_input(owner, function(input)
    if input.kind == "text" and input.text == "(" then
        return {edits = {{start = input.selection_start, ["end"] = input.selection_end, text = "()"}},
            anchor = input.selection_start + 1, head = input.selection_start + 1}
    end
end)
```

<a id="api-documents-watch"></a>

## `editor.documents.watch(owner, callback)`

Initial opened events for existing documents, then lifecycle/version/path changes.
One watcher per owner. Removing owner unsubscribes; nil callback unsubscribes explicitly.
Multiple edits in one UI update may be combined into one notification of the latest version.

**Parameters**

- `owner integer UI node owning this subscription.`
- `callback? fun(event:DocumentEvent)`

**Call example**

```lua
editor.documents.watch(owner, function(event)
    if event.kind == "closed" then return end
    -- Track event.document_id and event.version.
end)
```

<a id="api-documents-read"></a>

## `editor.documents.read(owner, document_id, callback)`

Queues a consistent snapshot of the current document version, delivered during a UI update.
Callback is released if owner is removed; a closed document produces nil and an error string.

**Parameters**

- `owner integer`
- `document_id integer`
- `callback fun(snapshot:DocumentSnapshot|nil, error:string|nil)`

**Call example**

```lua
editor.documents.read(owner, document_id, function(snapshot, error)
    if snapshot then editor.set_text(label, snapshot.text) end
end)
```

<a id="api-documents-find"></a>

## `editor.documents.find(owner, document_id, query, match_case, callback)`

Queues a literal search without copying the whole document to Lua. Empty query has no matches.
Case-insensitive matching compares Unicode lowercase characters; this is not regex or full case folding.
Removing owner releases the callback; a closed document produces nil and an error.

**Parameters**

- `owner integer`
- `document_id integer`
- `query string`
- `match_case boolean`
- `callback fun(result:DocumentSearchResult|nil, error:string|nil)`

**Call example**

```lua
editor.documents.find(owner, document_id, "TODO", true, function(result, error)
    if result then editor.set_text(label, tostring(#result.matches)) end
end)
```

<a id="api-documents-replace"></a>

## `editor.documents.replace(options, callback)`

Replace one exact match (range) or all literal matches (no range) in one Undo transaction.
Rejects stale versions, closed editors/owners and read-only documents before making changes.
LF, CRLF and CR in query/replacement are normalized to LF. Empty replacement deletes matches.
Removing owner discards a queued request and its callback.

**Parameters**

- `options {owner:integer,view:integer,document_id:integer,version:integer,query:string,replacement:string,match_case:boolean,range?:DocumentMatch}`
- `callback fun(result:ReplaceResult|nil, error:string|nil)`

**Call example**

```lua
editor.documents.replace({owner=owner, view=state.view, document_id=state.document_id,
    version=state.version, query="TODO", replacement="DONE", match_case=true}, function(result, error)
    -- Handle success or a stale/closed/read-only error.
end)
```

<a id="api-editor-word-range"></a>

## `editor.word_range(text, position)`

Return word boundaries in Unicode character offsets. Punctuation/whitespace are separate groups.

**Parameters**

- `text string`
- `position integer`

**Returns**

- `integer start`
- `integer end_exclusive`

**Call example**

```lua
local start, finish = editor.word_range("hello world", 2)
```

<a id="api-editor-set-selection"></a>

## `editor.set_selection(options)`

Select and reveal a range in a visible editor, without modifying text or Undo history.
Requests with closed owners/views, outdated versions or invalid offsets are ignored.

**Parameters**

- `options {owner:integer,view:integer,document_id:integer,version:integer,anchor:integer,head:integer}`

**Call example**

```lua
editor.set_selection({owner=owner, view=state.view, document_id=state.document_id,
    version=state.version, anchor=state.anchor, head=state.position})
```

<a id="api-editor-find-dialog"></a>

## `editor.find_dialog(options, on_closed)`

Draggable Find window with a multiline query. Enter or Shift+Enter inserts a line break.
F3 selects next; Shift+F3 selects previous; Esc closes.

**Parameters**

- `options {view:integer,document_id:integer,version:integer,position:integer,anchor:integer,query?:string,match_case?:boolean,replacement?:string,seed_selection?:boolean,on_switch?:fun(replace:boolean)}`
- `on_closed? fun(query:string, match_case:boolean, replacement:string)`

**Returns**

- `FindDialog`

**Call example**

```lua
local search = editor.find_dialog({view=state.view, document_id=state.document_id,
    version=state.version, position=state.position, anchor=state.anchor, query="TODO"})
```

<a id="api-editor-replace-dialog"></a>

## `editor.replace_dialog(options, on_closed)`

Separate Replace window with multiline query/replacement and Replace/Replace All buttons.
Enter/Shift+Enter inserts a line break; F3/Shift+F3 navigates matches; Esc closes.

**Parameters**

- `options {view:integer,document_id:integer,version:integer,position:integer,anchor:integer,query?:string,match_case?:boolean,replacement?:string,seed_selection?:boolean,on_switch?:fun(replace:boolean)}`
- `on_closed? fun(query:string, match_case:boolean, replacement:string)`

**Returns**

- `FindDialog`

**Call example**

```lua
local search = editor.replace_dialog({view=state.view, document_id=state.document_id,
    version=state.version, position=state.position, anchor=state.anchor, query="TODO", replacement="DONE"})
```

<a id="api-editor-set-text-decorations"></a>

## `editor.set_text_decorations(owner, document_id, version, spans)`

Replaces this owner's decorations for one document; an empty array clears them.
Ranges must be nonempty, nonoverlapping, and within the document.
Closed documents, removed owners, and outdated versions are ignored.
Changes neither document text nor Undo; removing owner/document releases its decorations.

**Parameters**

- `owner integer`
- `document_id integer`
- `version integer`
- `spans TextDecoration[]`

**Call example**

```lua
editor.set_text_decorations(owner, snapshot.document_id, snapshot.version, {
    {start=0, ["end"]=1, foreground={r=255,g=180,b=90}},
}) -- requires a nonempty snapshot
```

<a id="api-syntaxplugin-set-language"></a>

## `syntax.set_language(document_id, language)`

**Parameters**

- `document_id integer`
- `language 'auto'|'text'|'rs'|'cs'|'yaml'|'ini'|'lua'|'js'|'html'|'toml'|'json'|'c'|'php'`

**Call example**

```lua
syntax.set_language(document_id, "cs")
```

<a id="api-syntaxplugin-get-language"></a>

## `syntax.get_language(document_id)`

**Parameters**

- `document_id integer`

**Returns**

- `string|nil language`
- `boolean|nil manual`

**Call example**

```lua
local language, manual = syntax.get_language(document_id)
```

<a id="api-syntaxplugin-get-analysis"></a>

## `syntax.get_analysis(document_id)`

Ready analysis for the current document version and selected language, or nil.
The returned text/spans are shared read-only data; consumers must not modify spans.

**Parameters**

- `document_id integer`

**Returns**

- `SyntaxAnalysis|nil`

**Call example**

```lua
local analysis = syntax.get_analysis(document_id) -- nil until current analysis is ready
```

<a id="api-editor-on-editor-state"></a>

## `editor.on_editor_state(owner, callback)`

Active editor-view changes, including cursor/selection and file state.
One subscription per owner; nil callback unsubscribes. Removing owner unsubscribes automatically.
Initial state is delivered on the next UI update; nil state means no active editor.

**Parameters**

- `owner integer UI node owning the subscription.`
- `callback? fun(state: EditorState|nil)`

**Call example**

```lua
editor.on_editor_state(owner, function(state)
    if state then editor.set_text(label, "Line " .. state.line) end
end)
```

<a id="api-statusitem-set-text"></a>

## `item:set_text(text)`

**Parameters**

- `text string`

**Call example**

```lua
item:set_text("Ready")
```

<a id="api-statusitem-set-style"></a>

## `item:set_style(style)`

**Parameters**

- `style UiStyle`

**Call example**

```lua
item:set_style({foreground={r=120,g=220,b=170}})
```

<a id="api-statusitem-remove"></a>

## `item:remove()`

**Returns**

- `boolean removed`

**Call example**

```lua
local removed = item:remove()
```

<a id="api-statusbar-add-text"></a>

## `bar:add_text(options)`

**Parameters**

- `options StatusItemOptions`

**Returns**

- `StatusItem`

**Call example**

```lua
local item = bar:add_text({text="Ready"})
```

<a id="api-statusbar-add-button"></a>

## `bar:add_button(options, on_click)`

**Parameters**

- `options StatusItemOptions`
- `on_click fun(item: StatusItem)`

**Returns**

- `StatusItem`

**Call example**

```lua
local item = bar:add_button({text="Run"}, function(item) item:set_text("Done") end)
```

<a id="api-statusbar-destroy"></a>

## `bar:destroy()`

**Call example**

```lua
bar:destroy()
```

<a id="api-editor-status-bar"></a>

## `editor.status_bar(options)`

One-row container. default exports its instance as editor.plugins.require('default').status_bar.

**Parameters**

- `options? {parent?: integer, region?: string, style?: UiStyle}`

**Returns**

- `StatusBar`

**Call example**

```lua
local bar = editor.status_bar({region="bottom"})
```

<a id="api-config-get"></a>

## `editor.config.get()`

Returns an independent copy of the typed settings in editor.config.

**Returns**

- `ApplicationSettings`

**Call example**

```lua
local settings = editor.config.get()
```

<a id="api-config-save"></a>

## `editor.config.save(settings)`

Saves settings. Write failures raise a Lua error and preserve the previous state.

**Parameters**

- `settings ApplicationSettings`

**Call example**

```lua
local settings = editor.config.get()
settings.editor.line_numbers = true
editor.config.save(settings)
```

<a id="api-prefs-get"></a>

## `editor.prefs.get(key, default)`

Reads plugin_prefs.json; missing keys return the supplied default or nil.

**Parameters**

- `key string Literal key; dots do not create nested objects. Prefix keys with your plugin name.`
- `default? PreferenceValue`

**Returns**

- `PreferenceValue|nil`

**Call example**

```lua
local enabled = editor.prefs.get("my_plugin.enabled", true)
```

<a id="api-prefs-set"></a>

## `editor.prefs.set(key, value)`

Saves immediately. Tables, nil, functions, and nonfinite numbers are rejected.

**Parameters**

- `key string`
- `value PreferenceValue`

**Call example**

```lua
editor.prefs.set("my_plugin.enabled", false)
```

<a id="api-prefs-has"></a>

## `editor.prefs.has(key)`

**Parameters**

- `key string`

**Returns**

- `boolean`

**Call example**

```lua
local customized = editor.prefs.has("my_plugin.enabled")
```

<a id="api-prefs-delete"></a>

## `editor.prefs.delete(key)`

**Parameters**

- `key string`

**Returns**

- `boolean removed`

**Call example**

```lua
local removed = editor.prefs.delete("my_plugin.enabled")
```

<a id="api-plugins-list"></a>

## `editor.plugins.list()`

All discovered plugins in init.json order, including disabled plugins. Unlisted folders follow.

**Returns**

- `PluginInfo[]`

**Call example**

```lua
local plugins = editor.plugins.list()
```

<a id="api-plugins-set-enabled"></a>

## `editor.plugins.set_enabled(folder, enabled)`

Saves enabled to plugins/init.json without changing order; takes effect after restart.

**Parameters**

- `folder string`
- `enabled boolean`

**Returns**

- `boolean restart_required`

**Call example**

```lua
local restart_required = editor.plugins.set_enabled("my_plugin", true)
```

<a id="api-plugins-move"></a>

## `editor.plugins.move(folder, index)`

Moves a plugin in the global load order and saves init.json without changing enabled.

**Parameters**

- `folder string`
- `index integer One-based destination, including disabled plugins.`

**Returns**

- `boolean changed False when already at that position; invalid index raises an error.`

**Call example**

```lua
local changed = editor.plugins.move("my_plugin", 2)
```

<a id="api-plugins-settings"></a>

## `editor.plugins.settings(folder, include_defaults)`

Returns saved overrides by default; include_defaults=true adds declared defaults.

**Parameters**

- `folder string`
- `include_defaults? boolean Default false; reading defaults does not save them.`

**Returns**

- `PluginSetting[]`

**Call example**

```lua
local settings = editor.plugins.settings("my_plugin", true)
```

<a id="api-plugins-set-setting"></a>

## `editor.plugins.set_setting(folder, key, value)`

Saves a value of the declared type. Matching the default removes the override.

**Parameters**

- `folder string`
- `key string`
- `value PreferenceValue`

**Call example**

```lua
editor.plugins.set_setting("my_plugin", "enabled", true)
```

<a id="api-plugins-reset-setting"></a>

## `editor.plugins.reset_setting(folder, key)`

**Parameters**

- `folder string`
- `key string`

**Returns**

- `boolean removed`

**Call example**

```lua
editor.plugins.reset_setting("my_plugin", "enabled")
```

<a id="api-plugins-register-settings"></a>

## `editor.plugins.register_settings(folder, factory)`

Registers a custom settings window for a loaded plugin.
Both the Plugins list and editor.plugin_settings use this factory.
Passing nil unregisters the factory; the standard value editor is the fallback.

**Parameters**

- `folder string`
- `factory? fun(plugin:PluginInfo):integer`

**Call example**

```lua
editor.plugins.register_settings("my_plugin", function(plugin)
    return editor.window({title=plugin.name .. " settings"}, function()
        editor.create_text("Custom controls")
    end)
end)
```

<a id="api-plugins-export"></a>

## `editor.plugins.export(name, api)`

Publishes an API table for plugins loaded later. Duplicate names raise an error.

**Parameters**

- `name string`
- `api table`

**Call example**

```lua
editor.plugins.export("my_plugin", {answer=function() return 42 end})
```

<a id="api-plugins-require"></a>

## `editor.plugins.require(name)`

Returns an earlier plugin's API; a missing provider raises a descriptive error.

**Parameters**

- `name string`

**Returns**

- `table`

**Call example**

```lua
local host = editor.plugins.require("default")
```

<a id="api-checkbox-checked"></a>

## `checkbox:checked()`

**Returns**

- `boolean`

**Call example**

```lua
local enabled = checkbox:checked()
```

<a id="api-checkbox-set-checked"></a>

## `checkbox:set_checked(value)`

Updates state without invoking on_change.

**Parameters**

- `value boolean`

**Call example**

```lua
checkbox:set_checked(false)
```

<a id="api-editor-checkbox"></a>

## `editor.checkbox(options, on_change)`

A checkbox built from an ordinary button and text. Space/Enter follow window focus.
on_change receives the new value; returning false rejects the toggle.

**Parameters**

- `options UiCheckboxOptions`
- `on_change? fun(checked:boolean):boolean|nil`

**Returns**

- `UiCheckbox`

**Call example**

```lua
local checkbox = editor.checkbox({text="Enabled", checked=true}, function(value)
    editor.prefs.set("my_plugin.enabled", value)
end)
```

<a id="api-editor-create-text"></a>

## `editor.create_text(text, options)`

Creates text in the current container, or in the top region outside a container block.

**Parameters**

- `text string`
- `options? UiTextOptions`

**Returns**

- `integer id`

**Call example**

```lua
local label = editor.create_text("Hello", {region="top", style={bold=true}})
```

<a id="api-editor-create-editor"></a>

## `editor.create_editor(options)`

Creates a document control with its own cursor, selection, and scrolling.
Omitting document_id creates an empty document. Size defaults to fill/fill.
Typing, Enter, Backspace/Delete, terminal paste, Ctrl+Z, and Ctrl+Y use the core.

**Parameters**

- `options UiEditorOptions`

**Returns**

- `integer id`

**Call example**

```lua
local view = editor.create_editor({region="center", width="fill", height="fill"})
```

<a id="api-generatededitor-set-text"></a>

## `output:set_text(text, completed)`

Replaces generated content asynchronously. This API cannot modify an ordinary document.
Invokes the callback after applying the change; a closed or rebound control returns false/error.

**Parameters**

- `text string`
- `completed? fun(applied:boolean,error:string|nil)`

**Call example**

```lua
output:set_text("Latest frame", function(applied, error) end)
```

<a id="api-editor-create-generated-editor"></a>

## `editor.create_generated_editor(options)`

Uses a dedicated read-only text buffer for generated text, without user edits or Save.
The last view owns the document lifetime; removing that view releases the document.

**Parameters**

- `options? UiEditorOptions`

**Returns**

- `GeneratedEditor`

**Call example**

```lua
local output = editor.create_generated_editor({region="center"})
```

<a id="api-editor-set-generated-text"></a>

## `editor.set_generated_text(view, text, expected_document, completed)`

Low-level request; normally called through GeneratedEditor:set_text.

**Parameters**

- `view integer`
- `text string`
- `expected_document integer|nil`
- `completed fun(status:table|nil,error:string|nil)`

**Call example**

```lua
editor.set_generated_text(output.view, "Latest output", nil, function(status, error) end)
```

<a id="api-editor-set-line-numbers"></a>

## `editor.set_line_numbers(id, enabled)`

Changes only this EditorView's display; document text and history are preserved.

**Parameters**

- `id integer Editor node ID.`
- `enabled boolean`

**Call example**

```lua
editor.set_line_numbers(view, true)
```

<a id="api-editor-create-scrollbar"></a>

## `editor.create_scrollbar(options)`

Creates a scrollbar bound to target. Auto-hiding returns its space to layout.
foreground colors the thumb; background colors the track. Click and drag are handled automatically.
Defaults: vertical uses 1/fill, horizontal uses fill/1, and auto_hide=true.

**Parameters**

- `options UiScrollbarOptions`

**Returns**

- `integer id`

**Call example**

```lua
local scrollbar = editor.create_scrollbar({target=view, orientation="vertical", auto_hide=true})
```

<a id="api-editor-row"></a>

## `editor.row(options, body)`

Creates a horizontal container and immediately executes the block that adds its children.
Defaults to width='fill', height='auto', gap=0. Restores the parent after the block.

**Parameters**

- `options UiNodeOptions`
- `body fun(id: integer)`

**Returns**

- `integer id`

**Call example**

```lua
local row = editor.row({height=1, gap=1}, function()
    editor.create_text("Left", {width=12})
    editor.create_text("Right", {width=12})
end)
```

<a id="api-editor-column"></a>

## `editor.column(options, body)`

Creates a vertical container with the same option rules as row.

**Parameters**

- `options UiNodeOptions`
- `body fun(id: integer)`

**Returns**

- `integer id`

**Call example**

```lua
local panel = editor.column({height="auto", gap=1}, function()
    editor.create_text("First")
    editor.create_text("Second")
end)
```

<a id="api-editor-create-button"></a>

## `editor.create_button(options, callback)`

Creates a button container. Add its label with create_text and parent=id.

**Parameters**

- `options UiButtonOptions`
- `callback fun()`

**Returns**

- `integer id`

**Call example**

```lua
local button = editor.create_button({width=16}, function()
    editor.set_text(label, "Clicked")
end)
editor.create_text("Run", {parent=button})
```

<a id="api-editor-masked-row"></a>

## `editor.masked_row(options, body)`

A clipped horizontal container. Cells width specifies the original content width
even when the parent grants less space. Rendering and hit-testing share the same clip.

**Parameters**

- `options UiNodeOptions`
- `body fun(id:integer)`

**Returns**

- `integer`

**Call example**

```lua
local strip = editor.masked_row({width="fill", height=1}, function()
    editor.create_text("Clipped content", {width=60})
end)
```

<a id="api-editor-move-child"></a>

## `editor.move_child(id, index)`

Reorders an existing child while preserving its ID and event handlers.

**Parameters**

- `id integer`
- `index integer One-based index within the current parent.`

**Call example**

```lua
editor.move_child(child, 1)
```

<a id="api-editor-on-pointer"></a>

## `editor.on_pointer(id, callback, options)`

Subscribes a node to dragging or the mouse wheel. Drag buttons require draggable=true.
wheel=true captures the wheel over the subtree before editor scrolling handles it.
Dragging keeps mouse capture until release and suppresses the ordinary click afterward.

**Parameters**

- `id integer`
- `callback fun(event:{kind:'start'|'move'|'end'|'middle_click'|'wheel',x:integer,y:integer,delta_x:integer,delta_y:integer})`
- `options? {wheel?:boolean}`

**Call example**

```lua
editor.on_pointer(button, function(event)
    if event.kind == "middle_click" then editor.set_text(label, "Middle click") end
end, {wheel=true})
```

<a id="api-editor-popup"></a>

## `editor.popup(options, body)`

Creates a root popup with a fullscreen input backdrop and a content panel.
anchor places the panel relative to a node; position specifies root coordinates.
Defaults to width=24 and height='auto'; without anchor/position, starts at (0,0).
The body receives the popup ID and creates children inside its panel.
Escape or an outside click closes the popup and consumes input. Arrows/Tab select; Enter activates.

**Parameters**

- `options UiPopupOptions`
- `body fun(popup: integer)`

**Returns**

- `integer popup`

**Call example**

```lua
local popup = editor.popup({anchor=button, placement="below_start", width=24}, function()
    editor.create_text("Popup content")
end)
```

<a id="api-editor-close-popup"></a>

## `editor.close_popup(popup)`

Closes a popup, its panel, and its content. Repeated calls are allowed.

**Parameters**

- `popup integer`

**Call example**

```lua
editor.close_popup(popup)
```

<a id="api-editor-dialog"></a>

## `editor.dialog(options, body, on_cancel)`

Creates a modal Dialog above ordinary popups. The body builds the panel content.
Consumes outside clicks, typing, and paste. Losing terminal focus does not close the dialog.
Escape closes the window and invokes on_cancel when supplied.
Tab/Shift+Tab and arrows select buttons; Enter/Space activates the focused button.

**Parameters**

- `options UiDialogOptions`
- `body fun(dialog: integer)`
- `on_cancel? fun()`

**Returns**

- `integer dialog`

**Call example**

```lua
local dialog = editor.dialog({width=40}, function()
    editor.create_text("Modal content")
end, function() end)
```

<a id="api-editor-close-dialog"></a>

## `editor.close_dialog(dialog)`

Closes a Dialog without invoking on_cancel. Repeated calls are allowed.

**Parameters**

- `dialog integer`

**Call example**

```lua
editor.close_dialog(dialog)
```

<a id="api-editor-window"></a>

## `editor.window(options, body, on_cancel)`

A window with a title and content area. The body creates ordinary controls.
Dialog manages modality; Window adds a title bar and padding.
The body receives the window ID and a content container ID for adding controls later.

**Parameters**

- `options UiWindowOptions`
- `body fun(window: integer, content: integer)`
- `on_cancel? fun()`

**Returns**

- `integer window`
- `integer content`

**Call example**

```lua
local window, content = editor.window({title="Tools", width=48, padding=1}, function()
    editor.create_text("Window content")
end, function() end)
```

<a id="api-editor-close-window"></a>

## `editor.close_window(window)`

Closes a window and its controls without invoking on_cancel.

**Parameters**

- `window integer`

**Call example**

```lua
editor.close_window(window)
```

<a id="api-editor-set-window-header"></a>

## `editor.set_window_header(window, header, draggable)`

Low-level Dialog header registration, normally called by editor.window.
The header must belong to this window's panel. Its buttons do not initiate dragging.

**Parameters**

- `window integer`
- `header integer`
- `draggable boolean`

**Call example**

```lua
editor.set_window_header(window, header, true) -- header must belong to this window
```

<a id="api-editor-message-box"></a>

## `editor.message_box(options, callback)`

A window with a title, message, and buttons. The first choice receives focus.
The callback receives the selected button ID, or cancel on Escape, at most once.
Callback errors are logged and their queued UI changes rolled back; the window still closes.
Programmatic close_dialog/remove does not invoke the result callback.

**Parameters**

- `options UiMessageBoxOptions`
- `callback fun(action: string)`

**Returns**

- `integer dialog`

**Call example**

```lua
editor.message_box({title="Notice", text="Hello",
    buttons={{id="ok",text="OK"}}, cancel="ok"}, function(choice) end)
```

<a id="api-editor-new-document"></a>

## `editor.new_document(view, completed)`

Replaces this view's document with a new one. Unsaved changes require
confirmation. Saving an unnamed document opens the native Save dialog,
or a TUI path prompt when no graphical environment is available.
Cancellation or write failure leaves the original document open.

**Parameters**

- `view integer Editor node ID.`
- `completed? fun(status:table|nil,error:string|nil)`

**Call example**

```lua
editor.new_document(view, function(status, error) end)
```

<a id="api-editor-open-document"></a>

## `editor.open_document(view, completed, path)`

Opens a UTF-8 file through the native dialog after checking unsaved changes.
Prompts for a path in the TUI without a graphical environment. Cancel/read errors preserve the document.

**Parameters**

- `view integer Editor node ID.`
- `completed? fun(status:table|nil,error:string|nil)`
- `path? string Supplied file path; skips the chooser while retaining unsaved-change checks.`

**Call example**

```lua
editor.open_document(view, function(status, error) end, "notes.txt")
```

<a id="api-editor-save-document"></a>

## `editor.save_document(view, completed)`

Saves to the current path, or opens a Save dialog for an unnamed document.
Preserves the document, cursor, selection, and Undo history.

**Parameters**

- `view integer Editor node ID.`
- `completed? fun(status:table|nil,error:string|nil)`

**Call example**

```lua
editor.save_document(view, function(status, error) end)
```

<a id="api-editor-save-document-as"></a>

## `editor.save_document_as(view, completed)`

Always requests a destination. Updates the document path only after a successful write.
Cancellation or failure preserves the original path and unsaved state.

**Parameters**

- `view integer Editor node ID.`
- `completed? fun(status:table|nil,error:string|nil)`

**Call example**

```lua
editor.save_document_as(view, function(status, error) end)
```

<a id="api-editor-close-document"></a>

## `editor.close_document(view, completed)`

Closes a view, offering Save / Don't Save / Cancel for a modified document.
Closes the Document itself once UiTree contains no remaining views of it.

**Parameters**

- `view integer`
- `completed? fun(status:table|nil,error:string|nil)`

**Call example**

```lua
editor.close_document(view, function(status, error) end)
```

<a id="api-editor-tabs"></a>

## `editor.tabs(options)`

Creates a tab strip and an arbitrary content area inside one container.
Defaults to fill/fill and works inside row/column/window or a named region.
Includes reordering, clipping, wheel scrolling, and an overflow popup. Creates no documents.

**Parameters**

- `options? UiTabsOptions`

**Returns**

- `UiTabs`

**Call example**

```lua
local tabs = editor.tabs({region="center", height="fill"})
```

<a id="api-tabs-add"></a>

## `tabs:add(options, body)`

Runs the body once; newly created controls belong to the tab automatically.
Use parent=tab.content when adding controls later.

**Parameters**

- `options UiTabOptions`
- `body fun(tab:UiTab)`

**Returns**

- `UiTab`

**Call example**

```lua
local tab = tabs:add({title="Tools"}, function(tab) editor.create_text("Content") end)
```

<a id="api-tabs-select"></a>

## `tabs:select(tab)`

**Parameters**

- `tab UiTab`

**Returns**

- `boolean accepted False for a removed tab or a tab from another control.`

**Call example**

```lua
local selected = tabs:select(tab)
```

<a id="api-tabs-active"></a>

## `tabs:active()`

**Returns**

- `UiTab|nil`

**Call example**

```lua
local tab = tabs:active()
```

<a id="api-tabs-items"></a>

## `tabs:items()`

Returns a copy of the current ordered list. The tab objects themselves are shared.

**Returns**

- `UiTab[]`

**Call example**

```lua
local items = tabs:items()
```

<a id="api-tabs-set-title"></a>

## `tabs:set_title(tab, title)`

**Parameters**

- `tab UiTab`
- `title string`

**Returns**

- `boolean accepted`

**Call example**

```lua
tabs:set_title(tab, "Updated")
```

<a id="api-tabs-move"></a>

## `tabs:move(tab, index)`

**Parameters**

- `tab UiTab`
- `index integer One-based destination in this control; invalid index raises an error.`

**Returns**

- `boolean accepted`

**Call example**

```lua
tabs:move(tab, 1)
```

<a id="api-tabs-close"></a>

## `tabs:close(tab)`

Requests closure. The callback may defer the decision or leave the tab open.

**Parameters**

- `tab UiTab`

**Returns**

- `boolean accepted False for a removed/foreign tab or closable=false.`

**Call example**

```lua
tabs:close(tab) -- requests on_close when supplied
```

<a id="api-tabs-remove"></a>

## `tabs:remove(tab)`

Removes the tab and its content without on_close. Removing the last tab leaves the control empty.

**Parameters**

- `tab UiTab`

**Returns**

- `boolean removed`

**Call example**

```lua
tabs:remove(tab) -- immediate removal without on_close
```

<a id="api-tabs-next"></a>

## `tabs:next()`

**Returns**

- `boolean selected False when empty/destroyed.`

**Call example**

```lua
tabs:next()
```

<a id="api-tabs-previous"></a>

## `tabs:previous()`

**Returns**

- `boolean selected`

**Call example**

```lua
tabs:previous()
```

<a id="api-tabs-destroy"></a>

## `tabs:destroy()`

Removes the entire control and its popup. Repeated calls are allowed; on_close is not invoked.

**Call example**

```lua
tabs:destroy()
```

<a id="api-editor-document-tabs"></a>

## `editor.document_tabs(options)`

Creates editor.tabs with independent editor views inside parent.
Updates file names after Open/Save As. Closing the last document creates an empty tab.

**Parameters**

- `options {parent:integer,editor_style?:UiStyle,scrollbar_style?:UiStyle,style?:UiStyle,bar_style?:UiStyle,tab_style?:UiStyle,active_tab_style?:UiStyle,content_style?:UiStyle,line_numbers?:boolean,startup_files?:string[]}`

**Returns**

- `DocumentTabs controller`

**Call example**

```lua
local documents = editor.document_tabs({parent=panel, line_numbers=true})
```

<a id="api-documenttabs-create-tab"></a>

## `documents.create_tab(options, body)`

Adds arbitrary hosted content to this document-tab host, without creating an editable document.

**Parameters**

- `options {title:string,on_close?:fun(tab:HostedTab):boolean|nil}`
- `body fun(tab:HostedTab)`

**Returns**

- `HostedTab`

**Call example**

```lua
local tab = documents.create_tab({title="Tools"}, function() editor.create_text("Content") end)
```

<a id="api-documenttabs-new"></a>

## `documents.new()`

Creates a fresh editable document tab.

**Call example**

```lua
documents.new()
```

<a id="api-documenttabs-open"></a>

## `documents.open(path)`

Opens a supplied path in a new tab, or shows the file chooser when omitted.

**Parameters**

- `path? string`

**Call example**

```lua
documents.open("notes.txt")
```

<a id="api-documenttabs-save"></a>

## `documents.save()`

Saves the active document tab, asking for a path when unnamed.

**Call example**

```lua
documents.save()
```

<a id="api-documenttabs-save-as"></a>

## `documents.save_as()`

Asks for a new path for the active document tab.

**Call example**

```lua
documents.save_as()
```

<a id="api-documenttabs-next"></a>

## `documents.next()`

Selects the next document tab.

**Call example**

```lua
documents.next()
```

<a id="api-documenttabs-previous"></a>

## `documents.previous()`

Selects the previous document tab.

**Call example**

```lua
documents.previous()
```

<a id="api-documenttabs-set-line-numbers"></a>

## `documents.set_line_numbers(enabled)`

Updates existing views and the default for views created by this controller.

**Parameters**

- `enabled boolean`

**Call example**

```lua
documents.set_line_numbers(true)
```

<a id="api-hostedtab-is-open"></a>

## `tab:is_open()`

**Returns**

- `boolean`

**Call example**

```lua
if tab:is_open() then --[[ continue feature work ]] end
```

<a id="api-hostedtab-set-title"></a>

## `tab:set_title(title)`

**Parameters**

- `title string`

**Returns**

- `boolean accepted`

**Call example**

```lua
tab:set_title("Updated")
```

<a id="api-hostedtab-select"></a>

## `tab:select()`

**Returns**

- `boolean selected`

**Call example**

```lua
tab:select()
```

<a id="api-hostedtab-close"></a>

## `tab:close()`

**Returns**

- `boolean closed`

**Call example**

```lua
tab:close()
```

<a id="api-defaultplugin-create-tab"></a>

## `host.create_tab(options, body)`

The default plugin exports this table: local host=editor.plugins.require('default').
Creates a tab with arbitrary controls. Runs the body once with tab.content.
Invokes on_close before closing; returning false leaves the tab open.

**Parameters**

- `options HostedTabOptions`
- `body fun(tab:UiTab)`

**Returns**

- `HostedTab`

**Call example**

```lua
local host = editor.plugins.require("default")
local tab = host.create_tab({title="Tools"}, function() editor.create_text("Content") end)
```

<a id="api-editor-on-document-state"></a>

## `editor.on_document_state(view, callback)`

Subscribes to a view's document state: ID, version, dirty flag, and path.
Receives initial state and changes, including Save/Save As and background edits.
Removing the view releases its handler. Only one handler is registered per view.

**Parameters**

- `view integer`
- `callback fun(state:{document_id:integer,version:integer,dirty:boolean,path?:string})`

**Call example**

```lua
editor.on_document_state(view, function(status)
    -- Observe path, dirty flag, document ID, version, and outcome.
end)
```

<a id="api-editor-on-layout"></a>

## `editor.on_layout(id, callback)`

Invokes the callback after layout and whenever geometry changes, including resize.
Dimensions use terminal cells. Hidden nodes report width/height as zero.
Removing the UI node releases its handler. Callback UI commands apply on the next frame.

**Parameters**

- `id integer`
- `callback fun(layout:UiLayoutSnapshot)`

**Call example**

```lua
editor.on_layout(owner, function(rect)
    editor.set_text(label, tostring(rect.width) .. " cells")
end)
```

<a id="api-editor-text-width"></a>

## `editor.text_width(text)`

Unicode text width in terminal cells without line wrapping.

**Parameters**

- `text string`

**Returns**

- `integer`

**Call example**

```lua
local cells = editor.text_width("Hello")
```

<a id="api-editor-text-height"></a>

## `editor.text_height(text, width)`

Text height when wrapped to the supplied width, as with wrap=true.

**Parameters**

- `text string`
- `width integer`

**Returns**

- `integer`

**Call example**

```lua
local rows = editor.text_height("A wrapped label", 8)
```

<a id="api-editor-plugin-list"></a>

## `editor.plugin_list(options)`

A plugin list with checkboxes, descriptions, and Settings, built from ordinary controls.

**Parameters**

- `options UiNodeOptions`

**Returns**

- `integer root`

**Call example**

```lua
local list = editor.plugin_list({parent=panel, width="fill", height="fill"})
```

<a id="api-editor-plugin-settings"></a>

## `editor.plugin_settings(plugin)`

Opens a registered plugin settings window or the standard saved-override editor.
The standard editor with Reset is also available to disabled plugins.

**Parameters**

- `plugin PluginInfo`

**Returns**

- `integer window`

**Call example**

```lua
editor.plugin_settings({folder="my_plugin", name="My plugin"})
```

<a id="api-editor-set-visible"></a>

## `editor.set_visible(id, visible)`

**Parameters**

- `id integer`
- `visible boolean`

**Call example**

```lua
editor.set_visible(panel, false)
```

<a id="api-editor-remove"></a>

## `editor.remove(id)`

Removes a UI subtree. Use close_document for document views that need save confirmation.

**Parameters**

- `id integer`

**Call example**

```lua
editor.remove(panel) -- direct UI removal, not a document close workflow
```

<a id="api-editor-request-exit"></a>

## `editor.request_exit()`

Requests exit after checking every open document. Each modified document
offers Save / Don't Save / Cancel. Exits only after all decisions are complete.
Cancellation, errors, or document/version changes cancel the exit request.

**Call example**

```lua
editor.request_exit() -- asks about every unsaved ordinary document
```

<a id="api-editor-input-box"></a>

## `editor.input_box(options, callback)`

Single-line modal input; the callback receives a string, or nil on cancellation.

**Parameters**

- `options UiWindowOptions|{text?:string,value?:string,confirm_text?:string,allow_empty?:boolean}`
- `callback fun(value: string|nil)`

**Returns**

- `integer window`

**Call example**

```lua
editor.input_box({title="Name", text="Enter a name:", value="Reader"}, function(value)
    if value then editor.set_text(label, value) end
end)
```

<a id="api-editor-document-request"></a>

## `editor.document_request(view, options, callback)`

Low-level asynchronous document-state and document-operation request.

**Parameters**

- `view integer`
- `options {action:'inspect'|'new'|'open'|'close'|'save'|'save_as'|'inspect_exit'|'save_for_exit'|'exit',document_id?:integer,version?:integer,save?:boolean,path?:string,open_path?:string,documents?:table[]}`
- `callback fun(status: {document_id:integer,version:integer,dirty:boolean,path?:string,outcome:'ready'|'closed'|'needs_path'|'needs_open_path'|'cancelled'|'exit_ready',documents:table[]}|nil, error: string|nil)`

**Call example**

```lua
editor.document_request(view, {action="inspect"}, function(status, error) end)
```

<a id="api-editor-set-window-input"></a>

## `editor.set_window_input(window, input, callback)`

Assigns a single-line input handler to a control inside a Dialog.

**Parameters**

- `window integer`
- `input integer`
- `callback fun(key:string,text:string|nil)`

**Call example**

```lua
editor.set_window_input(window, input.root, function(key, text)
    -- Low-level field input override; prefer text_input for ordinary forms.
end)
```

<a id="api-editor-set-z-index"></a>

## `editor.set_z_index(id, z_index)`

Changes a node's stacking order among siblings without changing layout.

**Parameters**

- `id integer`
- `z_index integer`

**Call example**

```lua
editor.set_z_index(panel, 10)
```

<a id="api-editor-set-text"></a>

## `editor.set_text(id, text, wrap)`

Updates the contents of a text node.

**Parameters**

- `id integer`
- `text string`
- `wrap? boolean Default false.`

**Call example**

```lua
editor.set_text(label, "Updated", false)
```

<a id="api-editor-set-style"></a>

## `editor.set_style(id, style)`

Replaces the entire node style; omitted colors are inherited.

**Parameters**

- `id integer`
- `style UiStyle`

**Call example**

```lua
editor.set_style(label, {foreground={r=230,g=240,b=250}, bold=true})
```

<a id="api-editor-set-layout"></a>

## `editor.set_layout(id, layout)`

Replaces layout. Defaults to width='fill', height=1, gap=0.

**Parameters**

- `id integer`
- `layout UiLayoutOptions`

**Call example**

```lua
editor.set_layout(label, {width="fill", height=2})
```

<a id="api-editor-after"></a>

## `editor.after(delay_ms, callback)`

Invokes the function once after the supplied delay in milliseconds.

**Parameters**

- `delay_ms integer`
- `callback fun()`

**Call example**

```lua
editor.after(1000, function() editor.set_text(label, "One second later") end)
```

<a id="api-editor-now-ms"></a>

## `editor.now_ms()`

Milliseconds since the plugin runtime started. Each call samples the monotonic clock.

**Returns**

- `integer`

**Call example**

```lua
local started = editor.now_ms()
```

<a id="api-editor-open-file"></a>

## `editor.open_file(path)`

Opens an existing file in the associated Windows, macOS, or Linux application.
On macOS/Linux, success means the system launcher was started.
Resolves relative paths against the application's working directory.

**Parameters**

- `path string`

**Call example**

```lua
local ok, error = pcall(editor.open_file, editor.app.resource_path("plugins/my_plugin/manual.pdf"))
```

<a id="api-editor-register-command"></a>

## `editor.register_command(name, callback)`

Registers a named command. Empty or duplicate names raise an error.

**Parameters**

- `name string`
- `callback fun()`

**Call example**

```lua
editor.register_command("my_plugin.show", function() editor.set_text(label, "Command") end)
```

<a id="api-editor-unregister-command"></a>

## `editor.unregister_command(name)`

Removes a command, its bindings, and its queued invocations.

**Parameters**

- `name string`

**Returns**

- `boolean removed`

**Call example**

```lua
local removed = editor.unregister_command("my_plugin.show")
```

<a id="api-editor-bind-key"></a>

## `editor.bind_key(shortcut, command, options)`

Binds keys to a registered command. Context defaults to 'global'.
Existing bindings require replace=true. Key repeat defaults to disabled.
Latin bindings also match the terminal's base-layout key.
Legacy input uses OS layout tables on Windows and standard RU/UA positions on Linux/macOS.
An explicit Unicode key binding takes precedence.
Examples: Ctrl+K, Ctrl+Shift+Z, Alt+F5, Shift+Tab, Ctrl+Insert, Ctrl+Plus.

**Parameters**

- `shortcut string`
- `command string`
- `options? { context?: 'global'|'editor', replace?: boolean, allow_repeat?: boolean }`

**Returns**

- `integer binding`

**Call example**

```lua
local binding = editor.bind_key("Ctrl+Alt+K", "my_plugin.show", {context="global"})
```

<a id="api-editor-unbind-key"></a>

## `editor.unbind_key(binding)`

Removes the binding identified by the ID returned from bind_key.

**Parameters**

- `binding integer`

**Returns**

- `boolean removed`

**Call example**

```lua
local removed = editor.unbind_key(binding)
```

<a id="api-editor-run-command"></a>

## `editor.run_command(command)`

Queues a command for application execution, including from a button callback.
Does not invoke the handler recursively inside the current Lua callback.

**Parameters**

- `command string`

**Call example**

```lua
editor.run_command("my_plugin.show")
```

<a id="api-application-arguments"></a>

## `editor.app.arguments()`

Returns a new array of native encoded arguments, excluding the executable.

**Returns**

- `string[]`

**Call example**

```lua
local arguments = editor.app.arguments()
```

<a id="api-application-files"></a>

## `editor.app.files()`

Returns absolute UTF-8 file paths in argument order and errors for unsupported paths.
Options use --name=value. Use -- before filenames that start with a dash.

**Returns**

- `string[] paths`
- `string[] errors`

**Call example**

```lua
local paths, errors = editor.app.files()
```

<a id="api-application-resource-path"></a>

## `editor.app.resource_path(relative)`

Resolves an application resource independently of the launch directory.

**Parameters**

- `relative string`

**Returns**

- `string`

**Call example**

```lua
local path = editor.app.resource_path("plugins/my_plugin/data.txt")
```
