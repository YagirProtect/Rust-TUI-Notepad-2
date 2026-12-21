local host = editor.plugins.require("default")
local output
local tab = host.create_tab({ title = "Example clock" }, function()
    output = editor.create_generated_editor({ width = "fill", height = "fill" })
end)

local function tick()
    if not tab:is_open() then
        return
    end
    -- Schedule only after completion: at most one generated-text update is pending.
    output:set_text(os.date("%Y-%m-%d\n%H:%M:%S"), function(applied)
        if applied and tab:is_open() then
            editor.after(1000, tick)
        end
    end)
end
tick()
