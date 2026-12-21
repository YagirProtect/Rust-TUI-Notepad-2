use std::borrow::Cow;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Clear, Paragraph, Widget, Wrap};

use crate::contracts::{
    EditorSnapshot, UiColor, UiContent, UiHorizontalAlign, UiNodeId, UiStyle, UiVerticalAlign,
};
use crate::tui::c_ui_interaction_state::UiInteractionState;
use crate::tui::ui_tree::c_ui_tree::UiTree;

#[derive(Default)]
pub struct UiRenderer;

impl UiRenderer {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    pub fn render(
        &self,
        frame: &mut Frame<'_>,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
    ) {
        self.render_with_interaction(frame, tree, rectangles, UiInteractionState::default());
    }

    pub fn render_with_interaction(
        &self,
        frame: &mut Frame<'_>,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
        interaction: UiInteractionState,
    ) {
        self.render_with_editors(frame, tree, rectangles, interaction, &HashMap::new());
    }

    pub fn render_with_editors(
        &self,
        frame: &mut Frame<'_>,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
        interaction: UiInteractionState,
        editors: &HashMap<UiNodeId, EditorSnapshot>,
    ) {
        self.render_with_controls(
            frame,
            tree,
            rectangles,
            interaction,
            editors,
            &HashMap::new(),
        );
    }

    /// Renders the visible tree using prepared editor and scrollbar snapshots.
    ///
    /// # Panics
    /// Panics if an internal tree traversal yields an ID absent from the tree,
    /// which indicates a broken parent/child invariant.
    pub fn render_with_controls(
        &self,
        frame: &mut Frame<'_>,
        tree: &UiTree,
        rectangles: &HashMap<UiNodeId, Rect>,
        interaction: UiInteractionState,
        editors: &HashMap<UiNodeId, EditorSnapshot>,
        scrollbars: &HashMap<UiNodeId, crate::contracts::ScrollBarSnapshot>,
    ) {
        // Preserve tree order: paint parents before their children.
        let mut pending = Vec::new();

        for id in tree.ordered_roots() {
            pending.push((id, Style::default(), 100, false));
        }

        pending.reverse();

        while let Some((id, parent_style, inherited_keep, inherited_focus)) = pending.pop() {
            let node = tree
                .node(id)
                .expect("layout and rendering visit nodes owned by UiTree");

            // Skip hidden nodes and their entire subtrees.
            if !node.visible {
                continue;
            }

            let Some(_) = rectangles.get(&id) else {
                continue;
            };

            let area =
                super::clipping::visible_area(id, tree, rectangles).intersection(frame.area());

            if area.is_empty() {
                continue;
            }

            // The underlying layers are already painted. Adjust their cell colors while preserving
            // symbols; this Dialog's panel and buttons will be painted afterward.
            if let UiContent::Dialog { backdrop_dim, .. } = node.content {
                Self::dim_underlay(frame, area, backdrop_dim);
            }

            let mut base_style = Self::resolve_style(parent_style, &node.style);
            let focused = inherited_focus || interaction.focused_button == Some(id);
            if focused {
                // Button labels inherit focus without drawing an underline beneath blank cells.
                base_style = base_style.add_modifier(Modifier::BOLD);
            }
            let keep = if matches!(
                &node.content,
                UiContent::Button { .. } | UiContent::DragButton { .. }
            ) {
                if interaction.pressed_button == Some(id) {
                    50
                } else if interaction.hovered_button == Some(id) {
                    80
                } else {
                    inherited_keep
                }
            } else {
                inherited_keep
            };
            // Children inherit original colors and interaction state so dimming does not accumulate.
            let mut style = base_style;
            style.fg = style.fg.map(|color| Self::dim_rgb(color, keep));
            style.bg = style.bg.map(|color| Self::dim_rgb(color, keep));

            // A transparent backdrop must not remove bold styling from underlying text.
            if matches!(
                node.content,
                UiContent::Popup { .. } | UiContent::Dialog { .. }
            ) && !node.style.bold
            {
                style.sub_modifier.remove(Modifier::BOLD);
            }

            // Apply styling to the entire area, including unused space.
            if node.style.background.is_some() {
                frame.render_widget(Clear, area);
            }
            frame.buffer_mut().set_style(area, style);

            match &node.content {
                UiContent::TextInput { .. } => {
                    super::text_inputs::render(
                        frame,
                        area,
                        node,
                        style,
                        interaction.focused_input == Some(id),
                    );
                }
                UiContent::ScrollBar { .. } => {
                    if let Some(snapshot) = scrollbars.get(&id) {
                        let vertical =
                            snapshot.orientation == crate::contracts::ScrollOrientation::Vertical;
                        let track = usize::from(if vertical { area.height } else { area.width });
                        let (start, length) = snapshot.metrics.thumb(track);
                        for index in start..start + length {
                            let thumb = if vertical {
                                Rect::new(area.x, area.y + index as u16, area.width, 1)
                            } else {
                                Rect::new(area.x + index as u16, area.y, 1, area.height)
                            };
                            for y in thumb.y..thumb.bottom() {
                                for x in thumb.x..thumb.right() {
                                    frame.buffer_mut()[(x, y)].set_symbol("█").set_style(style);
                                }
                            }
                        }
                    }
                }
                UiContent::Editor { .. } => {
                    if let Some(snapshot) = editors.get(&id) {
                        let gutter = snapshot.gutter_width.min(area.width.saturating_sub(1));
                        if gutter > 0 {
                            let number_style = style.add_modifier(Modifier::DIM);
                            for row in 0..snapshot.lines.len().min(usize::from(area.height)) {
                                let number = (snapshot.first_line + row).to_string();
                                let digits = usize::from(gutter - 1);
                                let visible = &number[number.len().saturating_sub(digits)..];
                                frame.render_widget(
                                    Paragraph::new(visible)
                                        .style(number_style)
                                        .alignment(Alignment::Right),
                                    Rect::new(area.x, area.y + row as u16, gutter - 1, 1),
                                );
                            }
                        }
                        let text_area =
                            Rect::new(area.x + gutter, area.y, area.width - gutter, area.height);
                        frame.render_widget(
                            Paragraph::new(
                                snapshot
                                    .lines
                                    .iter()
                                    .map(|line| scrolled_line(line, snapshot.scroll_column))
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                            )
                            .style(style),
                            text_area,
                        );
                        for span in &snapshot.decorations {
                            let start = span.start_column.min(area.width);
                            let end = span.end_column.min(area.width);
                            if span.row < area.height && start < end {
                                let color = Self::dim_rgb(Self::color(span.foreground), keep);
                                frame.buffer_mut().set_style(
                                    Rect::new(area.x + start, area.y + span.row, end - start, 1),
                                    Style::default().fg(color),
                                );
                            }
                        }
                        let mut selection_style = Style::default().bg(node
                            .style
                            .selection_background
                            .map(Self::color)
                            .unwrap_or(Color::Rgb(55, 95, 155)));
                        if let Some(color) = node.style.selection_foreground {
                            selection_style = selection_style.fg(Self::color(color));
                        }
                        for span in &snapshot.selection {
                            let start = span.start_column.min(area.width);
                            let end = span.end_column.min(area.width);
                            if span.row < area.height && start < end {
                                frame.buffer_mut().set_style(
                                    Rect::new(area.x + start, area.y + span.row, end - start, 1),
                                    selection_style,
                                );
                            }
                        }
                        if let Some((column, row)) = snapshot.cursor
                            && column < area.width
                            && row < area.height
                        {
                            frame.set_cursor_position((area.x + column, area.y + row));
                        }
                    }
                }
                UiContent::Text { text, wrap } => {
                    let logical = rectangles[&id];
                    let alignment = match node.style.horizontal_align {
                        UiHorizontalAlign::Left => Alignment::Left,
                        UiHorizontalAlign::Center => Alignment::Center,
                        UiHorizontalAlign::Right => Alignment::Right,
                    };
                    let mut paragraph = Paragraph::new(text.as_str())
                        .style(style)
                        .alignment(alignment);

                    if *wrap {
                        paragraph = paragraph.wrap(Wrap { trim: false });
                    }

                    let height = paragraph
                        .line_count(logical.width)
                        .min(usize::from(logical.height)) as u16;
                    let offset = match node.style.vertical_align {
                        UiVerticalAlign::Top => 0,
                        UiVerticalAlign::Center => (logical.height - height) / 2,
                        UiVerticalAlign::Bottom => logical.height - height,
                    };
                    Self::render_clipped_text(
                        frame,
                        paragraph,
                        Rect::new(
                            logical.x,
                            logical.y + offset,
                            logical.width,
                            logical.height - offset,
                        ),
                        area,
                    );
                }

                UiContent::Row
                | UiContent::MaskedRow
                | UiContent::Column
                | UiContent::Button { .. }
                | UiContent::DragButton { .. }
                | UiContent::Popup { .. }
                | UiContent::Dialog { .. } => {
                    // The container is already styled; its children paint the contents.
                }
            }

            // Push children in reverse order so the stack visits them
            // in their original creation order.
            for child in tree.ordered_children(id).into_iter().rev() {
                pending.push((child, base_style, keep, focused));
            }
        }
    }

    fn render_clipped_text(
        frame: &mut Frame<'_>,
        paragraph: Paragraph<'_>,
        logical: Rect,
        clip: Rect,
    ) {
        let visible = logical.intersection(clip);
        if logical == visible {
            frame.render_widget(paragraph, logical);
            return;
        }
        // Render at the original width; clipping must not change text alignment.
        let mut buffer = ratatui::buffer::Buffer::empty(logical);
        for y in visible.y..visible.bottom() {
            for x in visible.x..visible.right() {
                buffer[(x, y)] = frame.buffer_mut()[(x, y)].clone();
            }
        }
        paragraph.render(logical, &mut buffer);
        for y in visible.y..visible.bottom() {
            for x in visible.x..visible.right() {
                let mut cell = buffer[(x, y)].clone();
                if usize::from(x) + cell.symbol().width() > usize::from(visible.right()) {
                    cell.set_symbol(" ");
                }
                frame.buffer_mut()[(x, y)] = cell;
            }
        }
    }

    fn dim_underlay(frame: &mut Frame<'_>, area: Rect, percent: u8) {
        let keep = 100 - u16::from(percent.min(100));
        if keep == 100 {
            return;
        }
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let cell = &mut frame.buffer_mut()[(x, y)];
                // The terminal palette's RGB values are unknown. DIM is an approximate
                // text fallback that does not replace user-defined colors.
                if !matches!(cell.fg, Color::Rgb(..)) {
                    cell.modifier.insert(Modifier::DIM);
                }
                cell.fg = Self::dim_rgb(cell.fg, keep);
                cell.bg = Self::dim_rgb(cell.bg, keep);
            }
        }
    }

    fn dim_rgb(color: Color, keep: u16) -> Color {
        match color {
            Color::Rgb(r, g, b) => Color::Rgb(
                (u16::from(r) * keep / 100) as u8,
                (u16::from(g) * keep / 100) as u8,
                (u16::from(b) * keep / 100) as u8,
            ),
            // The RGB values of user palette entries and terminal colors are unknown.
            other => other,
        }
    }

    fn resolve_style(parent: Style, local: &UiStyle) -> Style {
        let mut style = parent;

        // Unspecified colors inherit from the parent.
        if let Some(color) = local.foreground {
            style = style.fg(Self::color(color));
        }

        if let Some(color) = local.background {
            style = style.bg(Self::color(color));
        }

        // The current bool makes each node responsible for its own bold setting.
        if local.bold {
            style.add_modifier(Modifier::BOLD)
        } else {
            style.remove_modifier(Modifier::BOLD)
        }
    }

    pub(super) fn color(color: UiColor) -> Color {
        match color {
            UiColor::Default => Color::Reset,
            UiColor::Rgb(r, g, b) => Color::Rgb(r, g, b),
            UiColor::Indexed(index) => Color::Indexed(index),
        }
    }
}

// Ratatui accepts a u16 scroll offset. Clip by terminal cells ourselves
// to preserve usize view coordinates and complete Unicode graphemes.
pub(super) fn scrolled_line(text: &str, offset: usize) -> Cow<'_, str> {
    if offset == 0 {
        return Cow::Borrowed(text);
    }
    let mut column = 0;
    for (index, grapheme) in text.grapheme_indices(true) {
        let end = column + UnicodeWidthStr::width(grapheme);
        if end > offset {
            if column < offset {
                // Only the right part of a wide glyph is visible; fill it with spaces.
                return Cow::Owned(" ".repeat(end - offset) + &text[index + grapheme.len()..]);
            }
            return Cow::Borrowed(&text[index..]);
        }
        column = end;
    }
    Cow::Borrowed("")
}
