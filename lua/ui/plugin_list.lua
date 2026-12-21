local editor = ...

function editor.plugin_list(options)
    local host, rows, page_label, note
    local page, width, height = 1, 50, 10
    local render, page_count = nil, 1
    local entry_styles = {
        { background = { r = 30, g = 37, b = 49 } },
        { background = { r = 45, g = 55, b = 72 } },
    }
    local function show_error(error)
        editor.message_box({
            title = "Error",
            text = tostring(error),
            buttons = { { id = "close", text = "Close" } },
            cancel = "close",
        }, function() end)
    end
    local function description(plugin)
        if plugin.error then
            return plugin.description .. "\nFailed to load: " .. plugin.error
        end
        return plugin.description
    end
    render = function(reveal)
        local plugins, pages, used = editor.plugins.list(), { {} }, 0
        for _, plugin in ipairs(plugins) do
            local description_width = math.max(1, width - 11)
            local needed = 2
                + math.max(1, editor.text_height(description(plugin), description_width))
            if used > 0 and used + needed > height then
                pages[#pages + 1] = {}
                used = 0
            end
            pages[#pages][#pages[#pages] + 1] = plugin
            used = used + needed
        end
        page_count = #pages
        page = math.max(1, math.min(page, page_count))
        if reveal then
            for index, entries in ipairs(pages) do
                for _, plugin in ipairs(entries) do
                    if plugin.folder == reveal then
                        page = index
                    end
                end
            end
        end
        if rows then
            editor.remove(rows)
        end
        rows = editor.column({ parent = host, width = "fill", height = "auto" }, function()
            if #plugins == 0 then
                editor.create_text("No plugins found.")
            end
            for _, plugin in ipairs(pages[page]) do
                local style = entry_styles[(plugin.order - 1) % 2 + 1]
                editor.column({ width = "fill", height = "auto", style = style }, function()
                    editor.row({ width = "fill", height = "auto", gap = 1 }, function()
                        editor.column({ width = "fill", height = "auto" }, function()
                            editor.row({ width = "fill", height = 1, gap = 1 }, function()
                                editor.create_text(
                                    plugin.order .. ".",
                                    { width = #tostring(#plugins) + 1 }
                                )
                                editor.checkbox(
                                    { text = plugin.name, checked = plugin.enabled, width = "fill" },
                                    function(enabled)
                                        local ok, error = pcall(
                                            editor.plugins.set_enabled,
                                            plugin.folder,
                                            enabled
                                        )
                                        if not ok then
                                            show_error(error)
                                            return false
                                        end
                                        editor.set_text(note, "Plugin changes apply after restart.")
                                    end
                                )
                            end)
                            editor.create_text(description(plugin), {
                                wrap = true,
                                height = "auto",
                                style = { foreground = { r = 155, g = 167, b = 185 } },
                            })
                        end)
                        editor.column({ width = 10, height = "auto" }, function()
                            local button = editor.create_button(
                                { width = "fill", height = 1 },
                                function()
                                    editor.plugin_settings(plugin)
                                end
                            )
                            editor.create_text(
                                "Settings",
                                { parent = button, style = { align = "center" } }
                            )
                            editor.row({ width = "fill", height = 1, gap = 2 }, function()
                                for _, item in ipairs({
                                    { text = "↑", delta = -1 },
                                    {
                                        text = "↓",
                                        delta = 1,
                                    },
                                }) do
                                    local destination = plugin.order + item.delta
                                    if destination >= 1 and destination <= #plugins then
                                        local move = editor.create_button(
                                            { width = 4, height = 1 },
                                            function()
                                                local ok, error = pcall(
                                                    editor.plugins.move,
                                                    plugin.folder,
                                                    destination
                                                )
                                                if not ok then
                                                    show_error(error)
                                                    return
                                                end
                                                render(plugin.folder)
                                            end
                                        )
                                        editor.create_text(
                                            item.text,
                                            { parent = move, style = { align = "center" } }
                                        )
                                    else
                                        editor.create_text("", { width = 4 })
                                    end
                                end
                            end)
                        end)
                    end)
                    editor.create_text("")
                end)
            end
        end)
        editor.set_text(page_label, tostring(page) .. " / " .. page_count)
    end
    local function turn(delta)
        local next_page = math.max(1, math.min(page_count, page + delta))
        if next_page ~= page then
            page = next_page
            render()
        end
    end
    local root = editor.column(options, function()
        editor.create_text("Plugins", { style = { bold = true } })
        note = editor.create_text(
            "Plugin changes apply after restart.",
            { wrap = true, height = "auto" }
        )
        host = editor.column({ width = "fill", height = "fill" }, function() end)
        editor.row({ width = "fill", height = 1, gap = 1 }, function()
            for _, item in ipairs({
                { text = "< Previous", delta = -1 },
                { text = "Next >", delta = 1 },
            }) do
                local button = editor.create_button({ width = 12, height = 1 }, function()
                    turn(item.delta)
                end)
                editor.create_text(item.text, { parent = button, style = { align = "center" } })
            end
            page_label = editor.create_text("", { width = "fill", style = { align = "right" } })
        end)
    end)
    editor.on_layout(host, function(layout)
        if
            layout.width > 0
            and layout.height > 0
            and (width ~= layout.width or height ~= layout.height)
        then
            width, height = layout.width, layout.height
            render()
        end
    end)
    editor.on_pointer(root, function(event)
        if event.kind == "wheel" then
            turn(event.delta_y)
        end
    end, { wheel = true })
    render()
    return root
end
