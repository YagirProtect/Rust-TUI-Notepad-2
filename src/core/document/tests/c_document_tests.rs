use crate::core::document::c_document::Document;
use crate::core::document::c_document_changed_data::DocumentChangedData;
use crate::core::document::c_transaction::Transaction;
use crate::core::document::c_transaction_error::TransactionError;
use crate::core::document::e_edit_action::EEditAction;
use crate::core::document::e_edit_action_error::EEditActionError;
use std::cell::RefCell;
use std::rc::Rc;

fn record_changes(document: &mut Document) -> Rc<RefCell<Vec<DocumentChangedData>>> {
    let changes = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&changes);
    document.subscribe_document_changed(move |change| {
        captured.borrow_mut().push(DocumentChangedData::new(
            change.doc_id,
            change.version_before,
            change.version_after,
            change.edits.clone(),
        ));
    });
    changes
}

#[test]
fn change_events_contain_executed_edits_and_undo_order() {
    let mut document = Document::new();
    let changes = record_changes(&mut document);
    insert(&mut document, 0, "аб\nвг");

    let edits = [
        EEditAction::Delete {
            range: (1..3).into(),
        },
        EEditAction::Insert {
            position: 1,
            text: "🦀\n".to_owned(),
        },
    ];
    document
        .transaction_apply(Transaction::new(&[
            EEditAction::Insert {
                position: 0,
                text: String::new(),
            },
            edits[0].clone(),
            EEditAction::Delete {
                range: (0..0).into(),
            },
            edits[1].clone(),
        ]))
        .unwrap();
    assert_text(&document, "а🦀\nвг");
    assert_eq!(changes.borrow().len(), 2);

    document.transaction_undo().unwrap();
    assert_text(&document, "аб\nвг");
    assert_eq!(document.version(), 3);

    let changes = changes.borrow();
    assert_eq!(changes.len(), 3);
    for (index, change) in changes.iter().enumerate() {
        assert_eq!(change.doc_id, changes[0].doc_id);
        assert_eq!(change.version_before, index as u64);
        assert_eq!(change.version_after, index as u64 + 1);
    }
    assert!(
        changes[0].edits
            == vec![EEditAction::Insert {
                position: 0,
                text: "аб\nвг".to_owned(),
            }]
    );
    assert!(changes[1].edits == edits);
    assert!(
        changes[2].edits
            == vec![
                EEditAction::Delete {
                    range: (1..3).into()
                },
                EEditAction::Insert {
                    position: 1,
                    text: "б\n".to_owned()
                },
            ]
    );
}

#[test]
fn failed_transactions_and_rollback_do_not_fire_events() {
    let mut document = Document::new();
    insert(&mut document, 0, "аб\nвг");
    let changes = record_changes(&mut document);
    let actions = [
        EEditAction::Delete {
            range: (1..3).into(),
        },
        EEditAction::Insert {
            position: 1,
            text: "🦀\n".to_owned(),
        },
    ];

    for prefix_length in 0..=actions.len() {
        let mut edits = actions[..prefix_length].to_vec();
        edits.push(EEditAction::Insert {
            position: usize::MAX,
            text: "X".to_owned(),
        });
        assert!(
            document
                .transaction_apply(Transaction::new(&edits))
                .is_err()
        );
        assert!(changes.borrow().is_empty());
        assert_text(&document, "аб\nвг");
        assert_eq!(document.version(), 1);
    }

    document.transaction_undo().unwrap();
    assert_eq!(changes.borrow().len(), 1);
    assert_eq!(changes.borrow()[0].version_before, 1);
    assert_eq!(changes.borrow()[0].version_after, 2);
    assert_text(&document, "");
}

#[test]
fn empty_operations_do_not_fire_events() {
    let mut document = Document::new();
    let changes = record_changes(&mut document);
    document.transaction_undo().unwrap();
    document.transaction_apply(Transaction::new(&[])).unwrap();
    insert(&mut document, 0, "");
    delete(&mut document, 0, 0);
    assert!(changes.borrow().is_empty());

    insert(&mut document, 0, "abc");
    insert(&mut document, 1, "");
    delete(&mut document, 2, 2);
    assert_eq!(changes.borrow().len(), 1);
    document.transaction_undo().unwrap();
    document.transaction_undo().unwrap();
    assert_eq!(changes.borrow().len(), 2);
}

#[test]
fn unsubscribing_stops_only_the_selected_document_handler() {
    let mut document = Document::new();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let first_calls = Rc::clone(&calls);
    let first = document.subscribe_document_changed(move |change| {
        first_calls.borrow_mut().push((1, change.version_after));
    });
    let second_calls = Rc::clone(&calls);
    let second = document.subscribe_document_changed(move |change| {
        second_calls.borrow_mut().push((2, change.version_after));
    });

    insert(&mut document, 0, "abc");
    assert_eq!(*calls.borrow(), vec![(1, 1), (2, 1)]);
    document.unsubscribe_document_changed(first);
    document.unsubscribe_document_changed(first);
    document.transaction_undo().unwrap();
    assert_eq!(*calls.borrow(), vec![(1, 1), (2, 1), (2, 2)]);
    document.unsubscribe_document_changed(second);
    insert(&mut document, 0, "X");
    assert_eq!(calls.borrow().len(), 3);
    assert_text(&document, "X");
}

#[test]
fn documents_have_independent_event_subscriptions_and_ids() {
    let mut first = Document::new();
    let mut second = Document::new();
    let first_changes = record_changes(&mut first);
    let second_changes = record_changes(&mut second);

    insert(&mut first, 0, "first");
    assert_eq!(first_changes.borrow().len(), 1);
    assert!(second_changes.borrow().is_empty());
    insert(&mut second, 0, "second");
    assert_eq!(first_changes.borrow().len(), 1);
    assert_eq!(second_changes.borrow().len(), 1);
    assert_ne!(
        first_changes.borrow()[0].doc_id,
        second_changes.borrow()[0].doc_id
    );
}

fn apply(document: &mut Document, action: EEditAction) -> Result<(), EEditActionError> {
    document
        .transaction_apply(Transaction::new(&[action]))
        .map_err(|error| error.cause)
}

fn insert(document: &mut Document, position: usize, text: &str) {
    apply(
        document,
        EEditAction::Insert {
            position,
            text: text.to_owned(),
        },
    )
    .unwrap();
}

fn delete(document: &mut Document, start: usize, end: usize) {
    apply(
        document,
        EEditAction::Delete {
            range: (start..end).into(),
        },
    )
    .unwrap();
}

fn assert_text(document: &Document, expected: &str) {
    let lines: Vec<String> = expected.split('\n').map(str::to_owned).collect();
    assert_eq!(document.text(), lines.as_slice());
}

fn assert_coordinates(document: &Document, expected: &[(usize, usize)]) {
    assert_eq!(document.char_count(), expected.len() - 1);
    for (position, &(line, column)) in expected.iter().enumerate() {
        assert_eq!(
            document.position_to_line_column(position),
            Ok((line, column))
        );
        assert_eq!(document.line_column_to_position(line, column), Ok(position));
    }
}

#[test]
fn coordinates_distinguish_line_end_from_next_line_start() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc\nde");
    assert_coordinates(
        &document,
        &[(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2)],
    );
}

#[test]
fn coordinates_count_unicode_scalars_instead_of_bytes_or_screen_cells() {
    let mut document = Document::new();
    insert(&mut document, 0, "\tя🦀\ne\u{301}\n");
    assert_coordinates(
        &document,
        &[
            (0, 0),
            (0, 1),
            (0, 2),
            (0, 3),
            (1, 0),
            (1, 1),
            (1, 2),
            (2, 0),
        ],
    );
}

#[test]
fn coordinates_support_empty_document_and_consecutive_empty_lines() {
    let mut document = Document::new();
    assert_coordinates(&document, &[(0, 0)]);

    insert(&mut document, 0, "\n\nx\n");
    assert_coordinates(&document, &[(0, 0), (1, 0), (2, 0), (2, 1), (3, 0)]);
}

#[test]
fn coordinate_conversions_round_trip_all_valid_positions_and_columns() {
    for source in ["", "abc", "\n", "\n\n", "\na\n\nb\n", "я🦀\ne\u{301}\n\t"] {
        let mut document = Document::new();
        insert(&mut document, 0, source);
        assert_eq!(document.char_count(), source.chars().count());

        for position in 0..=source.chars().count() {
            let (line, column) = document.position_to_line_column(position).unwrap();
            assert_eq!(document.line_column_to_position(line, column), Ok(position));
        }

        let mut expected_position = 0;
        for (line, text) in source.split('\n').enumerate() {
            for column in 0..=text.chars().count() {
                assert_eq!(
                    document.line_column_to_position(line, column),
                    Ok(expected_position)
                );
                assert_eq!(
                    document.position_to_line_column(expected_position),
                    Ok((line, column))
                );
                expected_position += 1;
            }
        }
    }
}

#[test]
fn positions_outside_document_return_exact_error() {
    for source in ["", "\nя🦀\n"] {
        let mut document = Document::new();
        insert(&mut document, 0, source);
        let length = source.chars().count();
        for position in [length + 1, usize::MAX] {
            assert_eq!(
                document.position_to_line_column(position),
                Err(EEditActionError::PositionOutOfBounds {
                    position,
                    document_length: length,
                }),
            );
        }
    }
}

#[test]
fn missing_lines_return_line_error_before_checking_column() {
    let mut document = Document::new();
    insert(&mut document, 0, "\nя🦀\n");
    for line in [3, usize::MAX] {
        for column in [0, usize::MAX] {
            assert_eq!(
                document.line_column_to_position(line, column),
                Err(EEditActionError::LineOutOfBounds {
                    line,
                    line_count: 3
                }),
            );
        }
    }
}

#[test]
fn invalid_columns_report_the_selected_lines_character_length() {
    let mut document = Document::new();
    insert(&mut document, 0, "\nя🦀\n");
    for (line, column, line_length) in [(0, 1, 0), (1, 3, 2), (2, 1, 0), (1, usize::MAX, 2)] {
        assert_eq!(
            document.line_column_to_position(line, column),
            Err(EEditActionError::ColumnOutOfBounds {
                line,
                column,
                line_length
            }),
        );
    }
}

#[test]
fn coordinates_follow_insert_delete_undo_and_redo() {
    let mut document = Document::new();
    insert(&mut document, 0, "ab\ncd");
    insert(&mut document, 2, "\n🦀");
    let after_insert = [
        (0, 0),
        (0, 1),
        (0, 2),
        (1, 0),
        (1, 1),
        (2, 0),
        (2, 1),
        (2, 2),
    ];
    assert_coordinates(&document, &after_insert);

    delete(&mut document, 0, 3);
    let after_delete = [(0, 0), (0, 1), (1, 0), (1, 1), (1, 2)];
    assert_coordinates(&document, &after_delete);
    document.transaction_undo().unwrap();
    assert_coordinates(&document, &after_insert);
    document.transaction_redo().unwrap();
    assert_coordinates(&document, &after_delete);
}

#[test]
fn redo_without_undone_transactions_preserves_state_and_events() {
    let mut document = Document::new();
    let changes = record_changes(&mut document);
    document.transaction_redo().unwrap();
    assert_text(&document, "");
    assert_eq!(document.version(), 0);
    assert!(changes.borrow().is_empty());

    insert(&mut document, 0, "abc");
    document.transaction_redo().unwrap();
    assert_text(&document, "abc");
    assert_eq!(document.version(), 1);
    assert_eq!(changes.borrow().len(), 1);
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn redo_replays_group_in_order_and_emits_one_event_per_cycle() {
    let mut document = Document::new();
    insert(&mut document, 0, "аб\nвг");
    let changes = record_changes(&mut document);
    let edits = [
        EEditAction::Delete {
            range: (1..3).into(),
        },
        EEditAction::Insert {
            position: 1,
            text: "🦀\n".to_owned(),
        },
    ];
    document
        .transaction_apply(Transaction::new(&edits))
        .unwrap();

    for cycle in 0..3 {
        document.transaction_undo().unwrap();
        assert_text(&document, "аб\nвг");
        document.transaction_redo().unwrap();
        assert_text(&document, "а🦀\nвг");
        assert_eq!(document.version(), 4 + cycle * 2);
        let changes = changes.borrow();
        assert_eq!(changes.len(), 3 + cycle as usize * 2);
        let event = changes.last().unwrap();
        assert_eq!(event.doc_id, document.id());
        assert_eq!(event.version_before, document.version() - 1);
        assert_eq!(event.version_after, document.version());
        assert!(event.edits == edits);
    }

    document.transaction_undo().unwrap();
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn multiple_redos_preserve_remaining_stack_and_rebuild_undo_history() {
    let mut document = Document::new();
    insert(&mut document, 0, "аб\n");
    insert(&mut document, 3, "🦀");
    delete(&mut document, 1, 3);
    assert_text(&document, "а🦀");

    for expected in ["аб\n🦀", "аб\n", ""] {
        document.transaction_undo().unwrap();
        assert_text(&document, expected);
    }
    for expected in ["аб\n", "аб\n🦀", "а🦀"] {
        document.transaction_redo().unwrap();
        assert_text(&document, expected);
    }
    let version = document.version();
    document.transaction_redo().unwrap();
    assert_eq!(document.version(), version);
    for expected in ["аб\n🦀", "аб\n", ""] {
        document.transaction_undo().unwrap();
        assert_text(&document, expected);
    }
}

#[test]
fn new_edit_discards_all_remaining_redo_transactions() {
    let mut document = Document::new();
    insert(&mut document, 0, "a");
    insert(&mut document, 1, "b");
    insert(&mut document, 2, "c");
    document.transaction_undo().unwrap();
    document.transaction_undo().unwrap();
    let changes = record_changes(&mut document);

    insert(&mut document, 1, "X");
    let version = document.version();
    document.transaction_redo().unwrap();
    assert_text(&document, "aX");
    assert_eq!(document.version(), version);
    assert_eq!(changes.borrow().len(), 1);
    document.transaction_undo().unwrap();
    assert_text(&document, "a");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn empty_transactions_preserve_all_redo_entries() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc");
    insert(&mut document, 3, "\n🦀");
    document.transaction_undo().unwrap();
    document.transaction_undo().unwrap();
    let changes = record_changes(&mut document);
    let version = document.version();

    document.transaction_apply(Transaction::new(&[])).unwrap();
    insert(&mut document, 0, "");
    delete(&mut document, 0, 0);
    assert_eq!(document.version(), version);
    assert!(changes.borrow().is_empty());
    document.transaction_redo().unwrap();
    assert_text(&document, "abc");
    document.transaction_redo().unwrap();
    assert_text(&document, "abc\n🦀");
    assert_eq!(changes.borrow().len(), 2);
}

#[test]
fn failed_transactions_and_rollback_preserve_redo_entries() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc");
    insert(&mut document, 3, "\n🦀");
    document.transaction_undo().unwrap();
    document.transaction_undo().unwrap();
    let changes = record_changes(&mut document);
    let version = document.version();

    for successful_prefix in 0..=2 {
        let actions = [
            EEditAction::Insert {
                position: 0,
                text: "X\n".to_owned(),
            },
            EEditAction::Delete {
                range: (0..1).into(),
            },
        ];
        let mut edits = actions[..successful_prefix].to_vec();
        edits.push(EEditAction::Insert {
            position: usize::MAX,
            text: "invalid".to_owned(),
        });
        assert!(
            document
                .transaction_apply(Transaction::new(&edits))
                .is_err()
        );
        assert_text(&document, "");
        assert_eq!(document.version(), version);
        assert!(changes.borrow().is_empty());
    }

    document.transaction_redo().unwrap();
    assert_text(&document, "abc");
    document.transaction_redo().unwrap();
    assert_text(&document, "abc\n🦀");
    document.transaction_undo().unwrap();
    assert_text(&document, "abc");
}

#[test]
fn version_increases_once_per_transaction_and_successful_undo() {
    let mut document = Document::new();
    assert_eq!(document.version(), 0);

    document
        .transaction_apply(Transaction::new(&[
            EEditAction::Insert {
                position: 0,
                text: "аб\n".to_owned(),
            },
            EEditAction::Insert {
                position: 3,
                text: "🦀".to_owned(),
            },
        ]))
        .unwrap();
    assert_eq!(document.version(), 1);
    assert_text(&document, "аб\n🦀");

    delete(&mut document, 0, 1);
    assert_eq!(document.version(), 2);
    document.transaction_undo().unwrap();
    assert_eq!(document.version(), 3);
    document.transaction_undo().unwrap();
    assert_eq!(document.version(), 4);
    assert_text(&document, "");
    document.transaction_undo().unwrap();
    assert_eq!(document.version(), 4);
}

#[test]
fn empty_operations_and_empty_undo_preserve_version() {
    let mut document = Document::new();
    document.transaction_undo().unwrap();
    assert_eq!(document.version(), 0);

    for expected_version in [0, 1] {
        if expected_version == 1 {
            insert(&mut document, 0, "abc");
        }
        document.transaction_apply(Transaction::new(&[])).unwrap();
        document
            .transaction_apply(Transaction::new(&[
                EEditAction::Insert {
                    position: 0,
                    text: String::new(),
                },
                EEditAction::Delete {
                    range: (0..0).into(),
                },
            ]))
            .unwrap();
        assert_eq!(document.version(), expected_version);
    }
}

#[test]
fn failed_transactions_preserve_version_including_after_rollback() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc");

    for successful_prefix in 0..=2 {
        let actions = [
            EEditAction::Delete {
                range: (0..3).into(),
            },
            EEditAction::Insert {
                position: 0,
                text: "🦀\n".to_owned(),
            },
        ];
        let mut transaction_actions = actions[..successful_prefix].to_vec();
        transaction_actions.push(EEditAction::Insert {
            position: usize::MAX,
            text: "X".to_owned(),
        });
        assert!(
            document
                .transaction_apply(Transaction::new(&transaction_actions))
                .is_err()
        );
        assert_eq!(document.version(), 1);
        assert_text(&document, "abc");
    }

    document.transaction_undo().unwrap();
    assert_eq!(document.version(), 2);
    assert_text(&document, "");
}

#[test]
fn transaction_uses_updated_positions_and_is_undone_as_one_group() {
    let mut document = Document::new();
    insert(&mut document, 0, "аб\nвг");
    let transaction = Transaction::new(&[
        EEditAction::Delete {
            range: (1..3).into(),
        },
        EEditAction::Insert {
            position: 1,
            text: "🦀\n".to_owned(),
        },
        EEditAction::Insert {
            position: 0,
            text: String::new(),
        },
        EEditAction::Delete {
            range: (0..0).into(),
        },
    ]);

    document.transaction_apply(transaction).unwrap();
    assert_text(&document, "а🦀\nвг");
    document.transaction_undo().unwrap();
    assert_text(&document, "аб\nвг");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn failure_at_each_step_rolls_back_only_the_current_transaction() {
    let actions = [
        EEditAction::Delete {
            range: (1..3).into(),
        },
        EEditAction::Insert {
            position: 1,
            text: "🦀\n".to_owned(),
        },
        EEditAction::Insert {
            position: 0,
            text: String::new(),
        },
        EEditAction::Delete {
            range: (0..0).into(),
        },
    ];
    let lengths_after_prefix = [5, 3, 5, 5, 5];

    for failed_index in 0..=actions.len() {
        let mut document = Document::new();
        insert(&mut document, 0, "аб\nвг");
        let mut transaction_actions = actions[..failed_index].to_vec();
        transaction_actions.push(EEditAction::Delete {
            range: (0..usize::MAX).into(),
        });

        assert_eq!(
            document.transaction_apply(Transaction::new(&transaction_actions)),
            Err(TransactionError {
                action_index: failed_index,
                cause: EEditActionError::PositionOutOfBounds {
                    position: usize::MAX,
                    document_length: lengths_after_prefix[failed_index],
                }
            }),
        );
        assert_text(&document, "аб\nвг");
        document.transaction_undo().unwrap();
        assert_text(&document, "");
        document.transaction_undo().unwrap();
        assert_text(&document, "");
    }
}

#[test]
fn empty_transactions_do_not_add_history_entries() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc");
    document.transaction_apply(Transaction::new(&[])).unwrap();
    document
        .transaction_apply(Transaction::new(&[
            EEditAction::Insert {
                position: 1,
                text: String::new(),
            },
            EEditAction::Delete {
                range: (2..2).into(),
            },
        ]))
        .unwrap();

    assert_text(&document, "abc");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn transaction_after_failed_transaction_can_be_applied_and_undone() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc");
    assert_eq!(
        document.transaction_apply(Transaction::new(&[
            EEditAction::Delete {
                range: (0..3).into()
            },
            EEditAction::Insert {
                position: 1,
                text: "X".to_owned()
            },
        ])),
        Err(TransactionError {
            action_index: 1,
            cause: EEditActionError::PositionOutOfBounds {
                position: 1,
                document_length: 0,
            }
        }),
    );
    assert_text(&document, "abc");
    insert(&mut document, 3, "\n🦀");
    assert_text(&document, "abc\n🦀");
    document.transaction_undo().unwrap();
    assert_text(&document, "abc");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn new_document_and_undo_on_empty_history() {
    let mut document = Document::new();
    assert_text(&document, "");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn insert_at_every_character_boundary_and_undo() {
    for source in ["", "abc", "аб🦀в", "a\nb", "\n", "\na\n\nb\n"] {
        for addition in ["X", "ёж🦀", "\n", "\nfirst\n\nlast\n"] {
            for position in 0..=source.chars().count() {
                let mut document = Document::new();
                insert(&mut document, 0, source);
                let prefix: String = source.chars().take(position).collect();
                let suffix: String = source.chars().skip(position).collect();

                insert(&mut document, position, addition);
                assert_text(&document, &format!("{prefix}{addition}{suffix}"));
                document.transaction_undo().unwrap();
                assert_text(&document, source);
            }
        }
    }
}

#[test]
fn delete_every_nonempty_range_and_undo() {
    for source in ["abc", "аб🦀в", "a\nb", "\n", "\na\n\nb\n"] {
        let length = source.chars().count();
        for start in 0..length {
            for end in start + 1..=length {
                let mut document = Document::new();
                insert(&mut document, 0, source);
                let prefix: String = source.chars().take(start).collect();
                let suffix: String = source.chars().skip(end).collect();

                delete(&mut document, start, end);
                assert_text(&document, &(prefix + &suffix));
                document.transaction_undo().unwrap();
                assert_text(&document, source);
            }
        }
    }
}

#[test]
fn empty_actions_do_not_add_history_entries() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc\ndef");
    insert(&mut document, 2, "");
    delete(&mut document, 2, 2);
    assert_text(&document, "abc\ndef");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn invalid_actions_preserve_text_and_history() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc\ndef");
    for position in [8, usize::MAX] {
        for text in ["X", ""] {
            assert_eq!(
                apply(
                    &mut document,
                    EEditAction::Insert {
                        position,
                        text: text.to_owned(),
                    }
                ),
                Err(EEditActionError::PositionOutOfBounds {
                    position,
                    document_length: 7,
                }),
            );
        }
    }
    assert_eq!(
        apply(
            &mut document,
            EEditAction::Delete {
                range: std::ops::Range { start: 4, end: 2 }.into()
            }
        ),
        Err(EEditActionError::InvalidRange { start: 4, end: 2 }),
    );
    for (start, end, position) in [(2, 8, 8), (8, 9, 8), (0, usize::MAX, usize::MAX), (8, 8, 8)] {
        assert_eq!(
            apply(
                &mut document,
                EEditAction::Delete {
                    range: (start..end).into()
                }
            ),
            Err(EEditActionError::PositionOutOfBounds {
                position,
                document_length: 7,
            }),
        );
    }
    assert_text(&document, "abc\ndef");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn error_length_counts_unicode_characters_and_newlines() {
    let mut document = Document::new();
    insert(&mut document, 0, "я\n🦀");
    assert_eq!(
        apply(
            &mut document,
            EEditAction::Insert {
                position: 4,
                text: "x".to_owned(),
            }
        ),
        Err(EEditActionError::PositionOutOfBounds {
            position: 4,
            document_length: 3,
        }),
    );
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn successive_undos_restore_previous_states() {
    let mut document = Document::new();
    insert(&mut document, 0, "аб\nвг");
    insert(&mut document, 3, "🦀\n");
    assert_text(&document, "аб\n🦀\nвг");
    delete(&mut document, 1, 5);
    assert_text(&document, "авг");
    document.transaction_undo().unwrap();
    assert_text(&document, "аб\n🦀\nвг");
    document.transaction_undo().unwrap();
    assert_text(&document, "аб\nвг");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}

#[test]
fn editing_after_undo_can_be_undone_independently() {
    let mut document = Document::new();
    insert(&mut document, 0, "abc");
    delete(&mut document, 0, 3);
    document.transaction_undo().unwrap();
    insert(&mut document, 3, "\nxyz");
    assert_text(&document, "abc\nxyz");
    document.transaction_undo().unwrap();
    assert_text(&document, "abc");
    document.transaction_undo().unwrap();
    assert_text(&document, "");
}
