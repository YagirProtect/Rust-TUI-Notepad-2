-- Isolated document-operation API client; the default plugin now uses document tabs.
local view = editor.create_editor({ region = "center", width = "fill", height = "fill" })
for _, item in ipairs({
    { "file.new", editor.new_document, "Ctrl+N" },
    { "file.open", editor.open_document, "Ctrl+O" },
    { "file.save", editor.save_document, "Ctrl+S" },
    { "file.save_as", editor.save_document_as, "Ctrl+Shift+S" },
}) do
    editor.register_command(item[1], function()
        item[2](view)
    end)
    editor.bind_key(item[3], item[1], { context = "editor" })
end
editor.register_command("app.exit", function()
    editor.request_exit()
end)
editor.register_command("app.settings", function()
    editor.window({ title = "Settings" }, function() end)
end)
