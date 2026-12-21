use ratatui::layout::Rect;

use crate::contracts::{
    UiCommand, UiContent, UiLayout, UiNode, UiNodeId, UiParent, UiRegion, UiSize, UiStyle,
};
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;
use crate::tui::ui_tree::c_ui_tree::UiTree;

fn add(
    tree: &mut UiTree,
    id: u64,
    parent: UiParent,
    content: UiContent,
    width: UiSize,
    height: UiSize,
    gap: u16,
) {
    tree.apply(UiCommand::Create {
        parent,
        node: UiNode {
            z_index: 0,
            id: UiNodeId(id),
            content,
            layout: UiLayout {
                position: Default::default(),
                width,
                height,
                gap,
            },
            style: UiStyle::default(),
            visible: true,
        },
    })
    .unwrap();
}

fn label(text: &str) -> UiContent {
    UiContent::Text {
        text: text.to_owned(),
        wrap: false,
    }
}

#[test]
fn empty_tree_has_no_rectangles() {
    assert!(
        UiLayoutEngine::new()
            .compute(&UiTree::new(), Rect::new(0, 0, 80, 24))
            .is_empty()
    );
}

#[test]
fn dock_regions_leave_remaining_space_for_center() {
    let mut tree = UiTree::new();
    for (id, region, width, height) in [
        (1, UiRegion::Top, UiSize::Fill, UiSize::Cells(1)),
        (2, UiRegion::Bottom, UiSize::Fill, UiSize::Cells(2)),
        (3, UiRegion::Left, UiSize::Cells(10), UiSize::Fill),
        (4, UiRegion::Right, UiSize::Cells(12), UiSize::Fill),
        (5, UiRegion::Center, UiSize::Fill, UiSize::Fill),
    ] {
        add(
            &mut tree,
            id,
            UiParent::Region(region),
            UiContent::Column,
            width,
            height,
            0,
        );
    }
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 80, 24));
    for (id, rectangle) in [
        (1, Rect::new(0, 0, 80, 1)),
        (2, Rect::new(0, 22, 80, 2)),
        (3, Rect::new(0, 1, 10, 21)),
        (4, Rect::new(68, 1, 12, 21)),
        (5, Rect::new(10, 1, 58, 21)),
    ] {
        assert_eq!(rectangles[&UiNodeId(id)], rectangle);
    }
}

#[test]
fn bottom_status_row_places_text_and_button_in_creation_order() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Bottom),
        UiContent::Row,
        UiSize::Fill,
        UiSize::Cells(1),
        1,
    );
    add(
        &mut tree,
        2,
        UiParent::Node(UiNodeId(1)),
        label("Ln1"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        3,
        UiParent::Node(UiNodeId(1)),
        UiContent::Button {
            action: "settings".to_owned(),
        },
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        4,
        UiParent::Node(UiNodeId(3)),
        label("[Cfg]"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 80, 24));
    assert_eq!(rectangles[&UiNodeId(1)], Rect::new(0, 23, 80, 1));
    assert_eq!(rectangles[&UiNodeId(2)], Rect::new(0, 23, 3, 1));
    assert_eq!(rectangles[&UiNodeId(3)], Rect::new(4, 23, 5, 1));
}

#[test]
fn row_splits_remaining_width_between_fill_children_and_preserves_origin() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Center),
        UiContent::Row,
        UiSize::Fill,
        UiSize::Fill,
        1,
    );
    for (id, width) in [(2, UiSize::Cells(3)), (3, UiSize::Fill), (4, UiSize::Fill)] {
        add(
            &mut tree,
            id,
            UiParent::Node(UiNodeId(1)),
            label("x"),
            width,
            UiSize::Fill,
            0,
        );
    }
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(5, 7, 20, 4));
    assert_eq!(rectangles[&UiNodeId(1)], Rect::new(5, 7, 20, 4));
    assert_eq!(rectangles[&UiNodeId(2)], Rect::new(5, 7, 3, 4));
    assert_eq!(rectangles[&UiNodeId(3)], Rect::new(9, 7, 8, 4));
    assert_eq!(rectangles[&UiNodeId(4)], Rect::new(18, 7, 7, 4));
}

#[test]
fn column_splits_height_and_reserves_gaps() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Center),
        UiContent::Column,
        UiSize::Fill,
        UiSize::Fill,
        2,
    );
    for (id, height) in [(2, UiSize::Cells(2)), (3, UiSize::Fill), (4, UiSize::Fill)] {
        add(
            &mut tree,
            id,
            UiParent::Node(UiNodeId(1)),
            label("x"),
            UiSize::Fill,
            height,
            0,
        );
    }
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 10, 11));
    assert_eq!(rectangles[&UiNodeId(2)], Rect::new(0, 0, 10, 2));
    assert_eq!(rectangles[&UiNodeId(3)], Rect::new(0, 4, 10, 3));
    assert_eq!(rectangles[&UiNodeId(4)], Rect::new(0, 9, 10, 2));
}

#[test]
fn hidden_subtrees_and_empty_regions_do_not_reserve_space_or_gaps() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Top),
        UiContent::Column,
        UiSize::Fill,
        UiSize::Cells(5),
        0,
    );
    add(
        &mut tree,
        2,
        UiParent::Node(UiNodeId(1)),
        label("hidden"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        3,
        UiParent::Region(UiRegion::Center),
        UiContent::Row,
        UiSize::Fill,
        UiSize::Fill,
        2,
    );
    add(
        &mut tree,
        4,
        UiParent::Node(UiNodeId(3)),
        label("a"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        5,
        UiParent::Node(UiNodeId(3)),
        label("hidden"),
        UiSize::Cells(9),
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        6,
        UiParent::Node(UiNodeId(3)),
        label("bb"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    for id in [1, 5] {
        tree.apply(UiCommand::SetVisible {
            id: UiNodeId(id),
            visible: false,
        })
        .unwrap();
    }
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 20, 10));
    for id in [1, 2, 5] {
        assert!(!rectangles.contains_key(&UiNodeId(id)));
    }
    assert_eq!(rectangles[&UiNodeId(3)], Rect::new(0, 0, 20, 10));
    assert_eq!(rectangles[&UiNodeId(4)], Rect::new(0, 0, 1, 1));
    assert_eq!(rectangles[&UiNodeId(6)], Rect::new(3, 0, 2, 1));
}

#[test]
fn text_auto_size_uses_terminal_cell_width_for_unicode() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Center),
        label("界e\u{301}🦀"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 20, 10));
    assert_eq!(rectangles[&UiNodeId(1)], Rect::new(0, 0, 5, 1));
}

#[test]
fn wrapped_text_auto_height_moves_following_elements_down() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Center),
        UiContent::Text {
            text: "abcdefghij".to_owned(),
            wrap: true,
        },
        UiSize::Cells(4),
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        2,
        UiParent::Region(UiRegion::Center),
        label("next"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 20, 10));
    assert_eq!(rectangles[&UiNodeId(1)], Rect::new(0, 0, 4, 3));
    assert_eq!(rectangles[&UiNodeId(2)], Rect::new(0, 3, 4, 1));
}

#[test]
fn row_auto_height_accounts_for_wrapping_after_fill_width_allocation() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Top),
        UiContent::Row,
        UiSize::Fill,
        UiSize::Auto,
        1,
    );
    add(
        &mut tree,
        2,
        UiParent::Node(UiNodeId(1)),
        UiContent::Text {
            text: "abcdefgh".to_owned(),
            wrap: true,
        },
        UiSize::Fill,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        3,
        UiParent::Node(UiNodeId(1)),
        UiContent::Button {
            action: "ok".to_owned(),
        },
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        4,
        UiParent::Node(UiNodeId(3)),
        label("[OK]"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 8, 10));
    assert_eq!(rectangles[&UiNodeId(1)], Rect::new(0, 0, 8, 3));
    assert_eq!(rectangles[&UiNodeId(2)], Rect::new(0, 0, 3, 3));
    assert_eq!(rectangles[&UiNodeId(3)], Rect::new(4, 0, 4, 1));
}

#[test]
fn nested_auto_containers_measure_children_and_gaps() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Center),
        UiContent::Column,
        UiSize::Auto,
        UiSize::Auto,
        1,
    );
    add(
        &mut tree,
        2,
        UiParent::Node(UiNodeId(1)),
        UiContent::Row,
        UiSize::Auto,
        UiSize::Auto,
        1,
    );
    add(
        &mut tree,
        3,
        UiParent::Node(UiNodeId(2)),
        label("abc"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        4,
        UiParent::Node(UiNodeId(2)),
        label("de"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        5,
        UiParent::Node(UiNodeId(1)),
        label("1234\nxy"),
        UiSize::Auto,
        UiSize::Auto,
        0,
    );
    let rectangles = UiLayoutEngine::new().compute(&tree, Rect::new(0, 0, 20, 10));
    assert_eq!(rectangles[&UiNodeId(1)], Rect::new(0, 0, 6, 4));
    assert_eq!(rectangles[&UiNodeId(2)], Rect::new(0, 0, 6, 1));
    assert_eq!(rectangles[&UiNodeId(5)], Rect::new(0, 2, 4, 2));
}

#[test]
fn resize_and_tree_updates_are_recomputed_without_stale_measurements() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Bottom),
        label("abc"),
        UiSize::Fill,
        UiSize::Auto,
        0,
    );
    add(
        &mut tree,
        2,
        UiParent::Region(UiRegion::Center),
        UiContent::Column,
        UiSize::Fill,
        UiSize::Fill,
        0,
    );
    let engine = UiLayoutEngine::new();
    assert_eq!(
        engine.compute(&tree, Rect::new(0, 0, 80, 24))[&UiNodeId(1)],
        Rect::new(0, 23, 80, 1)
    );
    assert_eq!(
        engine.compute(&tree, Rect::new(0, 0, 40, 10))[&UiNodeId(1)],
        Rect::new(0, 9, 40, 1)
    );
    tree.apply(UiCommand::SetContent {
        id: UiNodeId(1),
        content: label("a\nb"),
    })
    .unwrap();
    assert_eq!(
        engine.compute(&tree, Rect::new(0, 0, 40, 10))[&UiNodeId(1)],
        Rect::new(0, 8, 40, 2)
    );
    tree.apply(UiCommand::SetVisible {
        id: UiNodeId(1),
        visible: false,
    })
    .unwrap();
    assert_eq!(
        engine.compute(&tree, Rect::new(0, 0, 40, 10))[&UiNodeId(2)],
        Rect::new(0, 0, 40, 10)
    );
}

#[test]
fn tiny_viewports_and_oversized_gaps_keep_all_rectangles_inside_root() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        1,
        UiParent::Region(UiRegion::Center),
        UiContent::Row,
        UiSize::Fill,
        UiSize::Fill,
        u16::MAX,
    );
    for id in 2..5 {
        add(
            &mut tree,
            id,
            UiParent::Node(UiNodeId(1)),
            label("long text"),
            UiSize::Cells(u16::MAX),
            UiSize::Cells(u16::MAX),
            0,
        );
    }
    for width in 0..5 {
        for height in 0..5 {
            let root = Rect::new(3, 4, width, height);
            let rectangles = UiLayoutEngine::new().compute(&tree, root);
            assert_eq!(rectangles.len(), 4);
            for rectangle in rectangles.values() {
                assert!(
                    rectangle.x >= root.x && rectangle.right() <= root.right(),
                    "{rectangle:?} outside {root:?}"
                );
                assert!(
                    rectangle.y >= root.y && rectangle.bottom() <= root.bottom(),
                    "{rectangle:?} outside {root:?}"
                );
            }
        }
    }
}
