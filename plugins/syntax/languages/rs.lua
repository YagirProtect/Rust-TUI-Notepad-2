return {
    id = "rs",
    name = "Rust",
    extension = "rs",
    keywords = "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type union unsafe use where while yield",
    types = "bool char str String usize isize u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 f32 f64 Option Result Some None Ok Err Vec Box",
    line_comments = { "//" },
    block_comments = { { "/*", "*/" } },
    quotes = { ['"'] = true, ["'"] = true },
    rust_raw = true,
    char_literals = true,
}
