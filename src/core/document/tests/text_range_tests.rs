use crate::core::document::{
    c_document::Document, c_transaction::Transaction, e_edit_action::EEditAction,
};

#[test]
fn text_ranges_use_character_positions_and_preserve_selected_newlines() {
    let mut document = Document::new();
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: "а🦀\n\n界\n".to_owned(),
        }]))
        .unwrap();
    for (range, expected) in [
        (0..6, "а🦀\n\n界\n"),
        (1..5, "🦀\n\n界"),
        (2..4, "\n\n"),
        (4..5, "界"),
        (6..6, ""),
        (0..0, ""),
    ] {
        assert_eq!(document.text_in_range(range).unwrap(), expected);
    }
    let reversed = std::ops::Range { start: 5, end: 2 };
    assert!(document.text_in_range(reversed).is_err());
    assert!(document.text_in_range(0..7).is_err());
    assert!(document.text_in_range(7..7).is_err());
    assert_eq!(Document::new().text_in_range(0..0).unwrap(), "");
}
