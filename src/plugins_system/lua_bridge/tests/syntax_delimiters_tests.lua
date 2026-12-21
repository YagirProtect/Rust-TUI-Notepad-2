local palettes = require("syntax_delimiters.palette")
local matcher = require("syntax_delimiters.matcher")
local colors = assert(palettes.parse("#ff0000, #00FF00"))
assert(#colors == 2 and colors[1].r == 255 and colors[2].g == 255)
assert(palettes.serialize(colors) == "#FF0000, #00FF00")
assert(palettes.to_hex(colors[2]) == "#00FF00")
assert(not pcall(palettes.serialize, {}))
assert(#assert(palettes.parse(" #112233\n#445566 ")) == 2)
for _, value in ipairs({ "", " , ", "#12345", "#GGGGGG", "#123456 trailing", "red" }) do
    local palette, error = palettes.parse(value)
    assert(palette == nil and error, "Invalid palette was accepted: " .. value)
end
assert(palettes.parse(false) == nil)

local function check(text, expected, tokens)
    local spans = matcher.highlight(text, colors, tokens)
    assert(#spans == #expected, "Unexpected delimiter count in " .. text)
    for index, entry in ipairs(expected) do
        assert(
            spans[index].start == entry[1] and spans[index]["end"] == entry[1] + 1,
            "Invalid Unicode offset"
        )
        assert(spans[index].foreground == colors[entry[2]], "Pair color mismatch in " .. text)
    end
end
check(
    "{}(){}()",
    { { 0, 1 }, { 1, 1 }, { 2, 2 }, { 3, 2 }, { 4, 1 }, { 5, 1 }, { 6, 2 }, { 7, 2 } }
)
check("{({})}", { { 0, 1 }, { 1, 2 }, { 2, 1 }, { 3, 1 }, { 4, 2 }, { 5, 1 } })
check("🦀{}é()", { { 1, 1 }, { 2, 1 }, { 4, 2 }, { 5, 2 } })
check("{", { { 0, 1 } })
check("}", {})
check("{(})", { { 0, 1 }, { 1, 2 }, { 3, 2 } })
check("[]<>", {})

local languages = require("syntax.languages")
local highlighter = require("syntax.highlighter")
local syntax_palette = require("syntax.palette")
local source = '{ /* () */ var text = @"{}"; Work(); }'
local tokens = highlighter.highlight(source, languages.cs, syntax_palette)
local spans = matcher.highlight(source, colors, tokens)
assert(
    #spans == 4
        and spans[1].foreground == spans[4].foreground
        and spans[2].foreground == spans[3].foreground
)
local json = '{"}()": "{}", "value": {}}'
local json_spans =
    matcher.highlight(json, colors, highlighter.highlight(json, languages.json, syntax_palette))
assert(#json_spans == 4, "Quoted JSON property names must not be counted as delimiters")
