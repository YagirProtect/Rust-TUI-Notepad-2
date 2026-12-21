-- The plugin defines placement and styling. The core owns document and cursor behavior.
local scrollbar_style = {
    foreground = { r = 75, g = 92, b = 120 },
    background = { r = 30, g = 36, b = 48 },
}
local tabs
local deck = editor.column({ region = "center", width = "fill", height = "fill" }, function() end)

local menus = require("default.menus")
local open_settings = require("default.settings")

editor.register_command("file.new", function()
    tabs.new()
end)
editor.bind_key("Ctrl+N", "file.new", { context = "editor" })
editor.register_command("file.open", function()
    tabs.open()
end)
editor.bind_key("Ctrl+O", "file.open", { context = "editor" })
editor.register_command("file.save", function()
    tabs.save()
end)
editor.bind_key("Ctrl+S", "file.save", { context = "editor" })
editor.register_command("file.save_as", function()
    tabs.save_as()
end)
editor.bind_key("Ctrl+Shift+S", "file.save_as", { context = "editor" })
editor.register_command("tabs.next", function()
    tabs.next()
end)
editor.bind_key("Ctrl+Tab", "tabs.next", { context = "editor" })
editor.register_command("tabs.previous", function()
    tabs.previous()
end)
editor.bind_key("Ctrl+Shift+Tab", "tabs.previous", { context = "editor" })
editor.register_command("app.exit", function()
    editor.request_exit()
end)
editor.register_command("app.settings", function()
    open_settings("Editor", tabs)
end)
editor.register_command("app.plugins", function()
    open_settings("Plugins", tabs)
end)

local function menu_button(title, on_click)
    local button
    button = editor.create_button({
        width = #title + 4,
        height = 1,
    }, function()
        if on_click then
            on_click(button)
        end
    end)

    editor.create_text(title, {
        parent = button,
        width = "fill",
        height = "fill",
        style = {
            align = "center",
            vertical_align = "center",
        },
    })
end

editor.row({
    region = "top",
    width = "fill",
    height = 1,
    gap = 0,
    style = {
        foreground = { r = 225, g = 232, b = 242 },
        background = { r = 44, g = 52, b = 68 },
    },
}, function()
    menu_button("File", menus.file)
    menu_button("Edit", menus.edit)
    menu_button("Plugins", function()
        editor.run_command("app.plugins")
    end)
    menu_button("About", function()
        editor.message_box({
            title = "NOTEPAD2",
            text = "A text editor with a Lua-powered interface.",
            width = 48,
            buttons = { { id = "close", text = "Close" } },
            cancel = "close",
        }, function() end)
    end)
end)

local startup_files, startup_errors = editor.app.files()
tabs = editor.document_tabs({
    startup_files = startup_files,
    parent = deck,
    line_numbers = editor.config.get().editor.line_numbers,
    scrollbar_style = scrollbar_style,
    editor_style = {
        foreground = { r = 230, g = 235, b = 245 },
        background = { r = 24, g = 28, b = 36 },
        selection_foreground = { r = 255, g = 255, b = 255 },
        selection_background = { r = 55, g = 95, b = 155 },
    },
})

local status_bar = editor.status_bar({
    style = {
        foreground = { r = 190, g = 202, b = 220 },
        background = { r = 35, g = 47, b = 65 },
    },
})
local document_status = status_bar:add_text({ text = "No document", width = "fill" })
local cursor_status = status_bar:add_text({ text = "" })
local active_editor
editor.on_editor_state(status_bar.root, function(state)
    active_editor = state
    if not state then
        document_status:set_text("No document")
        cursor_status:set_text("")
        return
    end
    local name = state.path and (state.path:match("([^/\\]+)$") or state.path)
        or (state.read_only and "Generated" or "Untitled")
    document_status:set_text(
        string.format(
            "%s%s | %d lines, %d chars%s",
            name,
            state.dirty and " *" or "",
            state.lines,
            state.characters,
            state.read_only and " | Read-only" or ""
        )
    )
    cursor_status:set_text(
        string.format(
            "Ln %d, Col %d%s",
            state.line,
            state.column,
            state.selected_characters > 0 and (" | Sel " .. state.selected_characters) or ""
        )
    )
end)

local find_window, last_query, last_match_case, last_replacement = nil, "", false, ""
local search_is_replace = false
local function open_search(replace)
    if not active_editor then
        return
    end
    local switching = find_window and find_window:is_open()
    if switching then
        if search_is_replace == replace then
            return
        end
        find_window.close()
    end
    search_is_replace = replace
    local open_dialog = replace and editor.replace_dialog or editor.find_dialog
    find_window = open_dialog({
        view = active_editor.view,
        document_id = active_editor.document_id,
        version = active_editor.version,
        position = active_editor.position,
        anchor = active_editor.anchor,
        query = last_query,
        match_case = last_match_case,
        replacement = last_replacement,
        seed_selection = not switching,
        on_switch = function(enabled)
            open_search(enabled)
        end,
    }, function(query, match_case, replacement)
        last_query, last_match_case, last_replacement = query, match_case, replacement
        find_window = nil
    end)
end
editor.register_command("editor.find", function()
    open_search(false)
end)
editor.bind_key("Ctrl+F", "editor.find", { context = "editor" })
editor.register_command("editor.replace", function()
    open_search(true)
end)
editor.bind_key("Ctrl+H", "editor.replace", { context = "editor" })

-- Other plugins use the exported tab host and status bar without accessing UiTree.
editor.plugins.export("default", {
    create_tab = function(options, body)
        return tabs.create_tab(options, body)
    end,
    status_bar = status_bar,
})

for _, message in ipairs(startup_errors) do
    editor.message_box({
        title = "Cannot open document",
        text = message,
        buttons = { { id = "close", text = "Close" } },
        cancel = "close",
    }, function() end)
end
