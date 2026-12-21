local editor = ...

-- Single-line input inside a regular window. The callback receives a string or nil.
function editor.input_box(options, callback)
    local chars, cursor, completed = {}, 0, false
    for _, c in utf8.codes(options.value or "") do
        chars[#chars + 1] = utf8.char(c)
    end
    cursor = #chars
    local window
    local function finish(value)
        if completed then
            return
        end
        completed = true
        editor.close_window(window)
        callback(value)
    end
    window = editor.window(options, function(id)
        editor.create_text(options.text or "File path:", { height = "auto", wrap = true })
        local field = editor.create_text(
            "",
            { height = "auto", wrap = true, style = { background = { r = 24, g = 28, b = 36 } } }
        )
        local function render()
            local display = {}
            for i = 0, #chars do
                if i == cursor then
                    display[#display + 1] = "│"
                end
                if chars[i + 1] then
                    display[#display + 1] = chars[i + 1]
                end
            end
            editor.set_text(field, table.concat(display), true)
        end
        render()
        editor.set_window_input(id, field, function(key, text)
            if key == "text" then
                for _, c in utf8.codes(text) do
                    if c ~= 10 and c ~= 13 and c ~= 0 then
                        table.insert(chars, cursor + 1, utf8.char(c))
                        cursor = cursor + 1
                    end
                end
            elseif key == "backspace" and cursor > 0 then
                table.remove(chars, cursor)
                cursor = cursor - 1
            elseif key == "delete" then
                table.remove(chars, cursor + 1)
            elseif key == "left" then
                cursor = math.max(0, cursor - 1)
            elseif key == "right" then
                cursor = math.min(#chars, cursor + 1)
            elseif key == "home" then
                cursor = 0
            elseif key == "end" then
                cursor = #chars
            elseif key == "enter" then
                local value = table.concat(chars)
                if options.allow_empty or value:match("%S") then
                    finish(value)
                end
                return
            end
            render()
        end)
        editor.row({ height = 1, gap = 1 }, function()
            for _, button in ipairs({
                { text = options.confirm_text or "Save", save = true },
                { text = "Cancel" },
            }) do
                local control = editor.create_button({
                    height = 1,
                    style = options.button_style
                        or {
                            background = { r = 65, g = 88, b = 120 },
                        },
                }, function()
                    local value = table.concat(chars)
                    if not button.save then
                        finish(nil)
                    elseif options.allow_empty or value:match("%S") then
                        finish(value)
                    end
                end)
                editor.create_text(button.text, { parent = control, style = { align = "center" } })
            end
        end)
    end, function()
        finish(nil)
    end)
    return window
end
