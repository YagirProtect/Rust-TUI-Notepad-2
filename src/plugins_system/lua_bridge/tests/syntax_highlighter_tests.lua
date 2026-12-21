local languages = require("syntax.languages")
local highlighter = require("syntax.highlighter")
local palette = require("syntax.palette")

local function tokens(text, id)
    local result = {}
    for _, span in ipairs(highlighter.highlight(text, languages[id], palette)) do
        local first = utf8.offset(text, span.start + 1)
        local finish = utf8.offset(text, span["end"] + 1) or #text + 1
        result[#result + 1] = {
            text = text:sub(first, finish - 1),
            kind = span.kind,
            start = span.start,
            finish = span["end"],
        }
    end
    return result
end

local function expect(text, id, expected)
    local actual = tokens(text, id)
    for _, target in ipairs(expected) do
        local found = false
        for _, token in ipairs(actual) do
            if token.text == target[1] and token.kind == target[2] then
                found = true
            end
        end
        assert(found, id .. ": missing " .. target[2] .. " token " .. target[1])
    end
    return actual
end

expect('pub fn main() { let n: u32 = 42; // return\n"fn" }', "rs", {
    { "pub", "keyword" },
    { "fn", "keyword" },
    { "u32", "type" },
    { "42", "number" },
    { "// return", "comment" },
    { '"fn"', "string" },
})
expect('public class Demo { string s = @"a ""class"""; /* return */ }', "cs", {
    { "public", "keyword" },
    { "class", "keyword" },
    { "string", "type" },
    { '@"a ""class"""', "string" },
    { "/* return */", "comment" },
})
expect(
    "IEnumerator Move(IEnumerable<GameObject> items, Action<Transform> callback) { ICustomService service; IList<Component> list; }",
    "cs",
    {
        { "IEnumerator", "interface" },
        { "IEnumerable", "interface" },
        { "ICustomService", "interface" },
        { "IList", "interface" },
        { "GameObject", "class" },
        { "Action", "class" },
        { "Transform", "class" },
        { "Component", "class" },
    }
)
expect(
    "class Player : MonoBehaviour { Rigidbody body; List<GameObject> objects; Input input; Image image; }",
    "cs",
    {
        { "MonoBehaviour", "class" },
        { "Rigidbody", "class" },
        { "List", "class" },
        { "GameObject", "class" },
        { "Input", "class" },
        { "Image", "class" },
    }
)
local csharp_plain = tokens(
    'I Index Identifier myIEnumerator "IEnumerator GameObject" /* ICustomService Action */ // IList MonoBehaviour',
    "cs"
)
assert(
    #csharp_plain == 3
        and csharp_plain[1].kind == "string"
        and csharp_plain[2].kind == "comment"
        and csharp_plain[3].kind == "comment",
    "C# name rules must match whole identifiers outside comments and strings"
)
assert(
    #tokens("IEnumerator Action MonoBehaviour", "lua") == 0,
    "C# identifier rules must stay in the C# module"
)
expect(
    "#region Helpers\n\t#if UNITY_EDITOR\n  #ifelse OTHER\n#else\n#elif OTHER\n#endif\n#end\n#endregion\n# define DEBUG",
    "cs",
    {
        { "#region", "region" },
        { "#if", "keyword" },
        { "#ifelse", "keyword" },
        { "#else", "keyword" },
        { "#elif", "keyword" },
        { "#endif", "keyword" },
        { "#end", "keyword" },
        { "#endregion", "region" },
        { "# define", "keyword" },
    }
)
local directives_plain = tokens(
    '"#region" /*\n#if DEBUG\n*/\n// #endregion\n  #regionSuffix\n#regionИмя\nvalue #region',
    "cs"
)
assert(
    #directives_plain == 3
        and directives_plain[1].kind == "string"
        and directives_plain[2].kind == "comment"
        and directives_plain[3].kind == "comment",
    "Directives must start a line and match a whole name outside comments and strings"
)
assert(#tokens("#region\n#endregion", "rs") == 0, "C# directives must not affect other languages")
expect('enabled: true\ncount: 12 # false\nname: "true"', "yaml", {
    { "enabled", "property" },
    { "true", "keyword" },
    { "12", "number" },
    { "# false", "comment" },
    { '"true"', "string" },
})
local ini_sample = "[editor]\nenabled = true\n; false"
expect(ini_sample, "ini", {
    { "[editor]", "section" },
    { "enabled", "property" },
    { "true", "keyword" },
    { "; false", "comment" },
})
expect("local x = 3\n--[=[ return\nend ]=]\nreturn [==[local]==]", "lua", {
    { "local", "keyword" },
    { "3", "number" },
    { "--[=[ return\nend ]=]", "comment" },
    { "return", "keyword" },
    { "[==[local]==]", "string" },
})
expect("export const n = 1.5e-2; // return\n`let\ntrue`", "js", {
    { "export", "keyword" },
    { "const", "keyword" },
    { "1.5e-2", "number" },
    { "// return", "comment" },
    { "`let\ntrue`", "string" },
})
local html = expect('<div class="hello">123 true<!-- div -->word</div>', "html", {
    { "div", "tag" },
    { "class", "attribute" },
    { '"hello"', "string" },
    { "<!-- div -->", "comment" },
})
for _, token in ipairs(html) do
    assert(token.text ~= "123" and token.text ~= "true", "HTML body should stay plain")
end
expect('[editor]\nenabled = true\nname = """hello\nworld"""', "toml", {
    { "[editor]", "section" },
    { "enabled", "property" },
    { "true", "keyword" },
    { '"""hello\nworld"""', "string" },
})
expect('{"name": "true", "active": false, "n": 0x10}', "json", {
    { '"name"', "property" },
    { '"true"', "string" },
    { "false", "keyword" },
    { "0x10", "number" },
})
expect("int main(void) { return 0; /* int\nreturn */ }", "c", {
    { "int", "type" },
    { "void", "type" },
    { "return", "keyword" },
    { "0", "number" },
    { "/* int\nreturn */", "comment" },
})
expect('<?php function hello($name) { echo "return"; return null; }', "php", {
    { "function", "keyword" },
    { "$name", "variable" },
    { "echo", "keyword" },
    { '"return"', "string" },
    { "return", "keyword" },
    { "null", "keyword" },
})
assert(#tokens("fn true 42 -- text", "text") == 0)

local source = '-- 🦀\nlocal имя = "é" -- return\nreturn true'
local unicode = expect(source, "lua", {
    { "-- 🦀", "comment" },
    { "local", "keyword" },
    { '"é"', "string" },
    { "-- return", "comment" },
    { "return", "keyword" },
})
assert(
    unicode[2].start == 5 and unicode[2].finish == 10,
    "Offsets must count Unicode characters, not bytes"
)
local hidden = tokens('"return true" -- local false\nlocality return_value local', "lua")
assert(
    #hidden == 3 and hidden[3].text == "local",
    "Only whole words outside strings/comments are keywords"
)
local unterminated = tokens("fn main() { /* return\nlet", "rs")
assert(unterminated[#unterminated].kind == "comment")
expect(
    'let s = r##"fn "return""##; let x = 0xff;',
    "rs",
    { { 'r##"fn "return""##', "string" }, { "0xff", "number" } }
)
local lifetimes = tokens("fn read<'a, 'b>(s: &'a str) -> &'b str { 'x' }", "rs")
for _, token in ipairs(lifetimes) do
    if token.kind == "string" then
        assert(token.text == "'x'", "Rust lifetime must not become a string")
    end
end

for _, language in ipairs(languages) do
    assert(languages.detect("C:\\folder\\a." .. (language.extension or "txt")) == language)
    if language.extension then
        assert(languages.detect("/folder/a." .. language.extension:upper()) == language)
    end
end
assert(languages.detect(nil) == languages.text)
assert(languages.detect("/folder/a.unknown") == languages.text)
assert(languages.detect("/folder.detect/no-extension") == languages.text)
assert(languages.detect("a.detect") == languages.text)
