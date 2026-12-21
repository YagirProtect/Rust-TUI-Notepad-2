local format = require("hello.format")
local clicks = 0
editor.column({ region = "top", height = "auto" }, function()
    local label = editor.create_text(format.caption(clicks))
    local button = editor.create_button(
        { width = 18, height = 1, style = { background = { r = 45, g = 75, b = 100 } } },
        function()
            clicks = clicks + 1
            editor.set_text(label, format.caption(clicks))
        end
    )
    editor.create_text("Say hello", { parent = button, style = { align = "center" } })
end)
