local tabs
local first, second, pinned
local status = editor.create_text("Ready", { region = "bottom", height = 1 })
local selections, requests, reorders, builds = 0, 0, 0, 0

tabs = editor.tabs({
    region = "center",
    bar_style = { background = { r = 10, g = 20, b = 30 } },
    tab_style = {
        foreground = { r = 110, g = 120, b = 130 },
        background = { r = 20, g = 30, b = 40 },
    },
    active_tab_style = { background = { r = 50, g = 60, b = 70 } },
    content_style = { background = { r = 4, g = 5, b = 6 } },
    on_select = function()
        selections = selections + 1
    end,
    on_close = function(tab)
        requests = requests + 1
        editor.set_text(status, "Close requested " .. requests)
        -- Defer the decision, for example until the user answers a plugin dialog.
    end,
    on_reorder = function(tab, from, to)
        reorders = reorders + 1
        editor.set_text(status, "Moved " .. from .. " to " .. to)
    end,
})

first = tabs:add({
    title = "Tools",
    style = { foreground = { r = 200, g = 210, b = 220 } },
    active_style = { bold = true },
    content_style = { background = { r = 7, g = 8, b = 9 } },
}, function(tab)
    builds = builds + 1
    editor.create_text("Tools body")
    local clicks = 0
    local label
    local button = editor.create_button({ height = 1 }, function()
        clicks = clicks + 1
        editor.set_text(label, "Count " .. clicks)
    end)
    label = editor.create_text("Count 0", { parent = button })
end)
second = tabs:add({ title = "Settings", select = false }, function(tab)
    builds = builds + 1
    editor.row({ height = 1 }, function()
        editor.create_text("Settings body", { width = 16 })
        editor.create_text("Nested content", { width = "fill" })
    end)
end)
pinned = tabs:add({ title = "Pinned", select = false, closable = false }, function()
    builds = builds + 1
    editor.create_text("Pinned body")
end)

editor.register_command("test.inspect", function()
    assert(builds == 3)
    assert(tabs:active() == first)
    assert(#tabs:items() == 3)
    local copy = tabs:items()
    table.remove(copy)
    assert(#tabs:items() == 3)
    editor.set_text(status, "Verified " .. selections)
end)
editor.register_command("test.move", function()
    assert(tabs:move(second, 1))
    assert(tabs:items()[1] == second)
    assert(tabs:active() == first)
    assert(reorders == 1)
    tabs:previous()
    assert(tabs:active() == second)
    tabs:next()
    assert(tabs:active() == first)
    tabs:set_title(second, "Preferences")
    editor.set_text(status, "Order verified")
end)
editor.register_command("test.remove", function()
    assert(requests == 1)
    assert(tabs:remove(first))
    assert(tabs:active() == second)
    assert(not tabs:remove(first))
    assert(not tabs:select(first))
    assert(not tabs:close(pinned))
    assert(tabs:remove(second))
    assert(tabs:remove(pinned))
    assert(tabs:active() == nil and #tabs:items() == 0)
    assert(not tabs:next() and not tabs:previous())
    tabs:add({ title = "New content" }, function(tab)
        editor.create_text("Added later", { parent = tab.content })
    end)
    editor.set_text(status, "Removed and added")
end)
editor.register_command("test.popup_remove", function()
    assert(tabs:remove(second))
    editor.set_text(status, "Popup removed")
end)
editor.register_command("test.destroy", function()
    tabs:destroy()
    tabs:destroy()
    assert(tabs:active() == nil and #tabs:items() == 0)
    assert(not tabs:select(first) and not tabs:move(first, 1))
    editor.set_text(status, "Destroyed")
end)
