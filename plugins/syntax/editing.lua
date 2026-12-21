local editing = {}
local pairs = { ["{"] = "}", ["("] = ")", ["["] = "]", ['"'] = '"', ["'"] = "'" }
local closing = { ["}"] = true, [")"] = true, ["]"] = true }
local widths = { js = 2, json = 2, yaml = 2, html = 2 }

local function first(text)
    return text:match("^" .. utf8.charpattern)
end

local function last(text)
    return text ~= "" and text:sub(utf8.offset(text, -1)) or nil
end

local function escaped(text)
    local count = 0
    for index = #text, 1, -1 do
        if text:sub(index, index) ~= "\\" then
            break
        end
        count = count + 1
    end
    return count % 2 == 1
end

local function edit(start, finish, text)
    return { start = start, ["end"] = finish, text = text }
end

local function change(edits, anchor, head)
    return { edits = edits, anchor = anchor, head = head or anchor }
end

local function token_at(input, spans, language)
    local position = input.selection_start
    local low, high, candidate = 1, #spans, nil
    while low <= high do
        local middle = (low + high) // 2
        if spans[middle].start < position then
            candidate, low = spans[middle], middle + 1
        else
            high = middle - 1
        end
    end
    if not candidate then
        return nil
    end
    if position < candidate["end"] then
        return candidate.kind
    end
    if candidate.kind == "comment" and position == candidate["end"] then
        for _, block in ipairs(language.block_comments or {}) do
            if input.line_before:sub(-#block[2]) == block[2] then
                return nil
            end
        end
        if language.lua_long_strings and input.line_before:match("%]=*%]$") then
            return nil
        end
        return "comment"
    end
end

local function opens_scope(before, language)
    local char = last(before)
    if char == "{" or char == "(" or char == "[" then
        return true
    end
    if language.id == "yaml" and char == ":" then
        return true
    end
    if language.id == "lua" then
        for _, word in ipairs({ "then", "do", "else", "repeat" }) do
            if before:match("%f[%a]" .. word .. "$") then
                return true
            end
        end
        return before:match("%f[%a]function%s*[%w_.:]*%s*%b()$") ~= nil
    end
    return false
end

local function opening_indent(input, source, spans, closer)
    if not source then
        return nil
    end
    local stack, line_start, position, token = {}, 1, 0, 1
    for byte, code in utf8.codes(source) do
        if position >= input.selection_start then
            break
        end
        while spans[token] and spans[token]["end"] <= position do
            token = token + 1
        end
        local span = spans[token]
        local ignored = span
            and span.start <= position
            and (span.kind == "string" or span.kind == "comment" or span.kind == "property")
        if not ignored and code < 128 then
            local char = string.char(code)
            if closing[pairs[char]] then
                stack[#stack + 1] = { char = char, indent = source:match("^[ \t]*", line_start) }
            elseif closing[char] and stack[#stack] and pairs[stack[#stack].char] == char then
                stack[#stack] = nil
            end
        end
        if code == 10 then
            line_start = byte + 1
        end
        position = position + 1
    end
    local opening = stack[#stack]
    if opening and pairs[opening.char] == closer then
        return opening.indent
    end
end

function editing.handle(input, language, spans, source)
    if language.id == "text" then
        return nil
    end
    local start, finish = input.selection_start, input.selection_end
    local empty = start == finish
    local before, after = input.line_before, input.line_after
    local left, right = last(before), first(after)
    local context = token_at(input, spans or {}, language)

    if input.kind == "enter" then
        if context == "string" then
            return nil
        end
        local indent = before:match("^[ \t]*")
        local trimmed = before:gsub("[ \t]+$", "")
        local deeper = context ~= "comment" and opens_scope(trimmed, language)
        local unit = indent:find("\t", 1, true) and "\t"
            or string.rep(" ", widths[language.id] or 4)
        local next_indent = indent .. (deeper and unit or "")
        local following_space = after:match("^[ \t]*")
        local following = after:sub(#following_space + 1)
        local text = "\n" .. next_indent
        local closer = first(following)
        if context ~= "comment" and closing[closer] then
            local closing_indent
            if deeper and pairs[last(trimmed)] == closer then
                closing_indent = indent
            else
                closing_indent = opening_indent(input, source, spans or {}, closer)
            end
            if closing_indent then
                text = text .. "\n" .. closing_indent
            end
        end
        -- Replace indentation after the cursor to avoid doubling spaces when splitting a line.
        return change({ edit(start, finish + #following_space, text) }, start + 1 + #next_indent)
    end

    if input.kind == "backspace" then
        if empty and context ~= "string" and after == "" and before:match("^[ \t]+$") then
            local line_start = start - #before
            local from = line_start > 0 and line_start - 1 or 0
            return change({ edit(from, finish, "") }, from)
        end
        if (left == '"' or left == "'") and escaped(before:sub(1, -2)) then
            return nil
        end
        if
            empty
            and context ~= "comment"
            and pairs[left] == right
            and left ~= nil
            and (context ~= "string" or left == '"' or left == "'")
        then
            return change({ edit(start - 1, finish + 1, "") }, start - 1)
        end
        return nil
    end

    local char = input.text
    local quote = char == '"' or char == "'"
    if context == "comment" or quote and escaped(before) then
        return nil
    end
    if empty and right == char and (closing[char] and context ~= "string" or quote) then
        return change({}, start + 1)
    end
    if context == "string" then
        return nil
    end
    local close = pairs[char]
    if not close then
        return nil
    end
    if not empty then
        local anchor, head = start + 1, finish + 1
        if input.anchor > input.head then
            anchor, head = head, anchor
        end
        return change({ edit(finish, finish, close), edit(start, start, char) }, anchor, head)
    end
    -- Do not pair an apostrophe inside a word or before a lifetime name.
    if char == "'" and (left and left:match("[%w_]") or right and right:match("[%w_]")) then
        return nil
    end
    if right and not right:match("%s") and not closing[right] and not right:match("[,;:]") then
        return nil
    end
    return change({ edit(start, finish, char .. close) }, start + 1)
end

return editing
