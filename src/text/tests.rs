use super::word_range;

#[test]
fn words_use_unicode_offsets_and_preserve_identifier_boundaries() {
    assert_eq!(word_range("Привет foo_bar e\u{301}!", 3), 0..6);
    assert_eq!(word_range("Привет foo_bar e\u{301}!", 10), 7..14);
    assert_eq!(word_range("Привет foo_bar e\u{301}!", 16), 15..17);
    assert_eq!(word_range("hello  world", 6), 5..7);
    assert_eq!(word_range("foo.bar", 3), 3..4);
    assert_eq!(word_range("word", 4), 0..4);
    assert_eq!(word_range("", 0), 0..0);
}
