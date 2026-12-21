return {
    id = "c",
    name = "C",
    extension = "c",
    keywords = "auto break case const continue default do else enum extern for goto if inline register restrict return sizeof static struct switch typedef union volatile while _Alignas _Alignof _Atomic _Generic _Noreturn _Static_assert _Thread_local",
    types = "bool char double float int long short signed unsigned void _Bool _Complex _Imaginary size_t NULL true false",
    line_comments = { "//" },
    block_comments = { { "/*", "*/" } },
    quotes = { ['"'] = true, ["'"] = true },
}
