use super::standard_layouts::shortcut_char;

#[test]
fn standard_russian_and_ukrainian_positions_match_the_full_latin_keyboard() {
    for (source, expected) in [
        (
            "йцукенгшщзфывапролджэячсмитьбю",
            "qwertyuiopasdfghjkl;'zxcvbnm,.",
        ),
        (
            "йцукенгшщзфівапролджєячсмитьбю",
            "qwertyuiopasdfghjkl;'zxcvbnm,.",
        ),
        ("хъёїґ", "[]`]\\"),
    ] {
        assert_eq!(source.chars().count(), expected.chars().count());
        let mapped: String = source
            .chars()
            .map(|ch| shortcut_char(ch).unwrap())
            .collect();
        assert_eq!(mapped, expected);
    }
    for ch in ['a', 'é', '界', '🦀'] {
        assert_eq!(shortcut_char(ch), None);
    }
}
