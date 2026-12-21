local editor = ...

-- The control manages tabs and their content. The caller defines the meaning
-- of that content and decides whether a tab may close.
function editor.tabs(options)
    options = options or {}
    assert(type(options) == "table", "Tabs options must be a table")
    for _, name in ipairs({ "on_select", "on_close", "on_reorder" }) do
        assert(
            options[name] == nil or type(options[name]) == "function",
            name .. " must be a function"
        )
    end
    local entries, active = {}, nil
    local root, bar, deck, tab_list, overflow, list_popup
    local geometry, available, capacity, overflowing
    local first, destroyed = 1, false
    local render, select_tab, drag_tab
    local normal = options.tab_style or {}
    local selected = options.active_tab_style or {}
    local gap = options.tab_gap or 1
    assert(
        math.type(gap) == "integer" and gap >= 0 and gap <= 65535,
        "Tab gap must be an integer between 0 and 65535"
    )

    local function find(tab)
        for index, entry in ipairs(entries) do
            if entry.handle == tab then
                return entry, index
            end
        end
    end
    local function caption(entry)
        return " " .. entry.title .. " "
    end
    local function style(entry)
        local result = {}
        for _, source in ipairs({
            normal,
            entry.style or {},
            entry == active and selected or {},
            entry == active and entry.active_style or {},
        }) do
            for key, value in pairs(source) do
                result[key] = value
            end
        end
        return result
    end
    local function close_list()
        if list_popup then
            editor.close_popup(list_popup)
            list_popup = nil
        end
    end
    local function notify_selection(previous)
        if previous ~= active and options.on_select then
            options.on_select(active and active.handle or nil)
        end
    end
    select_tab = function(entry, keep_scroll)
        if destroyed or not find(entry.handle) then
            return false
        end
        close_list()
        local previous = active
        active = entry
        render(not keep_scroll)
        notify_selection(previous)
        return true
    end
    local api = {}
    local function request_close(entry)
        if destroyed or not find(entry.handle) or not entry.closable then
            return false
        end
        local callback = entry.on_close or options.on_close
        if callback then
            callback(entry.handle)
        else
            api:remove(entry.handle)
        end
        return true
    end
    local function page_size(layout)
        if not geometry then
            return 8
        end
        local below = layout.viewport_y + layout.viewport_height - geometry.y - geometry.height
        local above = geometry.y - layout.viewport_y
        return math.max(1, math.max(below, above) - 1)
    end
    local function show_list()
        close_list()
        local snapshot, longest = {}, 24
        for _, entry in ipairs(entries) do
            snapshot[#snapshot + 1] = entry
            longest = math.max(longest, editor.text_width(caption(entry)) + 2)
        end
        local size, top = page_size(geometry), 1
        for index, entry in ipairs(snapshot) do
            if entry == active then
                top = math.max(1, index - size + 1)
            end
        end
        list_popup = editor.popup(
            { anchor = overflow, width = math.min(60, longest), style = normal },
            function(popup)
                local rows
                local container = editor.column({ width = "fill", height = "auto" }, function() end)
                local function render_page()
                    if rows then
                        editor.remove(rows)
                    end
                    top = math.max(1, math.min(top, math.max(1, #snapshot - size + 1)))
                    rows = editor.column(
                        { parent = container, width = "fill", height = "auto" },
                        function()
                            for index = top, math.min(top + size - 1, #snapshot) do
                                local entry = snapshot[index]
                                local button = editor.create_button(
                                    { height = 1, style = style(entry) },
                                    function()
                                        editor.close_popup(popup)
                                        list_popup = nil
                                        select_tab(entry)
                                    end
                                )
                                editor.create_text(
                                    (entry == active and "> " or "  ") .. entry.title,
                                    { parent = button }
                                )
                                editor.on_pointer(button, function(event)
                                    if event.kind == "middle_click" then
                                        close_list()
                                        request_close(entry)
                                    end
                                end)
                            end
                            if #snapshot > size then
                                editor.row({ width = "fill", height = 1, gap = 1 }, function()
                                    for _, item in ipairs({
                                        { label = "< Previous", delta = -1 },
                                        { label = "Next >", delta = 1 },
                                    }) do
                                        local button = editor.create_button(
                                            { height = 1 },
                                            function()
                                                top = math.max(
                                                    1,
                                                    math.min(
                                                        math.max(1, #snapshot - size + 1),
                                                        top + item.delta * size
                                                    )
                                                )
                                                render_page()
                                            end
                                        )
                                        editor.create_text(
                                            item.label,
                                            { parent = button, style = { align = "center" } }
                                        )
                                    end
                                end)
                            end
                        end
                    )
                end
                render_page()
                editor.on_pointer(popup, function(event)
                    if event.kind == "wheel" then
                        local updated = math.max(
                            1,
                            math.min(math.max(1, #snapshot - size + 1), top + event.delta_y)
                        )
                        if updated ~= top then
                            top = updated
                            render_page()
                        end
                    end
                end, { wheel = true })
                editor.on_layout(popup, function(layout)
                    local updated = page_size(layout)
                    if updated ~= size then
                        size = updated
                        render_page()
                    end
                end)
            end
        )
    end
    render = function(ensure_active)
        if destroyed then
            return
        end
        local total, active_index = 0, 1
        for index, entry in ipairs(entries) do
            entry.width = editor.text_width(caption(entry)) + (entry.closable and 3 or 0)
            total = total + entry.width + (index > 1 and gap or 0)
            if entry == active then
                active_index = index
            end
            if not entry.widget then
                entry.widget = editor.masked_row(
                    { parent = tab_list, width = "auto", height = 1 },
                    function()
                        local button = editor.create_button(
                            { width = "fill", height = 1, draggable = true },
                            function()
                                select_tab(entry)
                            end
                        )
                        editor.on_pointer(button, function(event)
                            if event.kind == "middle_click" then
                                request_close(entry)
                            else
                                drag_tab(entry, event)
                            end
                        end)
                        entry.label = editor.create_text(caption(entry), { parent = button })
                        if entry.closable then
                            local cross = editor.create_button({ width = 3, height = 1 }, function()
                                request_close(entry)
                            end)
                            editor.on_pointer(cross, function(event)
                                if event.kind == "middle_click" then
                                    request_close(entry)
                                end
                            end)
                            editor.create_text(
                                "×",
                                { parent = cross, style = { align = "center" } }
                            )
                        end
                    end
                )
            end
        end
        overflowing = available ~= nil and total > available
        capacity = available and math.max(0, available - (overflowing and 3 or 0)) or total
        if not overflowing then
            first = 1
        end
        local function last_visible(start, full)
            local used, last = 0, start - 1
            for index = start, #entries do
                local spacing = index > start and gap or 0
                local width = entries[index].width
                if used + spacing >= capacity then
                    break
                end
                if full and used + spacing + width > capacity and last >= start then
                    break
                end
                used, last = used + spacing + width, index
                if used >= capacity then
                    break
                end
            end
            return last
        end
        first = math.max(1, math.min(first, #entries))
        if ensure_active ~= false then
            first = math.min(first, active_index)
            while first < active_index and last_visible(first, true) < active_index do
                first = first + 1
            end
            while first > 1 and last_visible(first - 1, true) >= active_index do
                first = first - 1
            end
        end
        local last, left = last_visible(first, false), 0
        editor.set_visible(overflow, overflowing)
        for index, entry in ipairs(entries) do
            editor.set_visible(entry.handle.content, entry == active)
            editor.set_visible(entry.widget, index >= first and index <= last)
            entry.left = nil
            if index >= first and index <= last then
                entry.left = left
                entry.visible_width = math.min(entry.width, math.max(0, capacity - left))
                left = left + entry.width + gap
            end
            editor.move_child(entry.widget, index)
            editor.set_layout(entry.widget, { width = entry.width, height = 1 })
            editor.set_style(entry.widget, style(entry))
            editor.set_text(entry.label, caption(entry))
        end
    end
    local function move_entry(entry, from, to)
        if from == to then
            return
        end
        close_list()
        table.remove(entries, from)
        table.insert(entries, to, entry)
        render(false)
        if options.on_reorder then
            options.on_reorder(entry.handle, from, to)
        end
    end
    drag_tab = function(entry, event)
        if not geometry or destroyed then
            return
        end
        if event.kind == "start" then
            select_tab(entry, true)
        end
        local _, from = find(entry.handle)
        if not from then
            return
        end
        if event.y < geometry.y or event.y >= geometry.y + geometry.height then
            if event.kind == "end" then
                render()
            end
            return
        end
        local x = event.x - geometry.x
        if event.kind ~= "end" and overflowing and capacity > 0 then
            if x >= capacity - 1 and first < #entries then
                first = first + 1
                render(false)
            elseif x <= 0 and first > 1 then
                first = first - 1
                render(false)
            end
        end
        x = math.max(0, math.min(math.max(0, capacity - 1), x))
        for index, item in ipairs(entries) do
            if item.left and index ~= from then
                local center = item.left + item.visible_width / 2
                local beyond = (index > from and x >= center) or (index < from and x <= center)
                if x >= item.left and x < item.left + item.visible_width and beyond then
                    move_entry(entry, from, index)
                    break
                end
            end
        end
        if event.kind == "end" then
            render()
        end
    end

    local root_options = {}
    for key, value in pairs(options) do
        root_options[key] = value
    end
    root_options.width, root_options.height = options.width or "fill", options.height or "fill"
    root_options.gap = 0
    root = editor.column(root_options, function()
        bar = editor.row({ height = 1, width = "fill", style = options.bar_style }, function()
            tab_list = editor.row({ width = "fill", height = 1, gap = gap }, function() end)
            overflow = editor.create_button({ width = 3, height = 1, style = normal }, show_list)
            editor.create_text("▾", { parent = overflow, style = { align = "center" } })
        end)
        deck = editor.column(
            { width = "fill", height = "fill", style = options.content_style },
            function() end
        )
    end)
    api.root, api.bar, api.content = root, bar, deck
    editor.on_pointer(bar, function(event)
        if event.kind == "wheel" and overflowing then
            local delta = event.delta_y ~= 0 and event.delta_y or event.delta_x
            local updated = math.max(1, math.min(#entries, first + delta))
            if updated ~= first then
                first = updated
                render(false)
            end
        end
    end, { wheel = true })
    editor.on_layout(bar, function(layout)
        geometry = layout
        if available ~= layout.width then
            available = layout.width
            render()
        end
    end)

    function api:add(tab_options, body)
        assert(not destroyed, "Tabs have been destroyed")
        assert(
            type(tab_options) == "table" and type(tab_options.title) == "string",
            "Tab title must be a string"
        )
        assert(type(body) == "function", "Tab body must be a function")
        assert(
            tab_options.select == nil or type(tab_options.select) == "boolean",
            "Tab select must be a boolean"
        )
        assert(
            tab_options.closable == nil or type(tab_options.closable) == "boolean",
            "Tab closable must be a boolean"
        )
        assert(
            tab_options.on_close == nil or type(tab_options.on_close) == "function",
            "Tab on_close must be a function"
        )
        local entry = {
            handle = {},
            title = tab_options.title,
            closable = tab_options.closable ~= false,
            style = tab_options.style,
            active_style = tab_options.active_style,
            on_close = tab_options.on_close,
        }
        -- Run the body once. Selecting or reordering tabs preserves their UI nodes.
        editor.column(
            { parent = deck, width = "fill", height = "fill", style = tab_options.content_style },
            function(content)
                entry.handle.content = content
                body(entry.handle)
            end
        )
        close_list()
        entries[#entries + 1] = entry
        if not active or tab_options.select ~= false then
            select_tab(entry)
        else
            render(false)
        end
        return entry.handle
    end
    function api:select(tab)
        local entry = find(tab)
        return entry ~= nil and select_tab(entry) or false
    end
    function api:active()
        return active and active.handle or nil
    end
    function api:items()
        local result = {}
        for _, entry in ipairs(entries) do
            result[#result + 1] = entry.handle
        end
        return result
    end
    function api:set_title(tab, title)
        assert(type(title) == "string", "Tab title must be a string")
        local entry = find(tab)
        if destroyed or not entry then
            return false
        end
        if entry.title ~= title then
            entry.title = title
            close_list()
            render(false)
        end
        return true
    end
    function api:move(tab, index)
        local entry, from = find(tab)
        if destroyed or not entry then
            return false
        end
        assert(
            math.type(index) == "integer" and index >= 1 and index <= #entries,
            "Tab index is out of range"
        )
        move_entry(entry, from, index)
        return true
    end
    function api:close(tab)
        local entry = find(tab)
        return entry ~= nil and request_close(entry) or false
    end
    function api:remove(tab)
        local entry, index = find(tab)
        if destroyed or not entry then
            return false
        end
        close_list()
        local previous = active
        table.remove(entries, index)
        editor.remove(entry.handle.content)
        editor.remove(entry.widget)
        if active == entry then
            active = entries[math.min(index, #entries)]
        end
        render()
        notify_selection(previous)
        return true
    end
    local function cycle(direction)
        if not active then
            return false
        end
        local _, index = find(active.handle)
        return select_tab(entries[(index - 1 + direction) % #entries + 1])
    end
    function api:next()
        return cycle(1)
    end
    function api:previous()
        return cycle(-1)
    end
    function api:destroy()
        if destroyed then
            return
        end
        close_list()
        destroyed = true
        entries, active = {}, nil
        editor.remove(root)
    end
    render()
    return api
end
