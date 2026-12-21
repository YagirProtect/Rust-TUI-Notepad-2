local highlighter = {}

local function starts(text, position, token)
    return text:sub(position, position + #token - 1) == token
end

local function identifier(byte)
    return byte
        and (
            byte >= 128
            or byte >= 65 and byte <= 90
            or byte >= 97 and byte <= 122
            or byte >= 48 and byte <= 57
            or byte == 95
        )
end

local function block_end(text, position, opening, closing)
    local finish = text:find(closing, position + #opening, true)
    return finish and finish + #closing - 1 or #text
end

local function quoted_end(text, position, quote, multiline, doubled)
    local cursor = position + 1
    while cursor <= #text do
        local char = text:sub(cursor, cursor)
        if char == quote then
            if doubled and starts(text, cursor, quote .. quote) then
                cursor = cursor + 2
            else
                return cursor, true
            end
        elseif char == "\\" and not doubled then
            cursor = cursor + 2
        elseif char == "\n" and not multiline then
            return cursor - 1, false
        else
            cursor = cursor + 1
        end
    end
    return #text, false
end

local function character_count(text, first, last)
    return first <= last and assert(utf8.len(text, first, last), "Invalid UTF-8 in document") or 0
end

local function line_prefix_is_whitespace(text, position)
    for cursor = position - 1, 1, -1 do
        local byte = text:byte(cursor)
        if byte == 10 then
            return true
        end
        if byte ~= 32 and byte ~= 9 and byte ~= 13 and byte ~= 11 and byte ~= 12 then
            return false
        end
    end
    return true
end

-- Results use core coordinates: Unicode character offsets in [start, end).
-- Convert Lua byte offsets in one sequential pass, without a table entry per character.
function highlighter.highlight(text, language, palette)
    if language.id == "text" then
        return {}
    end
    local spans, position, mapped_until, character = {}, 1, 1, 0
    local in_tag, expect_tag = false, false
    local function emit(first, last, kind)
        if first > last then
            return
        end
        character = character + character_count(text, mapped_until, first - 1)
        local finish = character + character_count(text, first, last)
        spans[#spans + 1] =
            { start = character, ["end"] = finish, foreground = assert(palette[kind]), kind = kind }
        character, mapped_until = finish, last + 1
    end

    while position <= #text do
        local finish, kind
        local char = text:sub(position, position)

        if language.lua_long_strings then
            local equals = text:match("^%-%-%[(=*)%[", position)
            if equals then
                finish, kind =
                    block_end(text, position, "--[" .. equals .. "[", "]" .. equals .. "]"),
                    "comment"
            else
                equals = text:match("^%[(=*)%[", position)
                if equals then
                    finish, kind =
                        block_end(text, position, "[" .. equals .. "[", "]" .. equals .. "]"),
                        "string"
                end
            end
        end
        if not finish then
            for _, block in ipairs(language.block_comments or {}) do
                if starts(text, position, block[1]) then
                    finish, kind = block_end(text, position, block[1], block[2]), "comment"
                    break
                end
            end
        end
        if not finish then
            for _, token in ipairs(language.line_comments or {}) do
                if starts(text, position, token) then
                    finish, kind = (text:find("\n", position, true) or #text + 1) - 1, "comment"
                    break
                end
            end
        end

        -- A directive starts after indentation at the beginning of a line; match its entire name.
        if
            not finish
            and language.directive_words
            and char == "#"
            and line_prefix_is_whitespace(text, position)
        then
            local word, after = text:match("^#[ \t]*([%a_][%w_]*)()", position)
            if word and language.directive_words[word] and not identifier(text:byte(after)) then
                finish = after - 1
                kind = language.directive_kinds and language.directive_kinds[word] or "keyword"
            end
        end

        if not finish and language.html then
            if char == "<" then
                in_tag, expect_tag, finish, kind = true, true, position, "tag"
            elseif char == ">" then
                in_tag, expect_tag, finish, kind = false, false, position, "tag"
            elseif not in_tag then
                position = position + 1
                goto continue
            end
        end

        if not finish and language.rust_raw then
            local hashes = text:match('^r(#+)"', position)
            if starts(text, position, 'r"') then
                hashes = ""
            end
            if hashes then
                finish, kind =
                    block_end(text, position, "r" .. hashes .. '"', '"' .. hashes), "string"
            end
        end
        if not finish and language.verbatim_strings and starts(text, position, '@"') then
            finish, kind = quoted_end(text, position + 1, '"', true, true), "string"
        end
        if
            not finish
            and language.triple_quotes
            and (starts(text, position, '"""') or starts(text, position, "'''"))
        then
            local delimiter = text:sub(position, position + 2)
            finish, kind = block_end(text, position, delimiter, delimiter), "string"
        end
        if not finish and language.quotes and language.quotes[char] then
            if language.char_literals and char == "'" then
                local lifetime = text:match("^'([%a_][%w_]*)", position)
                if lifetime and not starts(text, position + 1 + #lifetime, "'") then
                    position = position + 1 + #lifetime
                    goto continue
                end
            end
            local closed
            finish, closed = quoted_end(
                text,
                position,
                char,
                language.multiline_quotes and language.multiline_quotes[char]
            )
            -- A Rust lifetime such as 'a is not an unterminated character literal.
            if language.char_literals and char == "'" and not closed then
                finish = nil
            else
                kind = language.keys
                        and text:find("^%s*" .. language.keys, finish + 1)
                        and "property"
                    or "string"
            end
        end
        if not finish and language.sections and char == "[" then
            local close = text:find("]", position + 1, true)
            local newline = text:find("\n", position + 1, true)
            if close and (not newline or close < newline) then
                finish, kind = close, "section"
                if starts(text, position, "[[") and text:sub(close + 1, close + 1) == "]" then
                    finish = close + 1
                end
            end
        end
        if not finish and language.variables and char == "$" then
            local cursor = position + 1
            while identifier(text:byte(cursor)) do
                cursor = cursor + 1
            end
            if cursor > position + 1 then
                finish, kind = cursor - 1, "variable"
            end
        end
        if not finish and char:match("%d") then
            local _, ending = text:find("^0[xX][%da-fA-F_]+", position)
            if not ending then
                _, ending = text:find("^%d[%d_]*%.?[%d_]*[eE][+-]?[%d_]+", position)
            end
            if not ending then
                _, ending = text:find("^%d[%d_]*%.?[%d_]*", position)
            end
            finish, kind = ending, "number"
        end
        if not finish and identifier(text:byte(position)) then
            local cursor = position + 1
            while
                identifier(text:byte(cursor))
                or language.keys and text:sub(cursor, cursor):match("[%.%-]")
                or language.html and text:sub(cursor, cursor):match("[%.:%-]")
            do
                cursor = cursor + 1
            end
            local word = text:sub(position, cursor - 1)
            kind = language.words[word]
            if not kind and language.classify_identifier then
                kind = language.classify_identifier(word)
            end
            if language.keys and text:find("^%s*" .. language.keys, cursor) then
                kind = "property"
            end
            if language.html and in_tag then
                kind = expect_tag and "tag" or "attribute"
                expect_tag = false
            end
            if kind then
                finish = cursor - 1
            else
                position = cursor
                goto continue
            end
        end

        if finish then
            emit(position, finish, kind)
            position = finish + 1
        else
            position = position + 1
        end
        ::continue::
    end
    return spans
end

return highlighter
