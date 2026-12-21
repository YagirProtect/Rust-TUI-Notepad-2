return {
    id = "php",
    name = "PHP",
    extension = "php",
    keywords = "abstract and array as break callable case catch class clone const continue declare default die do echo else elseif empty enddeclare endfor endforeach endif endswitch endwhile enum eval exit extends final finally fn for foreach function global goto if implements include include_once instanceof insteadof interface isset list match namespace new null or print private protected public readonly require require_once return static switch throw trait true false try unset use var while xor yield",
    types = "bool float int iterable mixed never object self parent static string void",
    line_comments = { "//", "#" },
    block_comments = { { "/*", "*/" } },
    quotes = { ['"'] = true, ["'"] = true },
    variables = true,
}
