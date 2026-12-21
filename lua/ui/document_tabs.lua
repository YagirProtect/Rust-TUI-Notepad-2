local editor = ...

-- Document-specific behavior: EditorView creation, file names, dirty state, and saving.
-- Placement, selection, reordering, and overflow belong to editor.tabs.
function editor.document_tabs(options)
    local documents, serial = {}, 0
    local create, tabs
    tabs = editor.tabs({
        parent = options.parent,
        style = options.style,
        bar_style = options.bar_style or { background = { r = 14, g = 17, b = 23 } },
        tab_style = options.tab_style or {
            foreground = { r = 175, g = 190, b = 210 },
            background = { r = 27, g = 33, b = 44 },
        },
        active_tab_style = options.active_tab_style or {
            foreground = { r = 245, g = 248, b = 255 },
            background = { r = 48, g = 80, b = 112 },
        },
        content_style = options.content_style,
        on_close = function(tab)
            local document = documents[tab]
            if not document or document.busy then
                return
            end
            document.busy = true
            editor.close_document(document.view, function(result)
                document.busy = false
                if result and result.outcome == "closed" then
                    documents[tab] = nil
                    tabs:remove(tab)
                    if #tabs:items() == 0 then
                        create(false)
                    end
                end
            end)
        end,
    })
    local function update_title(tab, result)
        local document = documents[tab]
        if not document or not result then
            return
        end
        if result.path then
            document.name = result.path:match("([^/\\]+)$") or result.path
        end
        document.dirty = result.dirty
        tabs:set_title(tab, document.name .. (document.dirty and " *" or ""))
    end
    create = function(open_file, path)
        serial = serial + 1
        local document = { name = "Untitled " .. serial, busy = open_file }
        local tab = tabs:add({ title = document.name, select = not open_file }, function()
            editor.row({ width = "fill", height = "fill" }, function()
                document.view = editor.create_editor({
                    width = "fill",
                    height = "fill",
                    style = options.editor_style,
                    line_numbers = options.line_numbers or false,
                })
                editor.create_scrollbar({
                    target = document.view,
                    orientation = "vertical",
                    auto_hide = true,
                    width = 1,
                    height = "fill",
                    style = options.scrollbar_style,
                })
            end)
            editor.create_scrollbar({
                target = document.view,
                orientation = "horizontal",
                auto_hide = true,
                width = "fill",
                height = 1,
                style = options.scrollbar_style,
            })
        end)
        documents[tab] = document
        editor.on_document_state(document.view, function(state)
            update_title(tab, state)
        end)
        if not open_file then
            return
        end
        editor.open_document(document.view, function(result, error)
            document.busy = false
            if not error and result and result.outcome == "ready" then
                update_title(tab, result)
                tabs:select(tab)
            else
                -- Cancelling Open must not leave an empty tab or document behind.
                editor.close_document(document.view, function(closed)
                    if closed and closed.outcome == "closed" then
                        documents[tab] = nil
                        tabs:remove(tab)
                        if #tabs:items() == 0 then
                            create(false)
                        end
                    end
                end)
            end
        end, path)
    end
    local function save(as_new)
        local tab = tabs:active()
        local document = documents[tab]
        if not document or document.busy then
            return
        end
        document.busy = true
        local command = as_new and editor.save_document_as or editor.save_document
        command(document.view, function(result)
            document.busy = false
            if result and result.outcome == "ready" then
                update_title(tab, result)
            end
        end)
    end
    local function create_tab(tab_options, body)
        assert(type(tab_options) == "table", "Tab options must be a table")
        assert(
            tab_options.on_close == nil or type(tab_options.on_close) == "function",
            "Tab on_close must be a function"
        )
        local open = true
        local settings = {}
        for key, value in pairs(tab_options) do
            settings[key] = value
        end
        settings.on_close = function(tab)
            if not open then
                return
            end
            if tab_options.on_close and tab_options.on_close(tab) == false then
                return
            end
            tabs:remove(tab)
            open = false
            if #tabs:items() == 0 then
                create(false)
            end
        end
        local tab = tabs:add(settings, body)
        function tab:is_open()
            return open
        end
        function tab:set_title(title)
            return open and tabs:set_title(tab, title) or false
        end
        function tab:select()
            return open and tabs:select(tab) or false
        end
        function tab:close()
            return open and tabs:close(tab) or false
        end
        return tab
    end
    local startup_files = options.startup_files or {}
    if #startup_files == 0 then
        create(false)
    else
        for _, path in ipairs(startup_files) do
            create(true, path)
        end
    end
    return {
        create_tab = create_tab,
        new = function()
            create(false)
        end,
        open = function(path)
            create(true, path)
        end,
        save = function()
            save(false)
        end,
        save_as = function()
            save(true)
        end,
        next = function()
            tabs:next()
        end,
        previous = function()
            tabs:previous()
        end,
        set_line_numbers = function(enabled)
            assert(type(enabled) == "boolean", "Line numbers must be a boolean")
            options.line_numbers = enabled
            for _, document in pairs(documents) do
                editor.set_line_numbers(document.view, enabled)
            end
        end,
    }
end
