use crate::core::document::c_document::Document;
use crate::core::document::c_document_changed_data::DocumentChangedData;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::e_edit_action::EEditAction;
use crate::core::document::e_edit_action_error::EEditActionError;
use crate::core::view::c_editor_view::{EDirection, EditorView};
use crate::core::view::c_selection::Selection;

fn document_with_text(text: &str) -> Document {
    let mut document = Document::new();
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: text.to_owned(),
        }]))
        .unwrap();
    document
}

#[test]
fn insert_command_inserts_at_character_boundaries_and_updates_cursor() {
    for source in ["", "a🦀\nβ"] {
        for addition in ["X", "\nя🦀\n"] {
            for position in 0..=source.chars().count() {
                let mut document = document_with_text(source);
                let mut view = EditorView::new(document.id());
                view.set_cursor(position, document.char_count()).unwrap();
                let (sender, receiver) = std::sync::mpsc::channel();
                document.subscribe_document_changed(move |change| {
                    sender.send(change.clone()).unwrap();
                });
                let version = document.version();
                let prefix: String = source.chars().take(position).collect();
                let suffix: String = source.chars().skip(position).collect();
                let expected = format!("{prefix}{addition}{suffix}");
                let expected_cursor = position + addition.chars().count();

                let transaction = view.insert_transaction(addition.to_owned());
                assert_eq!(view.selection(), Selection::new(position, position));
                assert_eq!(document.text().join("\n"), source);
                assert!(receiver.try_recv().is_err());

                document.transaction_apply(transaction).unwrap();
                let change = receiver.try_recv().unwrap();
                assert_eq!(change.edits.len(), 1);
                assert_eq!(change.version_before, version);
                assert_eq!(change.version_after, version + 1);
                view.apply_document_change(&change);
                assert!(receiver.try_recv().is_err());
                assert_eq!(document.text().join("\n"), expected);
                assert_eq!(
                    view.selection(),
                    Selection::new(expected_cursor, expected_cursor)
                );

                document.transaction_undo().unwrap();
                view.apply_document_change(&receiver.try_recv().unwrap());
                assert_eq!(document.text().join("\n"), source);
                assert_eq!(view.selection(), Selection::new(position, position));
                document.transaction_redo().unwrap();
                view.apply_document_change(&receiver.try_recv().unwrap());
                assert_eq!(document.text().join("\n"), expected);
                assert_eq!(
                    view.selection(),
                    Selection::new(expected_cursor, expected_cursor)
                );
            }
        }
    }
}

#[test]
fn insert_command_replaces_multiline_selection_in_one_undo_step() {
    let source = "a🦀\nβcd";
    let length = source.chars().count();
    for (anchor, head) in [(1, 5), (5, 1), (0, length), (length, 0)] {
        for replacement in ["Ж\n🦀", ""] {
            let mut document = document_with_text(source);
            let mut view = EditorView::new(document.id());
            view.set_cursor(anchor, length).unwrap();
            view.extend_selection(head, length).unwrap();
            let range = view.selection().range();
            let expected_cursor = range.start + replacement.chars().count();
            let prefix: String = source.chars().take(range.start).collect();
            let suffix: String = source.chars().skip(range.end).collect();
            let expected = format!("{prefix}{replacement}{suffix}");
            let (sender, receiver) = std::sync::mpsc::channel();
            document.subscribe_document_changed(move |change| {
                sender.send(change.clone()).unwrap();
            });

            let transaction = view.insert_transaction(replacement.to_owned());
            assert_eq!(view.selection(), Selection::new(anchor, head));
            document.transaction_apply(transaction).unwrap();
            let change = receiver.try_recv().unwrap();
            assert!(receiver.try_recv().is_err());
            assert_eq!(
                change.edits.len(),
                if replacement.is_empty() { 1 } else { 2 }
            );
            assert!(
                change.edits[0]
                    == EEditAction::Delete {
                        range: range.into()
                    }
            );
            view.apply_document_change(&change);
            assert_eq!(document.text().join("\n"), expected);
            assert_eq!(
                view.selection(),
                Selection::new(expected_cursor, expected_cursor)
            );

            document.transaction_undo().unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            assert_eq!(document.text().join("\n"), source);
            document.transaction_redo().unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            assert_eq!(document.text().join("\n"), expected);
            assert_eq!(
                view.selection(),
                Selection::new(expected_cursor, expected_cursor)
            );
        }
    }
}

#[test]
fn empty_insert_without_selection_preserves_redo_version_and_events() {
    let mut document = document_with_text("abc");
    let mut view = EditorView::new(document.id());
    view.set_cursor(2, document.char_count()).unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    document.subscribe_document_changed(move |change| {
        sender.send(change.clone()).unwrap();
    });
    document
        .transaction_apply(view.insert_transaction("X".to_owned()))
        .unwrap();
    view.apply_document_change(&receiver.try_recv().unwrap());
    document.transaction_undo().unwrap();
    view.apply_document_change(&receiver.try_recv().unwrap());
    let version = document.version();

    document
        .transaction_apply(view.insert_transaction(String::new()))
        .unwrap();
    assert!(receiver.try_recv().is_err());
    assert_eq!(document.version(), version);
    assert_eq!(document.text().join("\n"), "abc");
    assert_eq!(view.selection(), Selection::new(2, 2));

    document.transaction_redo().unwrap();
    view.apply_document_change(&receiver.try_recv().unwrap());
    assert_eq!(document.text().join("\n"), "abXc");
    assert_eq!(view.selection(), Selection::new(3, 3));
}

#[test]
fn deletion_commands_remove_whole_document_and_support_undo_redo() {
    let source = "\nя🦀\n\nβ\n";
    for backspace in [true, false] {
        let length = source.chars().count();
        for (anchor, head) in [(0, length), (length, 0)] {
            let mut document = document_with_text(source);
            let mut view = EditorView::new(document.id());
            view.set_cursor(anchor, length).unwrap();
            view.extend_selection(head, length).unwrap();
            let (sender, receiver) = std::sync::mpsc::channel();
            document.subscribe_document_changed(move |change| {
                sender.send(change.clone()).unwrap();
            });
            let transaction = if backspace {
                view.backspace_transaction()
            } else {
                view.delete_transaction(length)
            };
            document.transaction_apply(transaction).unwrap();
            let change = receiver.try_recv().unwrap();
            assert_eq!(change.edits.len(), 1);
            view.apply_document_change(&change);
            assert_eq!(document.text(), &[String::new()]);
            assert_eq!(view.selection(), Selection::new(0, 0));

            document.transaction_undo().unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            assert_eq!(document.text().join("\n"), source);
            document.transaction_redo().unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            assert_eq!(document.text(), &[String::new()]);
            assert_eq!(view.selection(), Selection::new(0, 0));
        }
    }
}

#[test]
fn deletion_at_boundary_after_undo_preserves_redo() {
    for backspace in [true, false] {
        let mut document = document_with_text("ab");
        let mut view = EditorView::new(document.id());
        view.set_cursor(if backspace { 1 } else { 0 }, 2).unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        document.subscribe_document_changed(move |change| {
            sender.send(change.clone()).unwrap();
        });
        let transaction = if backspace {
            view.backspace_transaction()
        } else {
            view.delete_transaction(2)
        };
        document.transaction_apply(transaction).unwrap();
        view.apply_document_change(&receiver.try_recv().unwrap());
        document.transaction_undo().unwrap();
        view.apply_document_change(&receiver.try_recv().unwrap());
        let version = document.version();

        view.set_cursor(if backspace { 0 } else { 2 }, 2).unwrap();
        let empty = if backspace {
            view.backspace_transaction()
        } else {
            view.delete_transaction(2)
        };
        document.transaction_apply(empty).unwrap();
        assert_eq!(document.version(), version);
        assert!(receiver.try_recv().is_err());

        document.transaction_redo().unwrap();
        view.apply_document_change(&receiver.try_recv().unwrap());
        assert_eq!(document.text().join("\n"), "b");
        let expected_cursor = if backspace { 0 } else { 1 };
        assert_eq!(
            view.selection(),
            Selection::new(expected_cursor, expected_cursor)
        );
    }
}

#[test]
fn deletion_commands_remove_selection_first_then_one_character() {
    for backspace in [true, false] {
        for (anchor, head) in [(2, 5), (5, 2)] {
            let mut document = document_with_text("abcdef");
            let mut view = EditorView::new(document.id());
            view.set_cursor(anchor, 6).unwrap();
            view.extend_selection(head, 6).unwrap();
            let (sender, receiver) = std::sync::mpsc::channel();
            document.subscribe_document_changed(move |change| {
                sender.send(change.clone()).unwrap();
            });

            let transaction = if backspace {
                view.backspace_transaction()
            } else {
                view.delete_transaction(document.char_count())
            };
            assert_eq!(view.selection(), Selection::new(anchor, head));
            document.transaction_apply(transaction).unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            assert!(receiver.try_recv().is_err());
            assert_eq!(document.text().join("\n"), "abf");
            assert_eq!(view.selection(), Selection::new(2, 2));

            let transaction = if backspace {
                view.backspace_transaction()
            } else {
                view.delete_transaction(document.char_count())
            };
            document.transaction_apply(transaction).unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            let (expected, cursor) = if backspace { ("af", 1) } else { ("ab", 2) };
            assert_eq!(document.text().join("\n"), expected);
            assert_eq!(view.selection(), Selection::new(cursor, cursor));

            document.transaction_undo().unwrap();
            assert_eq!(document.text().join("\n"), "abf");
            document.transaction_undo().unwrap();
            assert_eq!(document.text().join("\n"), "abcdef");
        }
    }
}

#[test]
fn deletion_commands_join_lines_and_delete_unicode_characters() {
    for backspace in [true, false] {
        let mut document = document_with_text("я🦀\nβ");
        let mut view = EditorView::new(document.id());
        view.set_cursor(if backspace { 3 } else { 2 }, document.char_count())
            .unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        document.subscribe_document_changed(move |change| {
            sender.send(change.clone()).unwrap();
        });

        for step in 0..2 {
            let transaction = if backspace {
                view.backspace_transaction()
            } else {
                view.delete_transaction(document.char_count())
            };
            document.transaction_apply(transaction).unwrap();
            view.apply_document_change(&receiver.try_recv().unwrap());
            let (expected, cursor) = match (step, backspace) {
                (0, _) => ("я🦀β", 2),
                (_, true) => ("яβ", 1),
                (_, false) => ("я🦀", 2),
            };
            assert_eq!(document.text(), &[expected.to_owned()]);
            assert_eq!(view.selection(), Selection::new(cursor, cursor));
        }
    }
}

#[test]
fn deletion_at_document_boundaries_is_empty_and_does_not_add_history() {
    for text in ["", "abc"] {
        let mut document = document_with_text(text);
        let mut view = EditorView::new(document.id());
        let length = document.char_count();
        let version = document.version();
        let (sender, receiver) = std::sync::mpsc::channel();
        document.subscribe_document_changed(move |change| {
            sender.send(change.clone()).unwrap();
        });

        let backspace = view.backspace_transaction();
        assert_eq!(backspace.clone().into_iter().count(), 0);
        document.transaction_apply(backspace).unwrap();
        view.set_cursor(length, length).unwrap();
        let delete = view.delete_transaction(length);
        assert_eq!(delete.clone().into_iter().count(), 0);
        document.transaction_apply(delete).unwrap();
        assert!(receiver.try_recv().is_err());
        assert_eq!(document.version(), version);
        assert_eq!(document.text().join("\n"), text);

        document.transaction_undo().unwrap();
        assert_eq!(document.text(), &[String::new()]);
    }
}

fn cursor_at(view: &mut EditorView, document: &Document, line: usize, column: usize) {
    let position = document.line_column_to_position(line, column).unwrap();
    view.set_cursor(position, document.char_count()).unwrap();
}

fn assert_cursor(view: &EditorView, document: &Document, line: usize, column: usize) {
    let expected = document.line_column_to_position(line, column).unwrap();
    assert_eq!(view.selection(), Selection::new(expected, expected));
}

#[test]
fn vertical_movement_restores_column_across_short_empty_and_trailing_lines() {
    let document = document_with_text("abcdefghij\nxy\n\nabcdefghij\n");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 8);

    for (line, column) in [(1, 2), (2, 0), (3, 8), (4, 0), (4, 0)] {
        view.move_cursor(EDirection::Down, &document, false)
            .unwrap();
        assert_cursor(&view, &document, line, column);
    }
    for (line, column) in [(3, 8), (2, 0), (1, 2), (0, 8), (0, 8)] {
        view.move_cursor(EDirection::Up, &document, false).unwrap();
        assert_cursor(&view, &document, line, column);
    }
    assert_eq!(document.version(), 1);
}

#[test]
fn vertical_shift_preserves_anchor_and_can_return_to_empty_selection() {
    let document = document_with_text("abcdef\nxy\nabcdef");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 2, 5);
    let anchor = view.selection().anchor();

    for (direction, line, column) in [
        (EDirection::Up, 1, 2),
        (EDirection::Up, 0, 5),
        (EDirection::Up, 0, 5),
        (EDirection::Down, 1, 2),
        (EDirection::Down, 2, 5),
        (EDirection::Down, 2, 5),
    ] {
        view.move_cursor(direction, &document, true).unwrap();
        let head = document.line_column_to_position(line, column).unwrap();
        assert_eq!(view.selection(), Selection::new(anchor, head));
    }
    assert!(view.selection().is_empty());
}

#[test]
fn vertical_movement_without_shift_moves_from_head_and_collapses_selection() {
    let document = document_with_text("abcdef\nxy\nabcdef");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 5);
    let head = document.line_column_to_position(1, 1).unwrap();
    view.extend_selection(head, document.char_count()).unwrap();
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 2, 1);
}

#[test]
fn vertical_movement_counts_characters_in_unicode_and_tabbed_lines() {
    let document = document_with_text("\tя🦀e\u{301}\nβ\n\tя🦀e\u{301}");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 4);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 1, 1);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 2, 4);
    view.move_cursor(EDirection::Up, &document, false).unwrap();
    assert_cursor(&view, &document, 1, 1);
    view.move_cursor(EDirection::Up, &document, false).unwrap();
    assert_cursor(&view, &document, 0, 4);
}

#[test]
fn horizontal_movement_resets_the_preferred_vertical_column() {
    let document = document_with_text("abcdefghij\nxy\nabcdefghij");
    for (horizontal, vertical, line, column) in [
        (EDirection::Left, EDirection::Down, 2, 1),
        (EDirection::Right, EDirection::Up, 1, 0),
    ] {
        let mut view = EditorView::new(document.id());
        cursor_at(&mut view, &document, 0, 8);
        view.move_cursor(EDirection::Down, &document, false)
            .unwrap();
        view.move_cursor(horizontal, &document, false).unwrap();
        view.move_cursor(vertical, &document, false).unwrap();
        assert_cursor(&view, &document, line, column);
    }
}

#[test]
fn explicit_cursor_position_resets_the_preferred_vertical_column() {
    let document = document_with_text("abcdefghij\nxy\nabcdefghij");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 8);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    cursor_at(&mut view, &document, 1, 1);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 2, 1);
}

#[test]
fn explicit_selection_extension_resets_the_preferred_vertical_column() {
    let document = document_with_text("abcdefghij\nxy\nabcdefghij");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 8);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    let anchor = view.selection().anchor();
    let head = document.line_column_to_position(1, 1).unwrap();
    view.extend_selection(head, document.char_count()).unwrap();
    view.move_cursor(EDirection::Down, &document, true).unwrap();
    let expected_head = document.line_column_to_position(2, 1).unwrap();
    assert_eq!(view.selection(), Selection::new(anchor, expected_head));
}

#[test]
fn invalid_position_updates_preserve_the_preferred_column() {
    let document = document_with_text("abcdefghij\nxy\nabcdefghij");
    let length = document.char_count();
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 8);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert!(view.set_cursor(length + 1, length).is_err());
    assert!(view.extend_selection(length + 1, length).is_err());
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 2, 8);
}

#[test]
fn document_change_resets_the_preferred_vertical_column() {
    let mut document = document_with_text("abcdefghij\nxy\nabcdefghij");
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 8);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    document.subscribe_document_changed(move |change| {
        sender.send(change.clone()).unwrap();
    });

    let position = document.line_column_to_position(1, 0).unwrap();
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position,
            text: "Q".to_owned(),
        }]))
        .unwrap();
    view.apply_document_change(&receiver.try_recv().unwrap());
    assert_cursor(&view, &document, 1, 3);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 2, 3);
}

#[test]
fn foreign_document_change_preserves_the_preferred_vertical_column() {
    let document = document_with_text("abcdefghij\nxy\nabcdefghij");
    let other = Document::new();
    let mut view = EditorView::new(document.id());
    cursor_at(&mut view, &document, 0, 8);
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    view.apply_document_change(&DocumentChangedData::new(
        other.id(),
        0,
        1,
        vec![EEditAction::Insert {
            position: 0,
            text: "other".to_owned(),
        }],
    ));
    view.move_cursor(EDirection::Down, &document, false)
        .unwrap();
    assert_cursor(&view, &document, 2, 8);
}

#[test]
fn moving_without_selection_steps_one_character_in_requested_direction() {
    let document = document_with_text("abcde");
    for (position, dir, expected) in [
        (0, EDirection::Right, 1),
        (2, EDirection::Right, 3),
        (4, EDirection::Right, 5),
        (1, EDirection::Left, 0),
        (3, EDirection::Left, 2),
        (5, EDirection::Left, 4),
    ] {
        let mut view = EditorView::new(document.id());
        view.set_cursor(position, 5).unwrap();
        view.move_cursor(dir, &document, false).unwrap();
        assert_eq!(view.selection(), Selection::new(expected, expected));
        assert_eq!(view.document_id(), document.id());
    }
}

#[test]
fn moving_stops_at_document_boundaries() {
    for text in ["", "abcde"] {
        let document = document_with_text(text);
        let length = document.char_count();
        for extend in [false, true] {
            let mut view = EditorView::new(document.id());
            view.move_cursor(EDirection::Left, &document, extend)
                .unwrap();
            assert_eq!(view.selection(), Selection::new(0, 0));
            view.set_cursor(length, length).unwrap();
            view.move_cursor(EDirection::Right, &document, extend)
                .unwrap();
            assert_eq!(view.selection(), Selection::new(length, length));
        }
    }
}

#[test]
fn moving_without_shift_collapses_selection_to_edge_without_extra_step() {
    let document = document_with_text("0123456789");
    for (anchor, head) in [(2, 7), (7, 2)] {
        for (dir, expected) in [(EDirection::Left, 2), (EDirection::Right, 7)] {
            let mut view = EditorView::new(document.id());
            view.set_cursor(anchor, 10).unwrap();
            view.extend_selection(head, 10).unwrap();
            view.move_cursor(dir, &document, false).unwrap();
            assert_eq!(view.selection(), Selection::new(expected, expected));
        }
    }
}

#[test]
fn shift_movement_extends_shrinks_and_crosses_anchor() {
    let document = document_with_text("01234567");
    let mut view = EditorView::new(document.id());
    view.set_cursor(3, 8).unwrap();

    for (dir, head) in [(1, 4), (1, 5), (-1, 4), (-1, 3), (-1, 2), (1, 3), (1, 4)] {
        let direction = if dir == 1 {
            EDirection::Right
        } else {
            EDirection::Left
        };
        view.move_cursor(direction, &document, true).unwrap();
        assert_eq!(view.selection(), Selection::new(3, head));
    }

    // Releasing Shift collapses the selection; the next step moves normally.
    view.move_cursor(EDirection::Left, &document, false)
        .unwrap();
    assert_eq!(view.selection(), Selection::new(3, 3));
    view.move_cursor(EDirection::Left, &document, false)
        .unwrap();
    assert_eq!(view.selection(), Selection::new(2, 2));
}

#[test]
fn shift_at_document_boundary_preserves_existing_selection() {
    let document = document_with_text("01234567");
    for (head, dir) in [(0, EDirection::Left), (8, EDirection::Right)] {
        let mut view = EditorView::new(document.id());
        view.set_cursor(3, 8).unwrap();
        view.extend_selection(head, 8).unwrap();
        view.move_cursor(dir, &document, true).unwrap();
        assert_eq!(view.selection(), Selection::new(3, head));
    }
}

#[test]
fn vertical_movement_in_empty_document_does_nothing() {
    let document = Document::new();
    let mut view = EditorView::new(document.id());
    for extend in [false, true] {
        for direction in [EDirection::Up, EDirection::Down] {
            view.move_cursor(direction, &document, extend).unwrap();
            assert_eq!(view.selection(), Selection::new(0, 0));
        }
    }
}

#[test]
fn movement_crosses_unicode_characters_and_empty_lines_in_document_coordinates() {
    let mut document = Document::new();
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: "я🦀\n\nZ".to_owned(),
        }]))
        .unwrap();
    let mut view = EditorView::new(document.id());

    for (position, coordinates) in [
        (1, (0, 1)),
        (2, (0, 2)),
        (3, (1, 0)),
        (4, (2, 0)),
        (5, (2, 1)),
    ] {
        view.move_cursor(EDirection::Right, &document, false)
            .unwrap();
        assert_eq!(view.selection(), Selection::new(position, position));
        assert_eq!(document.position_to_line_column(position), Ok(coordinates));
    }
    for (position, coordinates) in [
        (4, (2, 0)),
        (3, (1, 0)),
        (2, (0, 2)),
        (1, (0, 1)),
        (0, (0, 0)),
    ] {
        view.move_cursor(EDirection::Left, &document, false)
            .unwrap();
        assert_eq!(view.selection(), Selection::new(position, position));
        assert_eq!(document.position_to_line_column(position), Ok(coordinates));
    }
    assert_eq!(document.version(), 1);
    assert_eq!(document.text().join("\n"), "я🦀\n\nZ");
}

#[test]
fn insertion_moves_cursor_at_or_after_insertion_by_character_count() {
    let change = DocumentChangedData::new(
        42,
        0,
        1,
        vec![EEditAction::Insert {
            position: 3,
            text: "я\n🦀".to_owned(),
        }],
    );
    for (position, expected) in [(0, 0), (2, 2), (3, 6), (5, 8), (8, 11)] {
        let mut view = EditorView::new(42);
        view.set_cursor(position, 8).unwrap();
        view.apply_document_change(&change);
        assert_eq!(view.selection(), Selection::new(expected, expected));
    }
}

#[test]
fn insertion_updates_both_selection_endpoints_in_either_direction() {
    for (position, expected_anchor, expected_head) in
        [(1, 5, 9), (2, 5, 9), (4, 2, 9), (6, 2, 9), (7, 2, 6)]
    {
        let change = DocumentChangedData::new(
            42,
            0,
            1,
            vec![EEditAction::Insert {
                position,
                text: "XYZ".to_owned(),
            }],
        );
        for (anchor, head, expected) in [
            (2, 6, Selection::new(expected_anchor, expected_head)),
            (6, 2, Selection::new(expected_head, expected_anchor)),
        ] {
            let mut view = EditorView::new(42);
            view.set_cursor(anchor, 8).unwrap();
            view.extend_selection(head, 8).unwrap();
            view.apply_document_change(&change);
            assert_eq!(view.selection(), expected);
        }
    }
}

#[test]
fn deletion_clamps_cursor_inside_deleted_range_and_shifts_after_it() {
    let change = DocumentChangedData::new(
        42,
        0,
        1,
        vec![EEditAction::Delete {
            range: (2..6).into(),
        }],
    );
    for (position, expected) in [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 2),
        (5, 2),
        (6, 2),
        (7, 3),
        (8, 4),
    ] {
        let mut view = EditorView::new(42);
        view.set_cursor(position, 8).unwrap();
        view.apply_document_change(&change);
        assert_eq!(view.selection(), Selection::new(expected, expected));
    }
}

#[test]
fn deletion_shrinks_or_collapses_selection_without_changing_direction() {
    let change = DocumentChangedData::new(
        42,
        0,
        1,
        vec![EEditAction::Delete {
            range: (2..6).into(),
        }],
    );
    for (anchor, head, expected) in [
        (1, 7, Selection::new(1, 3)),
        (7, 1, Selection::new(3, 1)),
        (3, 5, Selection::new(2, 2)),
        (6, 2, Selection::new(2, 2)),
        (7, 3, Selection::new(3, 2)),
        (0, 1, Selection::new(0, 1)),
        (8, 7, Selection::new(4, 3)),
    ] {
        let mut view = EditorView::new(42);
        view.set_cursor(anchor, 8).unwrap();
        view.extend_selection(head, 8).unwrap();
        view.apply_document_change(&change);
        assert_eq!(view.selection(), expected);
    }
}

#[test]
fn empty_changes_preserve_cursor_and_selection() {
    for (anchor, head) in [(4, 4), (2, 6), (6, 2)] {
        let mut view = EditorView::new(42);
        view.set_cursor(anchor, 8).unwrap();
        view.extend_selection(head, 8).unwrap();
        for edits in [
            vec![],
            vec![
                EEditAction::Insert {
                    position: 0,
                    text: String::new(),
                },
                EEditAction::Delete {
                    range: (3..3).into(),
                },
            ],
        ] {
            view.apply_document_change(&DocumentChangedData::new(42, 0, 0, edits));
            assert_eq!(view.selection(), Selection::new(anchor, head));
        }
    }
}

#[test]
fn changes_of_another_document_are_ignored() {
    let mut view = EditorView::new(42);
    view.set_cursor(6, 8).unwrap();
    view.extend_selection(2, 8).unwrap();
    view.apply_document_change(&DocumentChangedData::new(
        99,
        0,
        1,
        vec![
            EEditAction::Delete {
                range: (0..8).into(),
            },
            EEditAction::Insert {
                position: 0,
                text: "other".to_owned(),
            },
        ],
    ));
    assert_eq!(view.document_id(), 42);
    assert_eq!(view.selection(), Selection::new(6, 2));
}

#[test]
fn grouped_edits_transform_positions_using_each_preceding_result() {
    let change = DocumentChangedData::new(
        42,
        0,
        1,
        vec![
            EEditAction::Insert {
                position: 1,
                text: "🦀\n".to_owned(),
            },
            EEditAction::Delete {
                range: (3..7).into(),
            },
            EEditAction::Insert {
                position: 6,
                text: "я".to_owned(),
            },
        ],
    );
    for (anchor, head, expected) in [(2, 8, Selection::new(3, 7)), (8, 2, Selection::new(7, 3))] {
        let mut view = EditorView::new(42);
        view.set_cursor(anchor, 10).unwrap();
        view.extend_selection(head, 10).unwrap();
        view.apply_document_change(&change);
        assert_eq!(view.selection(), expected);
    }
}

#[test]
fn queued_document_events_update_views_after_apply_undo_and_redo() {
    let mut document = Document::new();
    document
        .transaction_apply(Transaction::new(&[EEditAction::Insert {
            position: 0,
            text: "аб\nвг".to_owned(),
        }]))
        .unwrap();
    let id = document.id();
    let (sender, receiver) = std::sync::mpsc::channel();
    document.subscribe_document_changed(move |change| {
        sender.send(change.clone()).unwrap();
    });
    let mut selected = EditorView::new(id);
    selected.extend_selection(5, 5).unwrap();
    let mut cursor = EditorView::new(id);
    cursor.set_cursor(4, 5).unwrap();

    document
        .transaction_apply(Transaction::new(&[
            EEditAction::Delete {
                range: (1..3).into(),
            },
            EEditAction::Insert {
                position: 1,
                text: "🦀\nXYZ".to_owned(),
            },
        ]))
        .unwrap();
    // Until the queue is processed, views retain their previous positions.
    assert_eq!(selected.selection(), Selection::new(0, 5));
    assert_eq!(cursor.selection(), Selection::new(4, 4));

    for stage in 0..3 {
        if stage == 1 {
            document.transaction_undo().unwrap();
        } else if stage == 2 {
            document.transaction_redo().unwrap();
        }
        let change = receiver.try_recv().unwrap();
        assert_eq!(change.version_after, document.version());
        selected.apply_document_change(&change);
        cursor.apply_document_change(&change);
        assert!(receiver.try_recv().is_err());

        let (end, cursor_position) = if stage == 1 { (5, 4) } else { (8, 7) };
        assert_eq!(selected.selection(), Selection::new(0, end));
        assert_eq!(
            cursor.selection(),
            Selection::new(cursor_position, cursor_position)
        );
    }

    assert!(
        document
            .transaction_apply(Transaction::new(&[
                EEditAction::Delete {
                    range: (0..8).into()
                },
                EEditAction::Insert {
                    position: 1,
                    text: "invalid".to_owned()
                },
            ]))
            .is_err()
    );
    assert!(receiver.try_recv().is_err());
    assert_eq!(selected.selection(), Selection::new(0, 8));
    assert_eq!(cursor.selection(), Selection::new(7, 7));
}

#[test]
fn new_view_has_document_id_and_cursor_at_start() {
    let view = EditorView::new(42);
    assert_eq!(view.document_id(), 42);
    assert_eq!(view.selection(), Selection::new(0, 0));
}

#[test]
fn setting_cursor_accepts_boundaries_and_collapses_selection() {
    let mut view = EditorView::new(42);

    for position in [0, 10, 4] {
        view.set_cursor(2, 10).unwrap();
        view.extend_selection(7, 10).unwrap();
        view.set_cursor(position, 10).unwrap();
        assert_eq!(view.selection(), Selection::new(position, position));
        assert_eq!(view.document_id(), 42);
    }
}

#[test]
fn extending_selection_preserves_anchor_and_accepts_document_end() {
    let mut view = EditorView::new(42);
    view.set_cursor(4, 10).unwrap();

    for head in [10, 0, 4, 7] {
        view.extend_selection(head, 10).unwrap();
        assert_eq!(view.selection(), Selection::new(4, head));
        assert_eq!(view.document_id(), 42);
    }
}

#[test]
fn invalid_positions_return_exact_errors_and_preserve_selection() {
    for (anchor, head) in [(2, 7), (7, 2), (4, 4)] {
        let mut view = EditorView::new(42);
        view.set_cursor(anchor, 10).unwrap();
        view.extend_selection(head, 10).unwrap();
        let original = view.selection();

        for position in [11, usize::MAX] {
            let expected = EEditActionError::PositionOutOfBounds {
                position,
                document_length: 10,
            };
            assert_eq!(view.set_cursor(position, 10), Err(expected));
            assert_eq!(view.selection(), original);
            assert_eq!(view.extend_selection(position, 10), Err(expected));
            assert_eq!(view.selection(), original);
            assert_eq!(view.document_id(), 42);
        }
    }
}

#[test]
fn empty_document_accepts_only_position_zero() {
    let mut view = EditorView::new(42);
    view.set_cursor(0, 0).unwrap();
    view.extend_selection(0, 0).unwrap();
    assert_eq!(view.selection(), Selection::new(0, 0));

    let expected = EEditActionError::PositionOutOfBounds {
        position: 1,
        document_length: 0,
    };
    assert_eq!(view.set_cursor(1, 0), Err(expected));
    assert_eq!(view.extend_selection(1, 0), Err(expected));
    assert_eq!(view.selection(), Selection::new(0, 0));
}

#[test]
fn views_of_the_same_document_have_independent_selections() {
    let mut first = EditorView::new(42);
    let mut second = EditorView::new(42);
    first.set_cursor(2, 10).unwrap();
    first.extend_selection(8, 10).unwrap();
    assert_eq!(second.selection(), Selection::new(0, 0));

    second.set_cursor(10, 10).unwrap();
    second.extend_selection(3, 10).unwrap();
    assert_eq!(first.selection(), Selection::new(2, 8));
    assert_eq!(second.selection(), Selection::new(10, 3));
    assert_eq!(first.document_id(), second.document_id());
}
