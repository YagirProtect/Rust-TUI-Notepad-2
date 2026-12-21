use std::collections::{HashMap, HashSet};

use super::c_layout_pass::LayoutPass;
use ratatui::layout::Rect;

use crate::contracts::{ScrollExtent, ScrollOrientation, UiContent, UiNodeId};
use crate::tui::ui_tree::c_ui_tree::UiTree;

/// Calculates node rectangles without changing the tree or accessing the terminal.
#[derive(Default)]
pub struct UiLayoutEngine;

impl UiLayoutEngine {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    #[must_use]
    pub fn compute(&self, tree: &UiTree, root: Rect) -> HashMap<UiNodeId, Rect> {
        self.compute_with_scrollbars(tree, root, &HashMap::new())
    }

    #[must_use]
    pub fn compute_with_scrollbars(
        &self,
        tree: &UiTree,
        root: Rect,
        extents: &HashMap<UiNodeId, ScrollExtent>,
    ) -> HashMap<UiNodeId, Rect> {
        let bars: Vec<_> = tree
            .nodes()
            .filter_map(|node| match node.content {
                UiContent::ScrollBar {
                    target,
                    orientation,
                    auto_hide,
                } => Some((node.id, target, orientation, auto_hide)),
                _ => None,
            })
            .collect();
        // Start each calculation with auto scrollbars hidden. Subsequent passes only add
        // them: a horizontal scrollbar can introduce vertical overflow.
        let mut hidden: HashSet<_> = bars
            .iter()
            .filter(|(_, target, _, auto)| *auto || !extents.contains_key(target))
            .map(|(id, ..)| *id)
            .collect();
        loop {
            let rectangles = LayoutPass::compute(tree, root, &hidden);
            let mut changed = false;
            for (id, target, orientation, auto) in &bars {
                if !auto || !hidden.contains(id) {
                    continue;
                }
                let (Some(extent), Some(area)) = (extents.get(target), rectangles.get(target))
                else {
                    continue;
                };
                if area.is_empty() {
                    continue;
                }
                let overflow = match orientation {
                    ScrollOrientation::Vertical => extent.height > usize::from(area.height),
                    ScrollOrientation::Horizontal => {
                        let gutter = crate::contracts::editor_gutter_width(
                            tree.editor_line_numbers(*target),
                            extent.height,
                            area.width,
                        );
                        extent.width > usize::from(area.width - gutter)
                    }
                };
                if overflow {
                    hidden.remove(id);
                    changed = true;
                }
            }
            if !changed {
                return rectangles;
            }
        }
    }
}
