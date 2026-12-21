local host = editor.plugins.require("default")
host.status_bar:add_button({ text = "Form" }, function()
    editor.window({ title = "Example form", width = 54, height = 15 }, function()
        local tabs = editor.tabs({ height = "fill" })
        tabs:add({ title = "Preferences", closable = false }, function()
            editor.create_text("Name (saved when submitted):")
            editor.text_input({ value = editor.prefs.get("forms.name", "Reader") }, function(value)
                if value == "" then
                    return false
                end
                editor.prefs.set("forms.name", value)
            end)
            editor.checkbox(
                { text = "Enabled", checked = editor.prefs.get("forms.enabled", true) },
                function(value)
                    editor.prefs.set("forms.enabled", value)
                end
            )
        end)
        tabs:add({ title = "Notes", closable = false, select = false }, function()
            editor.text_input(
                { multiline = true, height = 5, value = "Draft notes" },
                function() end
            )
        end)
    end)
end)
