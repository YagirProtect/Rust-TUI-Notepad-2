use crate::core::view::c_selection::Selection;

#[test]
fn range_and_length_are_independent_of_selection_direction() {
    for (anchor, head, start, end, length) in [
        (0, 0, 0, 0, 0),
        (3, 3, 3, 3, 0),
        (2, 5, 2, 5, 3),
        (5, 2, 2, 5, 3),
        (0, usize::MAX, 0, usize::MAX, usize::MAX),
        (usize::MAX, 0, 0, usize::MAX, usize::MAX),
        (usize::MAX, usize::MAX, usize::MAX, usize::MAX, 0),
    ] {
        let selection = Selection::new(anchor, head);
        assert_eq!(selection.range(), start..end);
        assert_eq!(selection.len(), length);
        assert_eq!(selection.is_empty(), length == 0);
        assert_eq!(selection.anchor(), anchor);
        assert_eq!(selection.head(), head);
    }
}

#[test]
fn extending_preserves_anchor_when_crossing_it_in_both_directions() {
    let mut selection = Selection::new(3, 3);

    for (head, expected_range) in [(6, 3..6), (1, 1..3), (3, 3..3), (5, 3..5)] {
        selection.extend_to(head);
        assert_eq!(selection.anchor(), 3);
        assert_eq!(selection.head(), head);
        assert_eq!(selection.range(), expected_range);
        assert_eq!(selection.is_empty(), head == 3);
    }
}

#[test]
fn collapsing_removes_selection_and_sets_a_new_anchor() {
    for (anchor, head) in [(2, 5), (5, 2)] {
        let mut selection = Selection::new(anchor, head);
        selection.collapse_to(4);
        assert_eq!(selection.anchor(), 4);
        assert_eq!(selection.head(), 4);
        assert!(selection.is_empty());
        assert_eq!(selection.len(), 0);
        assert_eq!(selection.range(), 4..4);

        selection.extend_to(1);
        assert_eq!(selection.anchor(), 4);
        assert_eq!(selection.range(), 1..4);
    }
}
