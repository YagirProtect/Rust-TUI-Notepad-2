return {
    id = "lua",
    name = "Lua",
    extension = "lua",
    keywords = "and break do else elseif end false for function goto if in local nil not or repeat return then true until while",
    types = "assert error ipairs pairs next pcall xpcall print require select tonumber tostring type setmetatable getmetatable table string math utf8 coroutine io os",
    line_comments = { "--" },
    quotes = { ['"'] = true, ["'"] = true },
    lua_long_strings = true,
}
