local editor = ...

-- Form input owns its draft without creating a Workspace document or an editor tab.
function editor.text_input(options, on_submit)
    options = options or {}
    assert(type(options) == "table", "Text input options must be a table")
    assert(
        on_submit == nil or type(on_submit) == "function",
        "Text input submit must be a function"
    )
    assert(
        options.on_change == nil or type(options.on_change) == "function",
        "Text input change must be a function"
    )
    assert(
        options.on_cancel == nil or type(options.on_cancel) == "function",
        "Text input cancel must be a function"
    )
    assert(
        options.on_key == nil or type(options.on_key) == "function",
        "Text input key handler must be a function"
    )
    assert(
        options.multiline == nil or type(options.multiline) == "boolean",
        "Text input multiline must be a boolean"
    )
    local chars, cursor, anchor = {}, 0, 0
    local preferred_column
    local function characters(value)
        local result = {}
        value = value:gsub("\r\n", "\n"):gsub("\r", "\n")
        for _, code in utf8.codes(value) do
            if
                (code >= 32 and (code < 127 or code > 159))
                or (options.multiline and (code == 10 or code == 9))
            then
                result[#result + 1] = utf8.char(code)
            end
        end
        return result
    end
    local function assign(value)
        chars = characters(value)
        cursor, anchor = #chars, #chars
        preferred_column = nil
    end
    assign(options.value or "")
    local committed = table.concat(chars)
    local control = {}
    local function render()
        editor.set_text_input(control.root, table.concat(chars), cursor, anchor, options.multiline)
    end
    local function changed()
        preferred_column = nil
        render()
        if options.on_change then
            options.on_change(table.concat(chars))
        end
    end
    local function remove_selection()
        local first, last = math.min(cursor, anchor), math.max(cursor, anchor)
        for _ = first + 1, last do
            table.remove(chars, first + 1)
        end
        cursor, anchor = first, first
    end
    local function insert(value)
        remove_selection()
        for _, character in ipairs(characters(value)) do
            table.insert(chars, cursor + 1, character)
            cursor = cursor + 1
        end
        anchor = cursor
        changed()
    end
    local function line_bounds(position)
        local first, last = position, position
        while first > 0 and chars[first] ~= "\n" do
            first = first - 1
        end
        while last < #chars and chars[last + 1] ~= "\n" do
            last = last + 1
        end
        return first, last
    end
    function control:get_value()
        return table.concat(chars)
    end
    function control:set_value(value)
        assign(value)
        committed = table.concat(chars)
        render()
    end
    function control:select_all()
        anchor, cursor = 0, #chars
        render()
    end
    function control:commit()
        local value = table.concat(chars)
        if value ~= committed and on_submit and on_submit(value) == false then
            return false
        end
        committed = table.concat(chars)
        return true
    end
    function control:cancel()
        assign(committed)
        changed()
        if options.on_cancel then
            options.on_cancel()
        end
    end
    control.root = editor.create_text_input(committed, options, function(key, text)
        if options.on_key and options.on_key(key, text) == true then
            return
        end
        if key == "focus" or key == "click" then
            preferred_column = nil
            cursor = math.max(0, math.min(#chars, tonumber(text) or #chars))
            if key == "focus" and options.select_on_focus then
                anchor, cursor = 0, #chars
            else
                anchor = cursor
            end
        elseif key == "word" then
            anchor, cursor = editor.word_range(table.concat(chars), tonumber(text) or cursor)
        elseif
            options.multiline and (key == "enter" or key == "shift_enter" or key == "newline")
        then
            insert("\n")
            return
        elseif key == "blur" or key == "enter" or key == "shift_enter" then
            control:commit()
        elseif key == "cancel" then
            control:cancel()
            return
        elseif key == "select_all" then
            anchor, cursor = 0, #chars
        elseif key == "text" then
            insert(text or "")
            return
        elseif key == "backspace" then
            if cursor ~= anchor then
                remove_selection()
            elseif cursor > 0 then
                table.remove(chars, cursor)
                cursor = cursor - 1
                anchor = cursor
            end
            changed()
            return
        elseif key == "delete" then
            if cursor ~= anchor then
                remove_selection()
            else
                table.remove(chars, cursor + 1)
            end
            changed()
            return
        else
            local extend = key:sub(1, 6) == "shift_"
            local direction = extend and key:sub(7) or key
            local first, last = line_bounds(cursor)
            if direction == "left" then
                if not extend and cursor ~= anchor then
                    cursor = math.min(cursor, anchor)
                else
                    cursor = math.max(0, cursor - 1)
                end
            elseif direction == "right" then
                if not extend and cursor ~= anchor then
                    cursor = math.max(cursor, anchor)
                else
                    cursor = math.min(#chars, cursor + 1)
                end
            elseif direction == "home" then
                cursor = options.multiline and first or 0
            elseif direction == "end" then
                cursor = options.multiline and last or #chars
            elseif options.multiline and (direction == "up" or direction == "down") then
                preferred_column = preferred_column or (cursor - first)
                if direction == "up" and first > 0 then
                    local previous = line_bounds(first - 1)
                    cursor = math.min(previous + preferred_column, first - 1)
                elseif direction == "down" and last < #chars then
                    local following, following_end = line_bounds(last + 1)
                    cursor = math.min(following + preferred_column, following_end)
                end
            else
                return
            end
            if direction ~= "up" and direction ~= "down" then
                preferred_column = nil
            end
            if not extend then
                anchor = cursor
            end
        end
        render()
    end)
    if options.select_on_focus then
        anchor = 0
        render()
    end
    return control
end
