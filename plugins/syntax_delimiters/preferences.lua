local palette = require("syntax_delimiters.palette")

-- Settings use the existing preference API; the UI edits an array of RGB colors.
return function(editor, folder)
    local cached, defaults
    local function read()
        for _, setting in ipairs(editor.plugins.settings(folder, true)) do
            if setting.key == "palette" then
                if cached and cached.value == setting.value then
                    return cached
                end
                defaults = defaults or assert(palette.parse(setting.default))
                local colors, error = palette.parse(setting.value)
                cached = {
                    value = setting.value,
                    colors = colors or defaults,
                    error = error,
                    defaults = defaults,
                    modified = setting.value ~= setting.default,
                }
                return cached
            end
        end
        error("Syntax Delimiters palette setting is missing")
    end
    return {
        read = read,
        save = function(colors)
            editor.plugins.set_setting(folder, "palette", palette.serialize(colors))
        end,
        reset = function()
            editor.plugins.reset_setting(folder, "palette")
        end,
    }
end
