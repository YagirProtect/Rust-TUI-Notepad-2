-- Fixed UI fixture independent of the user's installed plugins.
editor.create_text("Привет из Lua!")
editor.create_text("Плагин создал ещё одну строку. Esc — выход.")
local label = editor.create_text("Загрузка...")

local function update_clock()
    editor.set_text(
        label,
        "Время: " .. os.date(editor.prefs.get("demo.time_format", "%H:%M:%S"))
    )
    editor.after(1000, update_clock)
end
editor.after(1000, update_clock)

local clicks = 0
local click_status = editor.create_text("Нажатий: 0")
editor.register_command("demo.increment", function()
    clicks = clicks + 1
    editor.set_text(click_status, "Нажатий: " .. clicks)
end)
editor.bind_key("Ctrl+K", "demo.increment")

local button = editor.create_button({
    width = 26,
    height = 3,
    style = { background = { r = 30, g = 100, b = 180 } },
}, function()
    editor.run_command("demo.increment")
end)
editor.create_text("Нажми меня", {
    parent = button,
    width = "fill",
    height = "fill",
    style = {
        foreground = { r = 255, g = 240, b = 180 },
        bold = true,
        align = "center",
        vertical_align = "center",
    },
})

editor.column({ gap = 1 }, function()
    editor.create_text("Контейнеры Row / Column", { style = { bold = true } })
    editor.row({ gap = 2 }, function()
        editor.column({ width = 18 }, function()
            editor.create_text("Имя:")
            editor.create_text("Документ")
        end)
        editor.column({ width = 18 }, function()
            editor.create_text("Состояние:")
            editor.create_text("Готов")
        end)
        local reset = editor.create_button({
            width = 14,
            height = 2,
            style = { background = { r = 70, g = 110, b = 70 } },
        }, function()
            clicks = 0
            editor.set_text(click_status, "Нажатий: 0")
        end)
        editor.create_text("Сбросить", {
            parent = reset,
            width = "fill",
            height = "fill",
            style = { align = "center", vertical_align = "center" },
        })
    end)
end)
