use std::collections::HashMap;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use crate::contracts::{
    UiColor, UiCommand, UiContent, UiLayout, UiNode, UiNodeId, UiParent, UiRegion, UiSize, UiStyle,
};
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;
use crate::tui::ui_tree::c_ui_tree::UiTree;

fn node(id: u64, content: UiContent) -> UiNode {
    UiNode {
        z_index: 0,
        id: UiNodeId(id),
        content,
        layout: UiLayout::default(),
        style: UiStyle::default(),
        visible: true,
    }
}

fn text(id: u64, value: &str, wrap: bool) -> UiNode {
    node(
        id,
        UiContent::Text {
            text: value.to_owned(),
            wrap,
        },
    )
}

fn add(tree: &mut UiTree, parent: UiParent, node: UiNode) {
    tree.apply(UiCommand::Create { parent, node }).unwrap();
}

fn render(tree: &UiTree, rectangles: &HashMap<UiNodeId, Rect>, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| UiRenderer::new().render(frame, tree, rectangles))
        .unwrap();
    terminal.backend().buffer().clone()
}

fn draw_tree(terminal: &mut Terminal<TestBackend>, tree: &UiTree) {
    terminal
        .draw(|frame| {
            let rectangles = UiLayoutEngine::new().compute(tree, frame.area());
            UiRenderer::new().render(frame, tree, &rectangles);
        })
        .unwrap();
}

#[test]
fn empty_tree_or_missing_rectangles_leave_screen_blank() {
    let mut tree = UiTree::new();
    let rectangles = HashMap::new();
    let expected = Buffer::with_lines(["      ", "      "]);
    assert_eq!(render(&tree, &rectangles, 6, 2), expected);
    add(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        text(1, "invisible", false),
    );
    assert_eq!(render(&tree, &rectangles, 6, 2), expected);
}

#[test]
fn layout_and_renderer_show_center_text_and_bottom_status_with_button() {
    let mut tree = UiTree::new();
    let mut row = node(1, UiContent::Row);
    row.layout = UiLayout {
        position: Default::default(),
        width: UiSize::Fill,
        height: UiSize::Cells(1),
        gap: 1,
    };
    add(&mut tree, UiParent::Region(UiRegion::Bottom), row);
    add(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        text(2, "Ln1", false),
    );
    add(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        node(
            3,
            UiContent::Button {
                action: "settings.open".to_owned(),
            },
        ),
    );
    add(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        text(4, "Hello", false),
    );
    add(
        &mut tree,
        UiParent::Node(UiNodeId(3)),
        text(5, "[Cfg]", false),
    );
    let mut terminal = Terminal::new(TestBackend::new(12, 3)).unwrap();
    draw_tree(&mut terminal, &tree);
    terminal
        .backend()
        .assert_buffer_lines(["Hello       ", "            ", "Ln1 [Cfg]   "]);
}

#[test]
fn text_wrap_and_explicit_newlines_respect_the_node_rectangle() {
    for (value, wrap, expected) in [
        ("abcdef", true, ["     ", " abc ", " def ", "     "]),
        ("abcdef\nxy", false, ["     ", " abc ", " xy  ", "     "]),
    ] {
        let mut tree = UiTree::new();
        add(
            &mut tree,
            UiParent::Region(UiRegion::Center),
            text(1, value, wrap),
        );
        let rectangles = HashMap::from([(UiNodeId(1), Rect::new(1, 1, 3, 2))]);
        assert_eq!(
            render(&tree, &rectangles, 5, 4),
            Buffer::with_lines(expected)
        );
    }
}

#[test]
fn unicode_graphemes_render_at_terminal_cell_positions() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        text(1, "界e\u{301}🦀", false),
    );
    let mut terminal = Terminal::new(TestBackend::new(7, 1)).unwrap();
    draw_tree(&mut terminal, &tree);
    terminal.backend().assert_buffer_lines(["界e\u{301}🦀  "]);
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "界");
    assert_eq!(buffer[(2, 0)].symbol(), "e\u{301}");
    assert_eq!(buffer[(3, 0)].symbol(), "🦀");
}

#[test]
fn child_colors_inherit_or_override_parent_and_background_covers_free_cells() {
    let mut tree = UiTree::new();
    let mut row = node(1, UiContent::Row);
    row.style = UiStyle {
        foreground: Some(UiColor::Rgb(10, 20, 30)),
        background: Some(UiColor::Indexed(8)),
        bold: true,
        ..UiStyle::default()
    };
    add(&mut tree, UiParent::Region(UiRegion::Center), row);
    add(&mut tree, UiParent::Node(UiNodeId(1)), text(2, "A", false));
    let mut button = node(
        3,
        UiContent::Button {
            action: "click".to_owned(),
        },
    );
    button.style = UiStyle {
        foreground: Some(UiColor::Default),
        background: Some(UiColor::Rgb(7, 8, 9)),
        bold: true,
        ..UiStyle::default()
    };
    add(&mut tree, UiParent::Node(UiNodeId(1)), button);
    let mut caption = text(4, "[B]", false);
    caption.style.bold = true;
    add(&mut tree, UiParent::Node(UiNodeId(3)), caption);
    let rectangles = HashMap::from([
        (UiNodeId(1), Rect::new(0, 0, 8, 2)),
        (UiNodeId(2), Rect::new(0, 0, 2, 1)),
        (UiNodeId(3), Rect::new(3, 0, 3, 1)),
        (UiNodeId(4), Rect::new(3, 0, 3, 1)),
    ]);
    let buffer = render(&tree, &rectangles, 8, 2);
    for point in [(0, 0), (1, 0)] {
        assert_eq!(buffer[point].fg, Color::Rgb(10, 20, 30));
        assert_eq!(buffer[point].bg, Color::Indexed(8));
        assert!(!buffer[point].modifier.contains(Modifier::BOLD));
    }
    for point in [(3, 0), (4, 0), (5, 0)] {
        assert_eq!(buffer[point].fg, Color::Reset);
        assert_eq!(buffer[point].bg, Color::Rgb(7, 8, 9));
        assert!(buffer[point].modifier.contains(Modifier::BOLD));
    }
    assert_eq!(buffer[(3, 0)].symbol(), "[");
    assert_eq!(buffer[(4, 0)].symbol(), "B");
    assert_eq!(buffer[(5, 0)].symbol(), "]");
    for point in [(2, 0), (7, 1)] {
        assert_eq!(buffer[point].symbol(), " ");
        assert_eq!(buffer[point].bg, Color::Indexed(8));
        assert!(buffer[point].modifier.contains(Modifier::BOLD));
    }
}

#[test]
fn hidden_parent_skips_whole_subtree_even_with_stale_rectangles() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        UiParent::Region(UiRegion::Top),
        node(1, UiContent::Column),
    );
    add(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        text(2, "hidden", false),
    );
    add(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        text(3, "shown", false),
    );
    let rectangles = HashMap::from([
        (UiNodeId(1), Rect::new(0, 0, 6, 1)),
        (UiNodeId(2), Rect::new(0, 0, 6, 1)),
        (UiNodeId(3), Rect::new(0, 1, 6, 1)),
    ]);
    tree.apply(UiCommand::SetVisible {
        id: UiNodeId(1),
        visible: false,
    })
    .unwrap();
    assert_eq!(
        render(&tree, &rectangles, 6, 2),
        Buffer::with_lines(["      ", "shown "])
    );
}

#[test]
fn rectangles_are_clipped_to_frame_and_empty_or_outside_areas_are_skipped() {
    let mut tree = UiTree::new();
    for (id, value) in [(1, "ABCDEFGHI\nJKLMN"), (2, "empty"), (3, "outside")] {
        add(
            &mut tree,
            UiParent::Region(UiRegion::Center),
            text(id, value, false),
        );
    }
    let rectangles = HashMap::from([
        (UiNodeId(1), Rect::new(3, 1, 10, 10)),
        (UiNodeId(2), Rect::new(0, 0, 0, 1)),
        (UiNodeId(3), Rect::new(10, 10, 5, 5)),
    ]);
    assert_eq!(
        render(&tree, &rectangles, 6, 3),
        Buffer::with_lines(["      ", "   ABC", "   JKL",])
    );
}

#[test]
fn parent_renders_before_children_and_later_siblings_render_last() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        node(1, UiContent::Row),
    );
    add(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        text(9, "first", false),
    );
    add(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        text(2, "last!", false),
    );
    let rectangles = HashMap::from([
        (UiNodeId(1), Rect::new(0, 0, 5, 1)),
        (UiNodeId(9), Rect::new(0, 0, 5, 1)),
        (UiNodeId(2), Rect::new(0, 0, 5, 1)),
    ]);
    assert_eq!(
        render(&tree, &rectangles, 5, 1),
        Buffer::with_lines(["last!"])
    );
}

#[test]
fn redraw_clears_old_text_and_removed_or_hidden_nodes() {
    let mut tree = UiTree::new();
    add(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        text(1, "abcdefgh", false),
    );
    let mut terminal = Terminal::new(TestBackend::new(8, 2)).unwrap();
    draw_tree(&mut terminal, &tree);
    terminal
        .backend()
        .assert_buffer_lines(["abcdefgh", "        "]);

    tree.apply(UiCommand::SetContent {
        id: UiNodeId(1),
        content: UiContent::Text {
            text: "xy".to_owned(),
            wrap: false,
        },
    })
    .unwrap();
    draw_tree(&mut terminal, &tree);
    terminal
        .backend()
        .assert_buffer_lines(["xy      ", "        "]);
    tree.apply(UiCommand::SetVisible {
        id: UiNodeId(1),
        visible: false,
    })
    .unwrap();
    draw_tree(&mut terminal, &tree);
    terminal
        .backend()
        .assert_buffer_lines(["        ", "        "]);
    tree.apply(UiCommand::SetVisible {
        id: UiNodeId(1),
        visible: true,
    })
    .unwrap();
    draw_tree(&mut terminal, &tree);
    terminal
        .backend()
        .assert_buffer_lines(["xy      ", "        "]);
    tree.apply(UiCommand::Remove { id: UiNodeId(1) }).unwrap();
    draw_tree(&mut terminal, &tree);
    terminal
        .backend()
        .assert_buffer_lines(["        ", "        "]);
}
