local editor, custom_editors = ...

-- A loaded plugin may provide its own settings window.
function editor.plugins.register_settings(folder, factory)
    assert(type(folder) == "string" and folder ~= "", "Plugin folder must be a nonempty string")
    assert(factory == nil or type(factory) == "function", "Settings editor must be a function")
    assert(
        factory == nil or custom_editors[folder] == nil,
        "Settings editor is already registered for " .. folder
    )
    custom_editors[folder] = factory
end

-- Show saved overrides by default; include defaults when editing all settings.
function editor.plugin_settings(plugin)
    local custom = custom_editors[plugin.folder]
    if custom then
        return custom(plugin)
    end
    local host, rows, label, heading
    local page, size, pages, closed = 1, 3, 1, false
    local render
    local show_defaults = false
    local function show_error(error)
        editor.message_box({
            title = "Error",
            text = tostring(error),
            buttons = { { id = "close", text = "Close" } },
            cancel = "close",
        }, function() end)
    end
    local function set(setting, value)
        local ok, error = pcall(editor.plugins.set_setting, plugin.folder, setting.key, value)
        if not ok then
            show_error(error)
        end
        return ok
    end
    local function edit(setting)
        editor.input_box({
            title = setting.key,
            text = "Value (" .. setting.kind .. "):",
            value = tostring(setting.value),
            width = 64,
            height = 10,
            allow_empty = setting.kind == "string",
        }, function(text)
            if text == nil then
                return
            end
            local value = text
            if setting.kind == "integer" or setting.kind == "number" then
                value = tonumber(text)
                if
                    value == nil
                    or (setting.kind == "integer" and math.type(value) ~= "integer")
                then
                    show_error("Enter a valid " .. setting.kind .. ".")
                    return
                end
                if setting.kind == "number" then
                    value = value + 0.0
                end
            end
            if set(setting, value) then
                render()
            end
        end)
    end
    local window = editor.window(
        { title = plugin.name .. " — Settings", width = 70, height = 20, padding = 1 },
        function(window)
            heading = editor.create_text("Modified settings", { style = { bold = true } })
            editor.create_text(
                "Changes are saved. Restart may be required.",
                { wrap = true, height = "auto" }
            )
            editor.checkbox({ text = "Show default settings", checked = false }, function(value)
                show_defaults = value
                editor.set_text(heading, value and "All settings" or "Modified settings")
                page = 1
                render()
            end)
            host = editor.column({ width = "fill", height = "fill" }, function() end)
            editor.row({ height = 1, gap = 1 }, function()
                for _, item in ipairs({
                    { text = "< Previous", delta = -1 },
                    {
                        text = "Next >",
                        delta = 1,
                    },
                }) do
                    local button = editor.create_button({ width = 12, height = 1 }, function()
                        page = math.max(1, math.min(pages, page + item.delta))
                        render()
                    end)
                    editor.create_text(item.text, { parent = button, style = { align = "center" } })
                end
                label = editor.create_text("", { width = "fill", style = { align = "center" } })
                local close = editor.create_button({ width = 10, height = 1 }, function()
                    closed = true
                    editor.close_window(window)
                end)
                editor.create_text("Close", { parent = close, style = { align = "center" } })
            end)
        end,
        function()
            closed = true
        end
    )
    render = function()
        if closed then
            return
        end
        local settings = editor.plugins.settings(plugin.folder, show_defaults)
        pages = math.max(1, math.ceil(#settings / size))
        page = math.max(1, math.min(page, pages))
        if rows then
            editor.remove(rows)
        end
        rows = editor.column({ parent = host, width = "fill", height = "auto" }, function()
            if #settings == 0 then
                editor.create_text(
                    show_defaults and "No settings available." or "No modified settings."
                )
            end
            for index = (page - 1) * size + 1, math.min(page * size, #settings) do
                local setting = settings[index]
                editor.create_text(setting.key, { style = { bold = true } })
                editor.row({ height = 1, gap = 1 }, function()
                    if setting.kind == "boolean" then
                        editor.checkbox(
                            { text = "Enabled", checked = setting.value, width = "fill" },
                            function(value)
                                if not set(setting, value) then
                                    return false
                                end
                                -- Let the checkbox callback finish before replacing its row.
                                editor.after(0, render)
                            end
                        )
                    else
                        local value = tostring(setting.value):gsub("[%c]", " ")
                        editor.create_text(value, { width = "fill" })
                        local button = editor.create_button({ width = 8, height = 1 }, function()
                            edit(setting)
                        end)
                        editor.create_text(
                            "Edit",
                            { parent = button, style = { align = "center" } }
                        )
                    end
                    local reset = editor.create_button({ width = 8, height = 1 }, function()
                        local ok, error =
                            pcall(editor.plugins.reset_setting, plugin.folder, setting.key)
                        if ok then
                            render()
                        else
                            show_error(error)
                        end
                    end)
                    editor.create_text("Reset", { parent = reset, style = { align = "center" } })
                end)
                local default = setting.default
                editor.create_text(
                    default ~= nil and ("Default: " .. tostring(default):gsub("[%c]", " "))
                        or "Default: not declared"
                )
                editor.create_text("")
            end
        end)
        editor.set_text(label, page .. " / " .. pages)
    end
    editor.on_layout(host, function(layout)
        if layout.height > 0 then
            local next_size = math.max(1, math.floor(layout.height / 4))
            if next_size ~= size then
                size = next_size
                render()
            end
        end
    end)
    editor.on_pointer(window, function(event)
        if event.kind == "wheel" then
            local next_page = math.max(1, math.min(pages, page + event.delta_y))
            if next_page ~= page then
                page = next_page
                render()
            end
        end
    end, { wheel = true })
    render()
    return window
end
