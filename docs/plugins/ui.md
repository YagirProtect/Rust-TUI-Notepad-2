# Compose an interface

[Plugin manual](README.md) · [Control reference](api/reference.md) · [Options](api/types.md)

## Placement and size

Use `row` for horizontal flow and `column` for vertical flow. A container body runs once;
controls created inside inherit it as their parent. Supply `parent` to override it, a
`region` to attach to top/bottom/left/right/center, or `root = true` for a root control.
Do not combine parent, region, and root placement. Outside a container, ordinary controls
default to the top region.

```lua
editor.column({ region = "center", height = "fill", gap = 1 }, function(panel)
    editor.create_text("Tools", { style = { bold = true } })
    editor.row({ height = 1, gap = 1 }, function()
        local action = editor.create_button({ width = 12 }, function()
            editor.create_text("Added later", { parent = panel })
        end)
        editor.create_text("Add", { parent = action, style = { align = "center" } })
    end)
end)
```

Widths/heights accept a nonnegative cell count, `"auto"`, or `"fill"`. Containers default
to fill width/auto height; ordinary labels default to fill width/one row. `gap` is in cells.
Auto measures content; Fill consumes allocated space. Text wrapping affects natural height
when enabled. A tiny terminal can clip controls; it does not create extra screen space.

`position = {x=…, y=…}` excludes a control from normal flow and places it relative to
parent bounds. `anchor` plus `placement` positions relative to another control; position
and anchor are mutually exclusive. `z_index` orders siblings within a layer. Modal dialogs
stay above ordinary popups; a large numeric z-index does not bypass modal input handling.

## Styles and updates

```lua
local style = {
    foreground = { r = 235, g = 240, b = 250 },
    background = { r = 45, g = 65, b = 90 },
    bold = true, align = "center", vertical_align = "center",
}
editor.set_style(label, style)
editor.set_text(label, "Updated", false)
```

Colors accept RGB tables, indexed terminal colors, or `"default"`. Styles inherit through
containers. Button hover/press treatment is applied by the host, without modifying your
stored style. `set_style`, `set_layout`, and `set_text` replace their respective values;
omitted properties use API defaults rather than a guaranteed field-by-field merge.
`set_text` is for a Text node, not a document buffer.

## Fields and checkboxes

Use `text_input` for form data, not an editable document. It returns an object with
`get_value`, `set_value`, `select_all`, `commit`, and `cancel`. `on_change` observes the
draft; returning false from `on_submit` rejects committing it. Single-line Enter/blur
submit; multiline Enter inserts LF. Use `on_key` to consume specific keys explicitly.
The form field has selection/navigation but no document Undo history.

`checkbox(options, on_change)` returns an object with `checked()` and `set_checked()`.
Return false from `on_change` to reject the new value, for example if persistence failed.
Programmatic setters do not simulate a user's click.

## Popups and windows

```lua
editor.popup({ anchor = button, placement = "below_start", width = 24 }, function(popup)
    local close = editor.create_button({ height = 1 }, function()
        editor.close_popup(popup)
    end)
    editor.create_text("Dismiss", { parent = close })
end)
```

Popups own their backdrop and outside-click dismissal. A dialog is modal input capture
plus a panel. `window` adds a title bar, optional cross, dragging, padding, and a content
container. `message_box` and `input_box` are ready-made compositions. `on_cancel` is for
user cancellation; explicit `close_window`/`remove` does not invoke it automatically.
Do not rely on a callback firing after programmatic destruction.

## Tabs, status, and scrollbars

`tabs` holds arbitrary controls. `tabs:add(options, body)` returns a tab with a content ID;
switching hides content, and reordering preserves it. Controller methods use `:`. An
`on_close` callback requests closure; you decide when to call `tabs:remove(tab)`. Direct
remove/destroy does not ask for confirmation. A `document_tabs` controller adds document
creation, file workflows, titles, and save confirmation. It uses dot-style methods:
`controller.open(path)`, `controller.save()`, `controller.new()`.

`status_bar` provides `add_text`/`add_button`; items can change caption/style or remove
themselves. Prefer adding to the default provider's status bar over creating a second bar
when contributing to the default interface. See [Interop](interop.md).

For an editor with both scrollbars, put the editor and vertical scrollbar in a Row, then
put that Row and the horizontal scrollbar in a Column. Both scrollbars target the view ID.
Auto-hide returns their space to the editor and handles one scrollbar causing overflow
on the other axis. Generated-editor and document-tab controls provide higher-level choices.

`on_layout` reports computed geometry; `on_pointer` reports pointer gestures. These
callbacks are owned by the subscribed node. `text_width`/`text_height` measure displayed
text in terminal cells; use them rather than `#text` for label sizing.
