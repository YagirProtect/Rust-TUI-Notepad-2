local editor = ...

-- The window owns requests and subscriptions. Searches are read-only; replacements use core transactions.
local function open_dialog(options, on_closed, replace_mode)
    assert(type(options) == "table", "Find options must be a table")
    assert(
        on_closed == nil or type(on_closed) == "function",
        "Find close callback must be a function"
    )
    assert(
        options.on_switch == nil or type(options.on_switch) == "function",
        "Search switch callback must be a function"
    )
    local session = {
        query = options.query or "",
        match_case = options.match_case or false,
        replacement = options.replacement or "",
    }
    local closed, pending, replacing = false, false, false
    local matches, index, version = {}, 0, options.version
    local origin = math.min(options.position, options.anchor)
    local revision, pending_step = 0, 0
    local window, field, counter, notice
    local search

    local function finish()
        if closed then
            return
        end
        closed = true
        if on_closed then
            on_closed(session.query, session.match_case, session.replacement)
        end
    end
    local function close()
        if closed then
            return
        end
        editor.close_window(window)
        finish()
    end
    local function show_match()
        if closed or #matches == 0 then
            return
        end
        local range = matches[index]
        origin = range.start
        editor.set_selection({
            owner = window,
            view = options.view,
            document_id = options.document_id,
            version = version,
            anchor = range.start,
            head = range["end"],
        })
        editor.set_text(counter, string.format("%d / %d", index, #matches))
    end
    local function navigate(direction)
        if replacing then
            return
        end
        if pending then
            pending_step = pending_step + direction
            return
        end
        if #matches == 0 then
            return
        end
        index = (index - 1 + direction) % #matches + 1
        show_match()
    end
    search = function()
        if closed or pending or replacing then
            return
        end
        matches, index = {}, 0
        if session.query == "" then
            editor.set_text(counter, "Type to search")
            return
        end
        pending = true
        editor.set_text(counter, "Searching...")
        local requested_revision = revision
        editor.documents.find(
            window,
            options.document_id,
            session.query,
            session.match_case,
            function(result, error)
                pending = false
                if closed then
                    return
                end
                if not result then
                    editor.set_text(counter, error or "Document is closed")
                    return
                end
                -- The query or document version may have changed while the request was pending.
                if requested_revision ~= revision or (version and result.version ~= version) then
                    search()
                    return
                end
                version, matches = result.version, result.matches
                if #matches == 0 then
                    pending_step = 0
                    editor.set_text(counter, "No matches")
                    return
                end
                index = 1
                for i, range in ipairs(matches) do
                    if range.start >= origin then
                        index = i
                        break
                    end
                end
                index = (index - 1 + pending_step) % #matches + 1
                pending_step = 0
                show_match()
            end
        )
    end
    local function query_changed(value)
        session.query = value
        if notice then
            editor.set_text(notice, "")
        end
        revision, pending_step = revision + 1, 0
        search()
    end
    local function on_key(key)
        if key == "f3" then
            navigate(1)
            return true
        end
        if key == "shift_f3" then
            navigate(-1)
            return true
        end
        if key == "ctrl_h" or key == "ctrl_f" then
            local requested = key == "ctrl_h"
            if requested ~= replace_mode and options.on_switch then
                options.on_switch(requested)
            end
            return true
        end
        if key == "cancel" then
            close()
            return true
        end
    end
    local function replace(all)
        if closed or pending or replacing or #matches == 0 then
            return
        end
        replacing = true
        editor.documents.replace({
            owner = window,
            view = options.view,
            document_id = options.document_id,
            version = version,
            query = session.query,
            replacement = session.replacement,
            match_case = session.match_case,
            range = not all and matches[index] or nil,
        }, function(result, error)
            replacing = false
            if closed then
                return
            end
            if not result then
                editor.set_text(notice, error or "Could not replace text")
                return
            end
            version, origin = result.version, result.position
            editor.set_text(
                notice,
                string.format("Replaced %d match%s", result.count, result.count == 1 and "" or "es")
            )
            search()
        end)
    end
    window = editor.window({
        title = replace_mode and "Replace" or "Find",
        width = 64,
        height = "auto",
        backdrop_dim = 0,
    }, function()
        editor.row({ width = "fill", height = 3, gap = 1 }, function()
            editor.create_text("Find:", { width = 9 })
            field = editor.text_input({
                value = session.query,
                width = "fill",
                height = 3,
                multiline = true,
                select_on_focus = true,
                style = { background = { r = 24, g = 28, b = 36 } },
                on_change = query_changed,
                on_key = on_key,
            })
        end)
        if replace_mode then
            editor.create_text("", { height = 1 })
            editor.row({ width = "fill", height = 3, gap = 1 }, function()
                editor.create_text("Replace:", { width = 9 })
                editor.text_input({
                    value = session.replacement,
                    width = "fill",
                    height = 3,
                    multiline = true,
                    select_on_focus = true,
                    style = { background = { r = 24, g = 28, b = 36 } },
                    on_change = function(value)
                        session.replacement = value
                        editor.set_text(notice, "")
                    end,
                    on_key = on_key,
                })
            end)
        end
        editor.create_text("", { height = 1 })
        editor.create_text(
            "Enter: new line | F3: next | Shift+F3: previous",
            { height = 1, style = { foreground = { r = 160, g = 173, b = 192 } } }
        )
        editor.row({ width = "fill", height = 1, gap = 2 }, function()
            editor.checkbox(
                { text = "Match case", checked = session.match_case, width = 18 },
                function(value)
                    session.match_case = value
                    revision, pending_step = revision + 1, 0
                    search()
                end
            )
            counter = editor.create_text(
                "Type to search",
                { width = "fill", style = { align = "right" } }
            )
        end)
        editor.create_text("", { height = 1 })
        editor.row({ width = "fill", height = 1, gap = 1 }, function()
            for _, item in ipairs({
                {
                    text = "Previous",
                    action = function()
                        navigate(-1)
                    end,
                },
                {
                    text = "Next",
                    action = function()
                        navigate(1)
                    end,
                },
                { text = "Close", action = close },
            }) do
                local button = editor.create_button({
                    width = "fill",
                    height = 1,
                    style = { background = { r = 55, g = 75, b = 104 } },
                }, item.action)
                editor.create_text(item.text, { parent = button, style = { align = "center" } })
            end
        end)
        if replace_mode then
            editor.create_text("", { height = 1 })
            editor.row({ width = "fill", height = 1, gap = 1 }, function()
                for _, item in ipairs({
                    {
                        text = "Replace",
                        action = function()
                            replace(false)
                        end,
                    },
                    {
                        text = "Replace All",
                        action = function()
                            replace(true)
                        end,
                    },
                }) do
                    local button = editor.create_button({
                        width = "fill",
                        height = 1,
                        style = { background = { r = 55, g = 75, b = 104 } },
                    }, item.action)
                    editor.create_text(item.text, { parent = button, style = { align = "center" } })
                end
            end)
            notice = editor.create_text("", { width = "fill", height = 1 })
        end
    end, finish)
    editor.documents.watch(window, function(event)
        if closed or event.document_id ~= options.document_id then
            return
        end
        if event.kind == "closed" then
            close()
            return
        end
        if event.version ~= version then
            version = event.version
            search()
        end
    end)
    editor.on_editor_state(window, function(state)
        if not state or state.view ~= options.view or state.document_id ~= options.document_id then
            close()
        end
    end)
    -- Use the selected text as the query unless the user has already started typing.
    if options.seed_selection ~= false and options.anchor ~= options.position then
        editor.documents.read(window, options.document_id, function(snapshot)
            if closed or revision ~= 0 or not snapshot or snapshot.version ~= options.version then
                return
            end
            local first, last =
                math.min(options.anchor, options.position),
                math.max(options.anchor, options.position)
            local start_byte = utf8.offset(snapshot.text, first + 1)
            local end_byte = utf8.offset(snapshot.text, last + 1) or #snapshot.text + 1
            local selected = start_byte and snapshot.text:sub(start_byte, end_byte - 1) or ""
            if selected ~= "" then
                field:set_value(selected)
                field:select_all()
                query_changed(selected)
            end
        end)
    end
    search()
    return {
        window = window,
        close = close,
        is_open = function()
            return not closed
        end,
    }
end

function editor.find_dialog(options, on_closed)
    return open_dialog(options, on_closed, false)
end

function editor.replace_dialog(options, on_closed)
    return open_dialog(options, on_closed, true)
end
