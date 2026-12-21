local file_items = {
    { title = "  New", command = "file.new" },
    { title = "  Open...", command = "file.open" },
    { title = "  Save", command = "file.save" },
    { title = "  Save As...", command = "file.save_as" },
    { separator = true },
    { title = "  Settings", command = "app.settings" },
    { separator = true },
    { title = "  Exit", command = "app.exit" },
}

local edit_items = {
    { title = "  Undo", command = "editor.undo" },
    { title = "  Redo", command = "editor.redo" },
    { separator = true },
    { title = "  Cut", command = "editor.cut" },
    { title = "  Copy", command = "editor.copy" },
    { title = "  Paste", command = "editor.paste" },
    { separator = true },
    { title = "  Select All", command = "editor.select_all" },
    { separator = true },
    { title = "  Find...", command = "editor.find" },
    { title = "  Replace...", command = "editor.replace" },
}

local function open_menu(anchor, items)
    editor.popup({
        anchor = anchor,
        placement = "below_start",
        width = 24,
        height = "auto",
        style = {
            foreground = { r = 230, g = 235, b = 245 },
            background = { r = 44, g = 52, b = 68 },
        },
    }, function(popup)
        for _, item in ipairs(items) do
            if item.separator then
                editor.create_text("", { height = 1 })
            else
                local button = editor.create_button({ height = 1 }, function()
                    editor.close_popup(popup)
                    editor.run_command(item.command)
                end)
                editor.create_text(item.title, { parent = button })
            end
        end
    end)
end

return {
    file = function(anchor)
        open_menu(anchor, file_items)
    end,
    edit = function(anchor)
        open_menu(anchor, edit_items)
    end,
}
