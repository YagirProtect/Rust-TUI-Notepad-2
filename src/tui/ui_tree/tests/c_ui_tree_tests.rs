use crate::contracts::{
    UiColor, UiCommand, UiContent, UiLayout, UiNode, UiNodeId, UiParent, UiRegion, UiSize, UiStyle,
};
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crate::tui::ui_tree::e_ui_tree_error::UiTreeError;
use std::collections::HashSet;

const REGIONS: [UiRegion; 5] = [
    UiRegion::Top,
    UiRegion::Bottom,
    UiRegion::Left,
    UiRegion::Right,
    UiRegion::Center,
];

fn node(id: u64, content: UiContent) -> UiNode {
    UiNode {
        z_index: 0,
        id: UiNodeId(id),
        layout: UiLayout::default(),
        style: UiStyle::default(),
        visible: true,
        content,
    }
}

fn text(id: u64) -> UiNode {
    node(
        id,
        UiContent::Text {
            text: format!("text {id}"),
            wrap: false,
        },
    )
}

fn create(tree: &mut UiTree, parent: UiParent, node: UiNode) {
    tree.apply(UiCommand::Create { parent, node }).unwrap();
}

#[test]
fn rejected_command_retains_its_node_id_and_error_type_in_io_errors() {
    let mut tree = UiTree::new();
    let error = tree
        .apply(UiCommand::SetVisible {
            id: UiNodeId(42),
            visible: false,
        })
        .unwrap_err();
    let error = std::io::Error::other(error);
    assert_eq!(
        error.get_ref().unwrap().downcast_ref::<UiTreeError>(),
        Some(&UiTreeError::NodeNotFound(UiNodeId(42)))
    );
    assert_eq!(error.to_string(), "UI node 42 does not exist");
    assert!(tree.nodes().next().is_none());
}

// Inspect only the public API, checking both sides of every parent-child link.
fn snapshot(tree: &UiTree) -> Vec<(UiNode, UiParent, Vec<UiNodeId>)> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    for region in REGIONS {
        let mut pending: Vec<_> = tree
            .roots(region)
            .map(|id| (id, UiParent::Region(region)))
            .collect();
        pending.reverse();
        while let Some((id, parent)) = pending.pop() {
            assert!(seen.insert(id), "Duplicate node or cycle: {id:?}");
            assert_eq!(tree.parent(id), Some(parent));
            let children = tree.children(id).unwrap().to_vec();
            result.push((tree.node(id).unwrap().clone(), parent, children.clone()));
            pending.extend(
                children
                    .into_iter()
                    .rev()
                    .map(|child| (child, UiParent::Node(id))),
            );
        }
    }
    result
}

#[test]
fn empty_tree_has_no_nodes_or_region_roots() {
    let tree = UiTree::new();
    assert!(tree.node(UiNodeId(0)).is_none());
    assert!(tree.parent(UiNodeId(0)).is_none());
    assert!(tree.children(UiNodeId(0)).is_none());
    for region in REGIONS {
        assert_eq!(tree.roots(region).count(), 0);
    }
}

#[test]
fn region_roots_preserve_creation_order_and_are_filtered_by_region() {
    let mut tree = UiTree::new();
    for (id, region) in [
        (30, UiRegion::Top),
        (10, UiRegion::Bottom),
        (20, UiRegion::Top),
    ] {
        let node = text(id);
        create(&mut tree, UiParent::Region(region), node.clone());
        assert_eq!(tree.node(node.id), Some(&node));
        assert_eq!(tree.parent(node.id), Some(UiParent::Region(region)));
        assert_eq!(tree.children(node.id), Some([].as_slice()));
    }
    assert_eq!(
        tree.roots(UiRegion::Top).collect::<Vec<_>>(),
        vec![UiNodeId(30), UiNodeId(20)]
    );
    assert_eq!(
        tree.roots(UiRegion::Bottom).collect::<Vec<_>>(),
        vec![UiNodeId(10)]
    );
    assert_eq!(tree.roots(UiRegion::Center).count(), 0);
    assert_eq!(snapshot(&tree).len(), 3);
}

#[test]
fn nested_containers_preserve_child_order_and_parent_links() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Bottom),
        node(1, UiContent::Column),
    );
    create(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        node(9, UiContent::Row),
    );
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(3));
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(7));
    create(&mut tree, UiParent::Node(UiNodeId(9)), text(2));
    assert_eq!(
        tree.children(UiNodeId(1)).unwrap(),
        &[UiNodeId(9), UiNodeId(3), UiNodeId(7)]
    );
    assert_eq!(tree.children(UiNodeId(9)).unwrap(), &[UiNodeId(2)]);
    assert_eq!(
        tree.roots(UiRegion::Bottom).collect::<Vec<_>>(),
        vec![UiNodeId(1)]
    );
    assert_eq!(snapshot(&tree).len(), 5);
}

#[test]
fn duplicate_ids_are_rejected_without_overwriting_or_reparenting() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Top),
        node(1, UiContent::Row),
    );
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(2));
    let before = snapshot(&tree);
    for parent in [
        UiParent::Region(UiRegion::Bottom),
        UiParent::Node(UiNodeId(1)),
    ] {
        assert_eq!(
            tree.apply(UiCommand::Create {
                parent,
                node: node(2, UiContent::Column)
            }),
            Err(UiTreeError::DuplicateId(UiNodeId(2))),
        );
        assert_eq!(snapshot(&tree), before);
    }
}

#[test]
fn missing_parent_and_self_parent_are_rejected_without_creating_nodes() {
    let mut tree = UiTree::new();
    create(&mut tree, UiParent::Region(UiRegion::Top), text(1));
    let before = snapshot(&tree);
    for parent_id in [UiNodeId(99), UiNodeId(2)] {
        assert_eq!(
            tree.apply(UiCommand::Create {
                parent: UiParent::Node(parent_id),
                node: text(2),
            }),
            Err(UiTreeError::NodeNotFound(parent_id))
        );
        assert!(tree.node(UiNodeId(2)).is_none());
        assert_eq!(snapshot(&tree), before);
    }
}

#[test]
fn text_cannot_have_children() {
    {
        let content = UiContent::Text {
            text: "parent".to_owned(),
            wrap: true,
        };
        let mut tree = UiTree::new();
        create(&mut tree, UiParent::Region(UiRegion::Top), node(1, content));
        let before = snapshot(&tree);
        assert_eq!(
            tree.apply(UiCommand::Create {
                parent: UiParent::Node(UiNodeId(1)),
                node: text(2),
            }),
            Err(UiTreeError::ParentNotContainer(UiNodeId(1)))
        );
        assert!(tree.node(UiNodeId(2)).is_none());
        assert_eq!(snapshot(&tree), before);
    }
}

#[test]
fn updates_change_only_requested_properties_and_keep_hidden_subtrees() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Bottom),
        node(1, UiContent::Row),
    );
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(2));
    let mut expected = tree.node(UiNodeId(2)).unwrap().clone();
    let layout = UiLayout {
        position: Default::default(),
        width: UiSize::Fill,
        height: UiSize::Cells(1),
        gap: 2,
    };
    tree.apply(UiCommand::SetLayout {
        id: expected.id,
        layout,
    })
    .unwrap();
    expected.layout = layout;
    assert_eq!(tree.node(expected.id), Some(&expected));
    let style = UiStyle {
        foreground: Some(UiColor::Rgb(1, 2, 3)),
        background: Some(UiColor::Default),
        bold: true,
        ..UiStyle::default()
    };
    tree.apply(UiCommand::SetStyle {
        id: expected.id,
        style: style.clone(),
    })
    .unwrap();
    expected.style = style;
    assert_eq!(tree.node(expected.id), Some(&expected));
    let content = UiContent::Button {
        action: "settings".to_owned(),
    };
    tree.apply(UiCommand::SetContent {
        id: expected.id,
        content: content.clone(),
    })
    .unwrap();
    expected.content = content;
    assert_eq!(tree.node(expected.id), Some(&expected));
    tree.apply(UiCommand::SetVisible {
        id: expected.id,
        visible: false,
    })
    .unwrap();
    expected.visible = false;
    assert_eq!(tree.node(expected.id), Some(&expected));
    tree.apply(UiCommand::SetVisible {
        id: UiNodeId(1),
        visible: false,
    })
    .unwrap();
    assert_eq!(tree.children(UiNodeId(1)).unwrap(), &[expected.id]);
    assert_eq!(tree.parent(expected.id), Some(UiParent::Node(UiNodeId(1))));
    tree.apply(UiCommand::SetVisible {
        id: expected.id,
        visible: true,
    })
    .unwrap();
    assert!(tree.node(expected.id).unwrap().visible);
    assert_eq!(snapshot(&tree).len(), 2);
}

#[test]
fn changing_container_to_leaf_requires_removing_its_children_first() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        node(1, UiContent::Row),
    );
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(2));
    let before = snapshot(&tree);
    {
        let content = UiContent::Text {
            text: "replace".to_owned(),
            wrap: false,
        };
        assert_eq!(
            tree.apply(UiCommand::SetContent {
                id: UiNodeId(1),
                content
            }),
            Err(UiTreeError::ContainerHasChildren(UiNodeId(1)))
        );
        assert_eq!(snapshot(&tree), before);
    }
    tree.apply(UiCommand::SetContent {
        id: UiNodeId(1),
        content: UiContent::Column,
    })
    .unwrap();
    assert_eq!(tree.children(UiNodeId(1)).unwrap(), &[UiNodeId(2)]);
    tree.apply(UiCommand::Remove { id: UiNodeId(2) }).unwrap();
    let content = UiContent::Text {
        text: "now a leaf".to_owned(),
        wrap: false,
    };
    tree.apply(UiCommand::SetContent {
        id: UiNodeId(1),
        content: content.clone(),
    })
    .unwrap();
    assert_eq!(tree.node(UiNodeId(1)).unwrap().content, content);
    assert_eq!(tree.children(UiNodeId(1)).unwrap(), &[]);
}

#[test]
fn commands_for_unknown_nodes_preserve_existing_tree() {
    let mut tree = UiTree::new();
    create(&mut tree, UiParent::Region(UiRegion::Top), text(1));
    let before = snapshot(&tree);
    let id = UiNodeId(99);
    for command in [
        UiCommand::SetContent {
            id,
            content: UiContent::Row,
        },
        UiCommand::SetLayout {
            id,
            layout: UiLayout::default(),
        },
        UiCommand::SetStyle {
            id,
            style: UiStyle::default(),
        },
        UiCommand::SetVisible { id, visible: false },
        UiCommand::Remove { id },
    ] {
        assert_eq!(tree.apply(command), Err(UiTreeError::NodeNotFound(id)));
        assert_eq!(snapshot(&tree), before);
    }
}

#[test]
fn removing_child_subtree_preserves_sibling_order_and_allows_id_reuse() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Top),
        node(1, UiContent::Row),
    );
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(2));
    create(
        &mut tree,
        UiParent::Node(UiNodeId(1)),
        node(3, UiContent::Column),
    );
    create(&mut tree, UiParent::Node(UiNodeId(3)), text(4));
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(5));
    tree.apply(UiCommand::Remove { id: UiNodeId(3) }).unwrap();
    assert_eq!(
        tree.children(UiNodeId(1)).unwrap(),
        &[UiNodeId(2), UiNodeId(5)]
    );
    for id in [UiNodeId(3), UiNodeId(4)] {
        assert!(tree.node(id).is_none());
        assert!(tree.parent(id).is_none());
        assert!(tree.children(id).is_none());
    }
    assert_eq!(snapshot(&tree).len(), 3);
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(3));
    assert_eq!(
        tree.children(UiNodeId(1)).unwrap(),
        &[UiNodeId(2), UiNodeId(5), UiNodeId(3)]
    );
    assert!(tree.node(UiNodeId(4)).is_none());
    assert_eq!(snapshot(&tree).len(), 4);
}

#[test]
fn removing_root_subtree_preserves_other_roots_and_regions() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Top),
        node(1, UiContent::Row),
    );
    create(&mut tree, UiParent::Node(UiNodeId(1)), text(2));
    create(&mut tree, UiParent::Region(UiRegion::Top), text(3));
    create(&mut tree, UiParent::Region(UiRegion::Bottom), text(4));
    tree.apply(UiCommand::Remove { id: UiNodeId(1) }).unwrap();
    assert!(tree.node(UiNodeId(1)).is_none());
    assert!(tree.node(UiNodeId(2)).is_none());
    assert_eq!(
        tree.roots(UiRegion::Top).collect::<Vec<_>>(),
        vec![UiNodeId(3)]
    );
    assert_eq!(
        tree.roots(UiRegion::Bottom).collect::<Vec<_>>(),
        vec![UiNodeId(4)]
    );
    assert_eq!(snapshot(&tree).len(), 2);
}

#[test]
fn removing_deep_subtree_cleans_up_every_descendant() {
    let mut tree = UiTree::new();
    create(
        &mut tree,
        UiParent::Region(UiRegion::Center),
        node(0, UiContent::Column),
    );
    for id in 1..2048 {
        create(
            &mut tree,
            UiParent::Node(UiNodeId(id - 1)),
            node(id, UiContent::Column),
        );
    }
    tree.apply(UiCommand::Remove { id: UiNodeId(0) }).unwrap();
    assert_eq!(tree.roots(UiRegion::Center).count(), 0);
    for id in 0..2048 {
        assert!(tree.node(UiNodeId(id)).is_none());
        assert!(tree.parent(UiNodeId(id)).is_none());
        assert!(tree.children(UiNodeId(id)).is_none());
    }
}
