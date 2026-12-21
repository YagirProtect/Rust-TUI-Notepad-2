use crate::core::document::{
    c_document::Document, c_transaction::Transaction, e_edit_action::EEditAction,
};

#[test]
fn search_is_literal_nonoverlapping_and_handles_empty_queries() {
    let document = Document::from_text("a.b [x] a.b aaaaa");
    assert!(document.find_matches("", false).is_empty());
    assert!(document.find_matches("absent", false).is_empty());
    assert_eq!(document.find_matches("a.b", true), vec![0..3, 8..11]);
    assert_eq!(document.find_matches("[x]", true), vec![4..7]);
    assert_eq!(document.find_matches("aa", true), vec![12..14, 14..16]);
    assert_eq!(
        Document::from_text("aaaaab").find_matches("aaab", true),
        vec![2..6]
    );
    assert!(Document::new().find_matches("x", true).is_empty());
}

#[test]
fn search_returns_unicode_character_offsets_and_supports_case_insensitive_text() {
    let document = Document::from_text("🦀 ПрИвЕт привет Éé");
    assert_eq!(document.find_matches("привет", false), vec![2..8, 9..15]);
    assert_eq!(document.find_matches("привет", true), vec![9..15]);
    assert_eq!(document.find_matches("é", false), vec![16..17, 17..18]);
    assert_eq!(document.find_matches("🦀", true), vec![0..1]);
}

#[test]
fn search_can_cross_normalized_line_breaks_and_empty_lines() {
    let document = Document::from_text("ab\r\n\r\ncd\r\nab");
    assert_eq!(document.find_matches("b\n\nc", true), vec![1..5]);
    assert_eq!(document.find_matches("\n", true), vec![2..3, 3..4, 6..7]);
    assert_eq!(document.find_matches("ab", true), vec![0..2, 7..9]);
}

#[test]
fn searching_preserves_version_and_undo_redo_history() {
    let mut document = Document::new();
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: "find me".into(),
        }]))
        .unwrap();
    let version = document.version();
    assert_eq!(document.find_matches("me", true), vec![5..7]);
    assert_eq!(document.version(), version);
    document.transaction_undo().unwrap();
    assert_eq!(document.char_count(), 0);
    let _ = document.find_matches("me", false);
    document.transaction_redo().unwrap();
    assert_eq!(document.text().join("\n"), "find me");
}
