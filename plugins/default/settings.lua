local settings_open = false
return function(section, tabs)
    if settings_open then
        return
    end
    local normal =
        { foreground = { r = 185, g = 195, b = 210 }, background = { r = 30, g = 36, b = 48 } }
    local selected =
        { foreground = { r = 245, g = 248, b = 255 }, background = { r = 48, g = 80, b = 112 } }
    editor.window({ title = "Settings", width = 78, height = 22, padding = 1 }, function(window)
        local pages, buttons = {}, {}
        local function select_page(name)
            for title, page in pairs(pages) do
                editor.set_visible(page, title == name)
                editor.set_style(buttons[title], title == name and selected or normal)
            end
        end
        editor.row({ width = "fill", height = "fill", gap = 2 }, function()
            editor.column({ width = 16, height = "fill", style = normal }, function()
                for _, name in ipairs({ "Editor", "Plugins" }) do
                    buttons[name] = editor.create_button({ height = 1 }, function()
                        select_page(name)
                    end)
                    editor.create_text("  " .. name, { parent = buttons[name] })
                end
            end)
            editor.column({ width = "fill", height = "fill" }, function()
                pages.Editor = editor.column({ width = "fill", height = "fill" }, function()
                    editor.create_text("Editor", { style = { bold = true } })
                    editor.create_text("")
                    editor.checkbox({
                        text = "Show line numbers",
                        checked = editor.config.get().editor.line_numbers,
                    }, function(enabled)
                        local settings = editor.config.get()
                        settings.editor.line_numbers = enabled
                        local ok, error = pcall(editor.config.save, settings)
                        if not ok then
                            editor.message_box({
                                title = "Error",
                                text = tostring(error),
                                buttons = { { id = "close", text = "Close" } },
                                cancel = "close",
                            }, function() end)
                            return false
                        end
                        tabs.set_line_numbers(enabled)
                    end)
                end)
                pages.Plugins = editor.column({ width = "fill", height = "fill" }, function()
                    editor.plugin_list({ width = "fill", height = "fill" })
                end)
            end)
        end)
        editor.row({ width = "fill", height = 1, gap = 1 }, function()
            editor.create_text("Changes are saved automatically.", { width = "fill" })
            local close = editor.create_button(
                { width = 12, height = 1, style = selected },
                function()
                    editor.close_window(window)
                    settings_open = false
                end
            )
            editor.create_text("Close", { parent = close, style = { align = "center" } })
        end)
        select_page(section)
    end, function()
        settings_open = false
    end)
    settings_open = true
end
