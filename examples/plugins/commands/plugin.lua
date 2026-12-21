local host = editor.plugins.require("default")
editor.register_command("example_commands.show", function()
    editor.message_box({
        title = "Example command",
        text = "Invoked by name or shortcut",
        buttons = { { id = "ok", text = "OK" } },
        cancel = "ok",
    }, function() end)
end)
editor.bind_key("Ctrl+Alt+K", "example_commands.show", { context = "global" })
local item
item = host.status_bar:add_button({ text = "Commands" }, function()
    editor.popup({ anchor = item.root, placement = "above_start", width = 28 }, function(popup)
        local action = editor.create_button({ height = 1 }, function()
            editor.close_popup(popup)
            editor.run_command("example_commands.show")
        end)
        editor.create_text("Show example", { parent = action })
    end)
end)
