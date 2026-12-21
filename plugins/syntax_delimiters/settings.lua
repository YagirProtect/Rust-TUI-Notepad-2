local palette = require("syntax_delimiters.palette")

return function(editor, preferences, changed)
    local active
    local function close(session)
        if session.closed then
            return
        end
        session.closed = true
        editor.close_window(session.window)
        if active == session then
            active = nil
        end
    end
    local function open(plugin)
        if active then
            return active.window
        end
        local session = { page = 1, size = 6, pages = 1, closed = false }
        local host, rows, counter, page_label, state_label
        local render
        local normal_input = { background = { r = 24, g = 28, b = 36 } }
        local invalid_input =
            { background = { r = 64, g = 30, b = 40 }, foreground = { r = 255, g = 160, b = 170 } }
        local function status()
            local state = preferences.read()
            editor.set_text(
                state_label,
                state.error and "Invalid saved palette; showing defaults."
                    or (state.modified and "Custom palette" or "Default palette")
            )
        end
        local function save(colors)
            if session.closed then
                return false
            end
            local ok, error = pcall(preferences.save, colors)
            if not ok then
                editor.set_text(state_label, "Save failed: " .. tostring(error))
                return false
            end
            changed()
            status()
            return true
        end
        local function commit(colors)
            if save(colors) then
                render()
            end
        end
        local function commit_fields()
            for _, field in ipairs(session.fields or {}) do
                if not field:commit() then
                    return false
                end
            end
            return true
        end
        local function button(text, width, callback)
            local id = editor.create_button({ width = width, height = 1 }, callback)
            editor.create_text(text, { parent = id, style = { align = "center" } })
            return id
        end
        session.window = editor.window(
            { title = plugin.name .. " — Settings", width = 62, height = 22, padding = 1 },
            function()
                editor.create_text(
                    "Edit a color, then press Enter or leave the field.",
                    { wrap = true, height = "auto" }
                )
                editor.row({ height = 1, gap = 1 }, function()
                    button("Add color", 12, function()
                        if not commit_fields() then
                            return
                        end
                        local colors = { table.unpack(preferences.read().colors) }
                        colors[#colors + 1] = { r = 255, g = 255, b = 255 }
                        session.page = math.ceil(#colors / session.size)
                        commit(colors)
                    end)
                    button("Reset palette", 15, function()
                        local ok, error = pcall(preferences.reset)
                        if not ok then
                            editor.set_text(state_label, "Reset failed: " .. tostring(error))
                            return
                        end
                        session.page = 1
                        changed()
                        render()
                    end)
                    counter =
                        editor.create_text("", { width = "fill", style = { align = "right" } })
                end)
                editor.create_text("", { height = 1 })
                host = editor.column({ width = "fill", height = "fill" }, function() end)
                editor.row({ height = 1, gap = 1 }, function()
                    button("< Previous", 12, function()
                        local page = math.max(1, session.page - 1)
                        if page ~= session.page and commit_fields() then
                            session.page = page
                            render()
                        end
                    end)
                    page_label =
                        editor.create_text("", { width = "fill", style = { align = "center" } })
                    button("Next >", 12, function()
                        local page = math.min(session.pages, session.page + 1)
                        if page ~= session.page and commit_fields() then
                            session.page = page
                            render()
                        end
                    end)
                end)
                editor.row({ height = 1, gap = 1 }, function()
                    state_label = editor.create_text("", { width = "fill" })
                    button("Close", 10, function()
                        close(session)
                    end)
                end)
            end,
            function()
                session.closed = true
                if active == session then
                    active = nil
                end
            end
        )
        active = session
        render = function()
            if session.closed then
                return
            end
            local colors = preferences.read().colors
            session.pages = math.max(1, math.ceil(#colors / session.size))
            session.page = math.max(1, math.min(session.page, session.pages))
            if rows then
                editor.remove(rows)
            end
            session.fields = {}
            rows = editor.column(
                { parent = host, width = "fill", height = "auto", gap = 1 },
                function()
                    for index = (session.page - 1) * session.size + 1, math.min(session.page * session.size, #colors) do
                        local color = colors[index]
                        editor.row({
                            height = 1,
                            gap = 1,
                            style = {
                                background = index % 2 == 1 and { r = 30, g = 37, b = 49 }
                                    or { r = 45, g = 55, b = 72 },
                            },
                        }, function()
                            editor.create_text(index .. ".", { width = 3 })
                            local preview = editor.create_text(
                                "    ",
                                { width = 4, style = { background = color } }
                            )
                            local field
                            local function parsed(value)
                                local colors = palette.parse(value)
                                return colors and #colors == 1 and colors[1] or nil
                            end
                            local function restore()
                                local saved = preferences.read().colors[index]
                                if saved then
                                    field:set_value(palette.to_hex(saved))
                                    editor.set_style(preview, { background = saved })
                                    editor.set_style(field.root, normal_input)
                                end
                                status()
                            end
                            field = editor.text_input({
                                value = palette.to_hex(color),
                                width = "fill",
                                height = 1,
                                select_on_focus = true,
                                style = normal_input,
                                on_change = function(value)
                                    local next_color = parsed(value)
                                    if next_color then
                                        editor.set_style(preview, { background = next_color })
                                        editor.set_style(field.root, normal_input)
                                        editor.set_text(
                                            state_label,
                                            "Press Enter to apply; Esc to cancel."
                                        )
                                    else
                                        editor.set_style(field.root, invalid_input)
                                        editor.set_text(
                                            state_label,
                                            "Enter one color in #RRGGBB format."
                                        )
                                    end
                                end,
                                on_cancel = restore,
                            }, function(value)
                                local next_color = parsed(value)
                                if not next_color then
                                    editor.set_style(field.root, invalid_input)
                                    editor.set_text(
                                        state_label,
                                        "Enter one color in #RRGGBB format."
                                    )
                                    return false
                                end
                                local next_colors = { table.unpack(preferences.read().colors) }
                                if not next_colors[index] then
                                    return false
                                end
                                next_colors[index] = next_color
                                if not save(next_colors) then
                                    editor.set_style(
                                        preview,
                                        { background = preferences.read().colors[index] }
                                    )
                                    editor.set_style(field.root, invalid_input)
                                    return false
                                end
                                field:set_value(palette.to_hex(next_color))
                                editor.set_style(preview, { background = next_color })
                                editor.set_style(field.root, normal_input)
                                return true
                            end)
                            session.fields[#session.fields + 1] = field
                            if #colors > 1 then
                                button("Remove", 8, function()
                                    local next_colors = { table.unpack(preferences.read().colors) }
                                    if #next_colors <= 1 or not next_colors[index] then
                                        return
                                    end
                                    table.remove(next_colors, index)
                                    commit(next_colors)
                                end)
                            else
                                editor.create_text("Remove", {
                                    width = 8,
                                    style = {
                                        foreground = { r = 110, g = 120, b = 135 },
                                        align = "center",
                                    },
                                })
                            end
                        end)
                    end
                end
            )
            editor.set_text(counter, #colors .. (#colors == 1 and " color" or " colors"))
            editor.set_text(page_label, session.page .. " / " .. session.pages)
            status()
        end
        editor.on_layout(host, function(layout)
            if layout.height > 0 then
                local size = math.max(1, math.floor((layout.height + 1) / 2))
                if size ~= session.size and commit_fields() then
                    session.size = size
                    render()
                end
            end
        end)
        editor.on_pointer(session.window, function(event)
            if event.kind == "wheel" then
                local page = math.max(1, math.min(session.pages, session.page + event.delta_y))
                if page ~= session.page and commit_fields() then
                    session.page = page
                    render()
                end
            end
        end, { wheel = true })
        render()
        return session.window
    end
    return {
        open = open,
        destroy = function()
            if active then
                close(active)
            end
        end,
    }
end
