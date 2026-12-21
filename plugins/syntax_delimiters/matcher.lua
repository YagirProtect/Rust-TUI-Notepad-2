local matcher = {}
local pairs = { ["{"] = "}", ["("] = ")" }
local closing = { ["}"] = true, [")"] = true }

-- Colors follow opening-delimiter order rather than nesting depth.
-- Positions use Unicode characters; tokens follow the syntax.highlighter contract.
function matcher.highlight(text, colors, tokens)
    assert(#colors > 0, "Delimiter palette must not be empty")
    local spans, stack, position, next_color, token = {}, {}, 0, 1, 1
    tokens = tokens or {}
    for _, code in utf8.codes(text) do
        while tokens[token] and tokens[token]["end"] <= position do
            token = token + 1
        end
        local current = tokens[token]
        local ignored = current
            and current.start <= position
            and (
                current.kind == "string"
                or current.kind == "comment"
                or current.kind == "property"
            )
        if not ignored and code < 128 then
            local char = string.char(code)
            local color
            if pairs[char] then
                color = colors[next_color]
                next_color = next_color % #colors + 1
                stack[#stack + 1] = { char = char, color = color }
            elseif closing[char] and stack[#stack] and pairs[stack[#stack].char] == char then
                color = stack[#stack].color
                stack[#stack] = nil
            end
            if color then
                spans[#spans + 1] = { start = position, ["end"] = position + 1, foreground = color }
            end
        end
        position = position + 1
    end
    return spans
end

return matcher
