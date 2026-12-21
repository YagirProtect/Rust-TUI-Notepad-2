use crate::contracts::{UiContent, UiNodeId, UiParent, UiPlacement, UiPosition, UiRegion, UiSize};
use crate::tui::ui_tree::c_ui_tree::UiTree;
use ratatui::layout::{Rect, Size};
use ratatui::text::Text;
use ratatui::widgets::{Paragraph, Wrap};
use std::collections::{HashMap, HashSet};

/// Measures and places one immutable tree snapshot. Positioned roots are placed after flow
/// so anchors can refer to already computed geometry; caches are scoped to this pass.
pub(super) struct LayoutPass<'a> {
    tree: &'a UiTree,
    hidden: &'a HashSet<UiNodeId>,
    measurements: HashMap<(UiNodeId, u16, u16), Size>,
    rectangles: HashMap<UiNodeId, Rect>,
    positioned: Vec<(UiNodeId, Rect)>,
}

impl LayoutPass<'_> {
    pub(super) fn compute(
        tree: &UiTree,
        root: Rect,
        hidden: &HashSet<UiNodeId>,
    ) -> HashMap<UiNodeId, Rect> {
        let mut pass = LayoutPass {
            tree,
            hidden,
            measurements: HashMap::new(),
            rectangles: HashMap::new(),
            positioned: Vec::new(),
        };
        let mut remaining = root;

        // Dock order determines priority when the terminal is too small.
        // Docked Fill sizes use content size to determine strip thickness.
        for region in [
            UiRegion::Top,
            UiRegion::Bottom,
            UiRegion::Left,
            UiRegion::Right,
        ] {
            let ids = pass.roots(region);
            if ids.is_empty() {
                continue;
            }
            let sizes: Vec<_> = ids
                .iter()
                .map(|id| pass.measure(*id, remaining.as_size()))
                .collect();
            let mut strip = remaining;
            match region {
                UiRegion::Top | UiRegion::Bottom => {
                    let height = sizes
                        .iter()
                        .fold(0u16, |sum, size| sum.saturating_add(size.height))
                        .min(remaining.height);
                    strip.height = height;
                    if region == UiRegion::Top {
                        remaining.y = remaining.y.saturating_add(height);
                    } else {
                        strip.y = remaining.bottom().saturating_sub(height);
                    }
                    remaining.height -= height;
                }
                UiRegion::Left | UiRegion::Right => {
                    let width = sizes
                        .iter()
                        .map(|size| size.width)
                        .max()
                        .unwrap_or(0)
                        .min(remaining.width);
                    strip.width = width;
                    if region == UiRegion::Left {
                        remaining.x = remaining.x.saturating_add(width);
                    } else {
                        strip.x = remaining.right().saturating_sub(width);
                    }
                    remaining.width -= width;
                }
                UiRegion::Center => unreachable!(),
            }
            pass.place_group(&ids, strip, false, 0);
        }
        let center = pass.roots(UiRegion::Center);
        pass.place_group(&center, remaining, false, 0);
        for node in tree.nodes() {
            let positioned_root = match tree.parent(node.id) {
                Some(UiParent::Root) => true,
                Some(UiParent::Region(_)) => node.layout.position != UiPosition::Flow,
                _ => false,
            };
            if node.visible && !hidden.contains(&node.id) && positioned_root {
                pass.positioned.push((node.id, root));
            }
        }
        pass.place_positioned();
        pass.rectangles
    }
    fn roots(&self, region: UiRegion) -> Vec<UiNodeId> {
        self.tree
            .roots(region)
            .filter(|id| {
                !self.hidden.contains(id)
                    && self.tree.node(*id).is_some_and(|node| {
                        node.visible && node.layout.position == UiPosition::Flow
                    })
            })
            .collect()
    }

    fn children(&self, id: UiNodeId) -> Vec<UiNodeId> {
        self.tree
            .children(id)
            .unwrap_or_default()
            .iter()
            .copied()
            .filter(|id| {
                !self.hidden.contains(id)
                    && self.tree.node(*id).is_some_and(|node| {
                        node.visible && node.layout.position == UiPosition::Flow
                    })
            })
            .collect()
    }

    // Measure content within the available area without assigning coordinates yet.
    // place_node performs the final Fill expansion later.
    fn measure(&mut self, id: UiNodeId, available: Size) -> Size {
        // The same text can occupy different line counts at different widths.
        // Cache measurements by both node ID and available dimensions.
        let key = (id, available.width, available.height);
        if let Some(size) = self.measurements.get(&key) {
            return *size;
        }
        let tree = self.tree;
        let node = tree
            .node(id)
            .expect("layout and rendering visit nodes owned by UiTree");
        // Cells imposes an additional measurement constraint.
        // Measure Auto and Fill within the entire available area for now.
        let limit = Size::new(
            match node.layout.width {
                UiSize::Cells(value) => value.min(available.width),
                _ => available.width,
            },
            match node.layout.height {
                UiSize::Cells(value) => value.min(available.height),
                _ => available.height,
            },
        );
        // Natural content size under the current constraints.
        // This is not the final node size; apply Cells/Auto/Fill below.
        let natural = match &node.content {
            UiContent::TextInput { text, .. } => {
                let text = Text::raw(text.as_str());
                Size::new(cells(text.width()).max(1), cells(text.height()).max(1))
            }
            UiContent::Editor { .. } | UiContent::ScrollBar { .. } => Size::new(1, 1),
            UiContent::Text { text, wrap } => {
                // Width of the longest explicit line in terminal cells.
                // This differs from both byte length and the number of Rust chars.
                let width = cells(Text::raw(text.as_str()).width()).min(limit.width);
                let mut paragraph = Paragraph::new(text.as_str());
                if *wrap {
                    // Preserve leading whitespace when calculating wrapped lines.
                    paragraph = paragraph.wrap(Wrap { trim: false });
                }
                // Auto uses content width; Cells/Fill use the allocated limit.
                // Paragraph uses this width to calculate the visual line count.
                let text_width = match node.layout.width {
                    UiSize::Auto => width,
                    _ => limit.width,
                };
                // Height includes explicit line breaks and width wrapping when wrap=true.
                Size::new(width, cells(paragraph.line_count(text_width)))
            }
            UiContent::Row
            | UiContent::MaskedRow
            | UiContent::Column
            | UiContent::Button { .. }
            | UiContent::DragButton { .. }
            | UiContent::Popup { .. }
            | UiContent::Dialog { .. } => {
                // children() returns visible children only.
                // Hidden children contribute neither dimensions nor gaps.
                let ids = self.children(id);
                // Initial measurement gives every child the container's shared limit.
                // Use these dimensions for the initial space allocation.
                let sizes: Vec<_> = ids
                    .iter()
                    .map(|child| self.measure(*child, limit))
                    .collect();
                let horizontal = matches!(node.content, UiContent::Row | UiContent::MaskedRow);
                let gap = node.layout.gap;
                // Row children sit side by side: sum their widths and gaps.
                // Column children stack vertically: use the greatest width.
                let natural_width = if horizontal {
                    sum_with_gaps(sizes.iter().map(|size| size.width), gap)
                } else {
                    sizes.iter().map(|size| size.width).max().unwrap_or(0)
                };
                // Determine container width before refining child heights.
                // false means measure Fill by content for now without stretching it.
                let width = resolve(node.layout.width, natural_width, limit.width, false);
                let height = if horizontal {
                    // For a Row, allocate its width among the children first.
                    let widths = self.allocate(&ids, &sizes, width, gap, true);
                    ids.iter()
                        .zip(widths)
                        .map(|(child, child_width)| {
                            // Measure again at the width actually allocated to the child.
                            // For example, text allocated three cells instead of twenty may
                            // wrap onto several lines and increase the Row height.
                            self.measure(*child, Size::new(child_width, limit.height))
                                .height
                        })
                        // A horizontal row is as tall as its tallest child.
                        .max()
                        .unwrap_or(0)
                } else {
                    // For a Column, refine each child height using the container width.
                    let heights: Vec<_> = ids
                        .iter()
                        .zip(&sizes)
                        .map(|(child, size)| {
                            let spec = tree
                                .node(*child)
                                .expect("layout children belong to UiTree")
                                .layout
                                .width;
                            // true allows a Fill-width child to occupy the full Column width.
                            let child_width = resolve(spec, size.width, width, true);
                            self.measure(*child, Size::new(child_width, limit.height))
                                .height
                        })
                        .collect();
                    // Sum child heights and vertical gaps.
                    sum_with_gaps(heights.into_iter(), gap)
                };
                Size::new(width, height)
            }
        };
        // Apply explicit dimensions and constrain the result to the available space.
        // Fill still does not stretch here; placement allocates the remaining space.
        let size = Size::new(
            resolve(node.layout.width, natural.width, available.width, false),
            resolve(node.layout.height, natural.height, available.height, false),
        );
        self.measurements.insert(key, size);
        size
    }

    fn place_node(&mut self, id: UiNodeId, slot: Rect) {
        let tree = self.tree;
        let node = tree
            .node(id)
            .expect("layout and rendering visit nodes owned by UiTree");
        let preferred = self.measure(id, slot.as_size());
        let rectangle = Rect::new(
            slot.x,
            slot.y,
            resolve(node.layout.width, preferred.width, slot.width, true),
            resolve(node.layout.height, preferred.height, slot.height, true),
        )
        .intersection(slot);
        self.rectangles.insert(id, rectangle);
        if matches!(
            node.content,
            UiContent::Row
                | UiContent::MaskedRow
                | UiContent::Column
                | UiContent::Button { .. }
                | UiContent::DragButton { .. }
                | UiContent::Popup { .. }
                | UiContent::Dialog { .. }
        ) {
            let ids = self.children(id);
            let child_area = if matches!(node.content, UiContent::MaskedRow) {
                let width = match node.layout.width {
                    UiSize::Cells(width) => width.max(rectangle.width),
                    _ => rectangle.width,
                };
                Rect::new(rectangle.x, rectangle.y, width, rectangle.height)
            } else {
                rectangle
            };
            self.place_group(
                &ids,
                child_area,
                matches!(node.content, UiContent::Row | UiContent::MaskedRow),
                node.layout.gap,
            );
            for child in tree.children(id).unwrap_or_default() {
                if tree
                    .node(*child)
                    .is_some_and(|node| node.visible && node.layout.position != UiPosition::Flow)
                    && !self.hidden.contains(child)
                {
                    self.positioned.push((*child, child_area));
                }
            }
        }
    }

    // Deferred placement allows an anchor to belong to another subtree.
    // Do not place an element when its dependency is cyclic or its anchor is hidden.
    fn place_positioned(&mut self) {
        while !self.positioned.is_empty() {
            let pending = std::mem::take(&mut self.positioned);
            let mut deferred = Vec::new();
            let mut placed = false;
            for (id, bounds) in pending {
                let Some(node) = self.tree.node(id) else {
                    continue;
                };
                let position = node.layout.position;
                let anchor = match position {
                    UiPosition::Anchored { target, .. } => match self
                        .rectangles
                        .get(&target)
                        .copied()
                        .filter(|area| !area.is_empty())
                    {
                        Some(area) => Some(area),
                        None => {
                            deferred.push((id, bounds));
                            continue;
                        }
                    },
                    _ => None,
                };
                let preferred = self.measure(id, bounds.as_size());
                let width = resolve(node.layout.width, preferred.width, bounds.width, true);
                let mut height = resolve(node.layout.height, preferred.height, bounds.height, true);
                let (x, y) = match (position, anchor) {
                    (UiPosition::Centered, _) => (
                        i64::from(bounds.x) + i64::from(bounds.width.saturating_sub(width) / 2),
                        i64::from(bounds.y) + i64::from(bounds.height.saturating_sub(height) / 2),
                    ),
                    (UiPosition::Absolute { x, y }, _) => (
                        i64::from(bounds.x) + i64::from(x),
                        i64::from(bounds.y) + i64::from(y),
                    ),
                    (UiPosition::Anchored { placement, .. }, Some(anchor)) => {
                        let below = bounds.bottom().saturating_sub(anchor.bottom());
                        let above = anchor.y.saturating_sub(bounds.y);
                        let use_above = match placement {
                            UiPlacement::BelowStart => below < height && above > below,
                            UiPlacement::AboveStart => above >= height || above >= below,
                        };
                        let room = if use_above { above } else { below };
                        height = height.min(room);
                        (
                            i64::from(anchor.x),
                            i64::from(if use_above {
                                anchor.y.saturating_sub(height)
                            } else {
                                anchor.bottom()
                            }),
                        )
                    }
                    _ => (i64::from(bounds.x), i64::from(bounds.y)),
                };
                let x = x.clamp(
                    i64::from(bounds.x),
                    i64::from(bounds.right().saturating_sub(width).max(bounds.x)),
                ) as u16;
                let y = y.clamp(
                    i64::from(bounds.y),
                    i64::from(bounds.bottom().saturating_sub(height).max(bounds.y)),
                ) as u16;
                self.place_node(id, Rect::new(x, y, width, height));
                placed = true;
            }
            if !placed {
                break;
            }
            self.positioned.extend(deferred);
        }
    }

    fn place_group(&mut self, ids: &[UiNodeId], area: Rect, horizontal: bool, gap: u16) {
        let sizes: Vec<_> = ids
            .iter()
            .map(|id| self.measure(*id, area.as_size()))
            .collect();
        let available = if horizontal { area.width } else { area.height };
        let lengths = self.allocate(ids, &sizes, available, gap, horizontal);
        let mut offset = 0u16;
        for (id, length) in ids.iter().zip(lengths) {
            let slot = if horizontal {
                Rect::new(area.x.saturating_add(offset), area.y, length, area.height)
            } else {
                Rect::new(area.x, area.y.saturating_add(offset), area.width, length)
            };
            self.place_node(*id, slot.intersection(area));
            offset = offset
                .saturating_add(length)
                .saturating_add(gap)
                .min(available);
        }
    }

    fn allocate(
        &self,
        ids: &[UiNodeId],
        sizes: &[Size],
        available: u16,
        gap: u16,
        horizontal: bool,
    ) -> Vec<u16> {
        let gaps = usize::from(gap).saturating_mul(ids.len().saturating_sub(1));
        let mut remaining = usize::from(available).saturating_sub(gaps);
        let mut lengths = vec![0; ids.len()];
        let mut fill = Vec::new();
        for (index, id) in ids.iter().enumerate() {
            let layout = self
                .tree
                .node(*id)
                .expect("allocated layout nodes belong to UiTree")
                .layout;
            let spec = if horizontal {
                layout.width
            } else {
                layout.height
            };
            if spec == UiSize::Fill {
                fill.push(index);
            } else {
                let requested = if horizontal {
                    sizes[index].width
                } else {
                    sizes[index].height
                };
                let granted = usize::from(requested).min(remaining);
                lengths[index] = granted as u16;
                remaining -= granted;
            }
        }
        if !fill.is_empty() {
            let share = remaining / fill.len();
            let remainder = remaining % fill.len();
            for (order, index) in fill.into_iter().enumerate() {
                lengths[index] = (share + usize::from(order < remainder)) as u16;
            }
        }
        lengths
    }
}

fn resolve(spec: UiSize, natural: u16, available: u16, stretch_fill: bool) -> u16 {
    match spec {
        UiSize::Cells(value) => value.min(available),
        UiSize::Fill if stretch_fill => available,
        UiSize::Auto | UiSize::Fill => natural.min(available),
    }
}

fn cells(value: usize) -> u16 {
    value.min(usize::from(u16::MAX)) as u16
}

fn sum_with_gaps(values: impl Iterator<Item = u16>, gap: u16) -> u16 {
    let mut total = 0u16;
    for (index, value) in values.enumerate() {
        if index > 0 {
            total = total.saturating_add(gap);
        }
        total = total.saturating_add(value);
    }
    total
}
