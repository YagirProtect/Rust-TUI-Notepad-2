local editor, exports = ...

-- Shared plugin contract; load order determines when each API becomes available.
function editor.plugins.export(name, api)
    assert(type(name) == "string" and name ~= "", "Plugin API name must be a nonempty string")
    assert(type(api) == "table", "Plugin API must be a table")
    assert(exports[name] == nil, "Plugin API '" .. name .. "' is already exported")
    exports[name] = api
end

function editor.plugins.require(name)
    assert(type(name) == "string", "Plugin API name must be a string")
    local api = exports[name]
    assert(
        api,
        "Plugin API '"
            .. name
            .. "' is unavailable. Enable its provider and load it first in plugins/init.json."
    )
    return api
end
