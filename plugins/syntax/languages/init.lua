local languages = {}
local extensions = {}
for _, id in ipairs({
    "rs",
    "cs",
    "yaml",
    "ini",
    "lua",
    "js",
    "html",
    "toml",
    "json",
    "c",
    "php",
    "text",
}) do
    local language = require("syntax.languages." .. id)
    language.words = {}
    for word in (language.keywords or ""):gmatch("%S+") do
        language.words[word] = "keyword"
    end
    for word in (language.types or ""):gmatch("%S+") do
        language.words[word] = "type"
    end
    for word in (language.classes or ""):gmatch("%S+") do
        language.words[word] = "class"
    end
    if language.directives then
        language.directive_words = {}
        for word in language.directives:gmatch("%S+") do
            language.directive_words[word] = true
        end
    end
    languages[#languages + 1] = language
    languages[id] = language
    if language.extension then
        extensions[language.extension] = language
    end
end

function languages.detect(path)
    local extension = path and path:match("%.([^./\\]+)$")
    return extension and extensions[extension:lower()] or languages.text
end

return languages
