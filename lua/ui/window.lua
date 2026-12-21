local editor, complete = ...

-- Dialog handles modality; Window adds framing and a content area.
function editor.window(options, body, on_cancel)
    assert(type(options) == "table", "Window options must be a table")
    assert(type(body) == "function", "Window body must be a function")
    assert(options.title == nil or type(options.title) == "string", "Window title must be a string")
    assert(
        options.closable == nil or type(options.closable) == "boolean",
        "Window closable must be a boolean"
    )
    assert(
        options.draggable == nil or type(options.draggable) == "boolean",
        "Window draggable must be a boolean"
    )
    assert(on_cancel == nil or type(on_cancel) == "function", "Window on_cancel must be a function")
    local closable = options.closable ~= false
    local draggable = options.draggable ~= false
    local padding = options.padding
    if padding == nil then
        padding = 1
    end
    assert(
        math.type(padding) == "integer" and padding >= 0 and padding <= 65535,
        "Window padding must be an integer between 0 and 65535"
    )

    -- The window body controls spacing between its own controls.
    local dialog_options = setmetatable({ gap = 0 }, { __index = options })
    local content_height = (options.height == nil or options.height == "auto") and "auto" or "fill"
    local content
    local cancelled = false
    local function notify_cancel()
        if cancelled then
            return
        end
        cancelled = true
        if on_cancel then
            on_cancel()
        end
    end
    local window = editor.dialog(dialog_options, function(window)
        local header = editor.row({
            width = "fill",
            height = 1,
            style = options.header_style or {
                background = { r = 52, g = 65, b = 88 },
            },
        }, function()
            editor.create_text(options.title or "", {
                width = "fill",
                height = 1,
                style = options.title_style or { bold = true, align = "center" },
            })
            if closable then
                local close = editor.create_button({
                    width = 3,
                    height = 1,
                    style = options.close_style
                        or {
                            background = { r = 105, g = 50, b = 60 },
                        },
                }, function()
                    complete(window, notify_cancel, nil)
                end)
                editor.create_text("×", { parent = close, style = { align = "center" } })
            end
        end)
        editor.set_window_header(window, header, draggable)
        editor.row({ width = "fill", height = content_height }, function()
            if padding > 0 then
                editor.create_text("", { width = padding })
            end
            editor.column({ width = "fill", height = content_height, gap = 0 }, function()
                if padding > 0 then
                    editor.create_text("", { height = padding })
                end
                editor.column(
                    { width = "fill", height = content_height, gap = options.gap or 0 },
                    function(body_parent)
                        -- Controls created here automatically inherit the content container as parent.
                        -- The container ID also supports adding controls later.
                        content = body_parent
                        body(window, body_parent)
                    end
                )
                if padding > 0 then
                    editor.create_text("", { height = padding })
                end
            end)
            if padding > 0 then
                editor.create_text("", { width = padding })
            end
        end)
    end, notify_cancel)
    return window, content
end

function editor.close_window(window)
    editor.close_dialog(window)
end
