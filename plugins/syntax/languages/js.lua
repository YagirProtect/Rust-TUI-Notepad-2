return {
    id = "js",
    name = "JavaScript",
    extension = "js",
    keywords = "async await break case catch class const continue debugger default delete do else export extends false finally for from function get if import in instanceof let new null of return set static super switch this throw true try typeof undefined var void while with yield",
    types = "Array Boolean Date Error JSON Map Math Number Object Promise RegExp Set String Symbol console",
    line_comments = { "//" },
    block_comments = { { "/*", "*/" } },
    quotes = { ['"'] = true, ["'"] = true, ["`"] = true },
    multiline_quotes = { ["`"] = true },
}
