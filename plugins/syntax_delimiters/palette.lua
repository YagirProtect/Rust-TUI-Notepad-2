local palette = {}

function palette.to_hex(color)
    return string.format("#%02X%02X%02X", color.r, color.g, color.b)
end

function palette.serialize(colors)
    assert(#colors > 0, "Palette must contain at least one color")
    local values = {}
    for index, color in ipairs(colors) do
        values[index] = palette.to_hex(color)
    end
    return table.concat(values, ", ")
end

function palette.parse(value)
    if type(value) ~= "string" then
        return nil, "Palette must be a list of #RRGGBB colors."
    end
    local colors = {}
    for token in value:gmatch("[^,%s]+") do
        if not token:match("^#%x%x%x%x%x%x$") then
            return nil, "Invalid color: " .. token .. ". Use #RRGGBB colors separated by commas."
        end
        colors[#colors + 1] = {
            r = tonumber(token:sub(2, 3), 16),
            g = tonumber(token:sub(4, 5), 16),
            b = tonumber(token:sub(6, 7), 16),
        }
    end
    if #colors == 0 then
        return nil, "Palette must contain at least one #RRGGBB color."
    end
    return colors
end

return palette
