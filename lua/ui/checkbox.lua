local editor = ...

-- An ordinary button handles mouse input, focus, and Space/Enter inside the window.
function editor.checkbox(options, on_change)
    assert(
        type(options) == "table" and type(options.text) == "string",
        "Checkbox text must be a string"
    )
    assert(
        options.checked == nil or type(options.checked) == "boolean",
        "Checkbox checked must be a boolean"
    )
    assert(
        on_change == nil or type(on_change) == "function",
        "Checkbox on_change must be a function"
    )
    local checked, label = options.checked or false, nil
    local function refresh()
        editor.set_text(label, (checked and "[x] " or "[ ] ") .. options.text)
    end
    local root = editor.create_button(options, function()
        local next_value = not checked
        -- The callback may reject the change, for example when saving settings fails.
        if on_change and on_change(next_value) == false then
            return
        end
        checked = next_value
        refresh()
    end)
    label = editor.create_text((checked and "[x] " or "[ ] ") .. options.text, { parent = root })
    return {
        root = root,
        checked = function()
            return checked
        end,
        set_checked = function(self, value)
            assert(type(value) == "boolean", "Checkbox checked must be a boolean")
            checked = value
            refresh()
        end,
    }
end
