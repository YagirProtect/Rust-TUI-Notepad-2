local default = editor.plugins.require("default")
local failures = require("error_demo.failures")

if editor.prefs.get("error_demo.fail_on_startup", false) then
    failures.startup()
end

local status, tab
local button_style = {
    foreground = { r = 235, g = 240, b = 250 },
    background = { r = 75, g = 48, b = 62 },
}

local function button(text, callback)
    local id = editor.create_button({ width = 24, height = 1, style = button_style }, callback)
    editor.create_text(text, { parent = id, width = "fill", style = { align = "center" } })
end

tab = default.create_tab({ title = "Error Demo" }, function()
    editor.create_text("Intentional plugin errors", { style = { bold = true } })
    editor.create_text(
        "Click a button, then inspect logs/notepad2.log beside the executable. Errors do not open a message box.",
        { wrap = true, height = "auto" }
    )
    editor.create_text("", { height = 1 })
    editor.row({ height = 1, gap = 1 }, function()
        button("Runtime error", failures.runtime)
        button("Syntax error", failures.syntax)
    end)
    editor.create_text("", { height = 1 })
    editor.row({ height = 1, gap = 1 }, function()
        button("Timer error (1s)", function()
            editor.set_text(
                status,
                "Timer scheduled; its error will be written to the log in one second."
            )
            editor.after(1000, function()
                if tab:is_open() then
                    failures.runtime()
                end
            end)
        end)
        button("Invalid UI command", function()
            -- Use a deliberately missing node to demonstrate deferred UI validation.
            editor.set_text(999999999, "This node does not exist")
        end)
    end)
    editor.create_text("", { height = 1 })
    editor.row({ height = 1, gap = 1 }, function()
        button("Lua execution limit", failures.limit)
        button("Still working", function()
            editor.set_text(status, "Still working: successful callback after an error.")
        end)
    end)
    editor.create_text("", { height = 1 })
    status = editor.create_text("Ready. The Lua limit test briefly pauses the interface.", {
        wrap = true,
        height = "auto",
    })
end)
