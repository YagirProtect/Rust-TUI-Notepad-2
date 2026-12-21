local editor, complete = ...

-- Configures a regular Window with a message, buttons, and a selected result.
function editor.message_box(options, callback)
    assert(type(options) == "table", "Message box options must be a table")
    assert(type(callback) == "function", "Message box callback must be a function")
    assert(type(options.title) == "string", "Message box title must be a string")
    assert(type(options.text) == "string", "Message box text must be a string")
    assert(
        type(options.buttons) == "table" and #options.buttons > 0,
        "Message box requires at least one button"
    )

    -- Copy the button definitions before creating UI so later changes to options
    -- cannot alter an open window or the values returned by its buttons.
    local buttons, ids = {}, {}
    for _, button in ipairs(options.buttons) do
        assert(
            type(button) == "table" and type(button.id) == "string" and button.id ~= "",
            "Each message box button requires a nonempty string ID"
        )
        assert(type(button.text) == "string", "Button text must be a string")
        assert(not ids[button.id], "Duplicate message box button ID: " .. button.id)
        ids[button.id] = true
        buttons[#buttons + 1] = { id = button.id, text = button.text, style = button.style }
    end
    local cancel = options.cancel or "cancel"
    assert(ids[cancel], "Message box cancel must refer to a button ID")

    local window, completed
    local function finish(action)
        if completed then
            return
        end
        completed = true
        complete(window, callback, action)
    end

    window = editor.window(options, function()
        editor.create_text(options.text, { height = "auto", wrap = true })
        editor.create_text("")
        editor.row({ width = "fill", height = 1, gap = 1 }, function()
            for _, button in ipairs(buttons) do
                local id = editor.create_button({
                    width = "fill",
                    height = 1,
                    style = button.style
                        or options.button_style
                        or {
                            background = { r = 65, g = 88, b = 120 },
                        },
                }, function()
                    finish(button.id)
                end)
                editor.create_text(button.text, {
                    parent = id,
                    style = { align = "center", vertical_align = "center" },
                })
            end
        end)
    end, function()
        finish(cancel)
    end)
    return window
end
