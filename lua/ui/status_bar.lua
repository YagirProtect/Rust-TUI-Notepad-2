local editor = ...

-- Composite control: items remain ordinary Text/Button nodes with their own styles.
function editor.status_bar(options)
    options = options or {}
    local open = true
    local root = editor.row({
        parent = options.parent,
        region = options.region or (not options.parent and "bottom" or nil),
        width = "fill",
        height = 1,
        gap = 0,
        style = options.style,
    }, function() end)

    local function add(options, on_click)
        assert(open, "Status bar is closed")
        assert(
            type(options) == "table" and type(options.text) == "string",
            "Status item text must be a string"
        )
        local item, text = {}, options.text
        local alive = true
        local width = options.width or editor.text_width(text) + 2
        if on_click then
            assert(type(on_click) == "function", "Status button callback must be a function")
            item.root = editor.create_button(
                { parent = root, width = width, height = 1, style = options.style },
                function()
                    if open and alive then
                        on_click(item)
                    end
                end
            )
            item.label = editor.create_text(
                " " .. text .. " ",
                { parent = item.root, width = "fill", height = 1 }
            )
        else
            item.root = editor.create_text(
                " " .. text .. " ",
                { parent = root, width = width, height = 1, style = options.style }
            )
            item.label = item.root
        end
        function item:set_text(value)
            assert(type(value) == "string", "Status item text must be a string")
            if not open or not alive or text == value then
                return
            end
            text = value
            editor.set_text(item.label, " " .. value .. " ")
            if not options.width then
                editor.set_layout(item.root, { width = editor.text_width(value) + 2, height = 1 })
            end
        end
        function item:set_style(style)
            if open and alive then
                editor.set_style(item.root, style)
            end
        end
        function item:remove()
            if not open or not alive then
                return false
            end
            alive = false
            editor.remove(item.root)
            return true
        end
        return item
    end

    return {
        root = root,
        add_text = function(self, options)
            return add(options)
        end,
        add_button = function(self, options, on_click)
            assert(type(on_click) == "function", "Status button callback must be a function")
            return add(options, on_click)
        end,
        destroy = function()
            if not open then
                return
            end
            open = false
            editor.remove(root)
        end,
    }
end
