use crate::contracts::{UiContent, UiNode};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

fn location(text: &str, position: usize) -> (usize, usize) {
    let mut remaining = position;
    for (line, text) in text.split('\n').enumerate() {
        let length = text.chars().count();
        if remaining <= length {
            return (line, remaining);
        }
        remaining -= length + 1;
    }
    (0, 0)
}

fn cells(text: &str, characters: usize) -> usize {
    let prefix: String = text.chars().take(characters).collect();
    prefix.graphemes(true).fold(0, |column, grapheme| {
        column
            + if grapheme == "\t" {
                4 - column % 4
            } else {
                UnicodeWidthStr::width(grapheme)
            }
    })
}

fn expanded(text: &str) -> String {
    let mut result = String::new();
    let mut column = 0;
    for grapheme in text.graphemes(true) {
        if grapheme == "\t" {
            let width = 4 - column % 4;
            result.push_str(&" ".repeat(width));
            column += width;
        } else {
            result.push_str(grapheme);
            column += UnicodeWidthStr::width(grapheme);
        }
    }
    result
}

// Derive both scroll offsets from the caret; no separate viewport state is needed.
fn scroll(text: &str, cursor: usize, area: Rect, focused: bool) -> (usize, usize) {
    if !focused {
        return (0, 0);
    }
    let (line, character) = location(text, cursor);
    let column = cells(text.split('\n').nth(line).unwrap_or(""), character);
    (
        line.saturating_sub(usize::from(area.height.saturating_sub(1))),
        column.saturating_sub(usize::from(area.width.saturating_sub(1))),
    )
}

pub(super) fn cursor_at(content: &UiContent, area: Rect, x: u16, y: u16, focused: bool) -> usize {
    let UiContent::TextInput { text, cursor, .. } = content else {
        return 0;
    };
    let (first_line, first_column) = scroll(text, *cursor, area, focused);
    let target_line = first_line + usize::from(y.min(area.height.saturating_sub(1)));
    let target_column = first_column + usize::from(x);
    let mut position = 0;
    for (index, line) in text.split('\n').enumerate() {
        if index == target_line {
            let mut column = 0;
            for grapheme in line.graphemes(true) {
                let width = if grapheme == "\t" {
                    4 - column % 4
                } else {
                    UnicodeWidthStr::width(grapheme)
                };
                if target_column < column + width {
                    return position;
                }
                column += width;
                position += grapheme.chars().count();
            }
            return position;
        }
        position += line.chars().count() + 1;
    }
    text.chars().count()
}

pub(super) fn render(
    frame: &mut Frame<'_>,
    area: Rect,
    node: &UiNode,
    style: Style,
    focused: bool,
) {
    let UiContent::TextInput {
        text,
        cursor,
        anchor,
    } = &node.content
    else {
        return;
    };
    if area.is_empty() {
        return;
    }
    let (first_line, first_column) = scroll(text, *cursor, area, focused);
    let selection = Style::default()
        .bg(node
            .style
            .selection_background
            .map(super::c_ui_renderer::UiRenderer::color)
            .unwrap_or(Color::Rgb(55, 95, 155)))
        .fg(node
            .style
            .selection_foreground
            .map(super::c_ui_renderer::UiRenderer::color)
            .unwrap_or(Color::White));
    let selected = (*cursor).min(*anchor)..(*cursor).max(*anchor);
    let mut start = 0;
    for (line_index, line) in text.split('\n').enumerate() {
        let length = line.chars().count();
        if line_index >= first_line && line_index - first_line < usize::from(area.height) {
            let row = area.y + (line_index - first_line) as u16;
            let expanded = expanded(line);
            frame.render_widget(
                Paragraph::new(super::c_ui_renderer::scrolled_line(&expanded, first_column))
                    .style(style),
                Rect::new(area.x, row, area.width, 1),
            );
            if focused && selected.start < start + length + 1 && selected.end > start {
                let first = selected.start.saturating_sub(start).min(length);
                let last = selected.end.saturating_sub(start).min(length);
                let left = cells(line, first)
                    .saturating_sub(first_column)
                    .min(usize::from(area.width)) as u16;
                // A selected line break occupies the cell after the final character.
                let right = (cells(line, last) + usize::from(selected.end > start + length))
                    .saturating_sub(first_column)
                    .min(usize::from(area.width)) as u16;
                if right > left {
                    frame
                        .buffer_mut()
                        .set_style(Rect::new(area.x + left, row, right - left, 1), selection);
                }
            }
        }
        start += length + 1;
    }
    if focused {
        let (line, character) = location(text, *cursor);
        let column = cells(text.split('\n').nth(line).unwrap_or(""), character);
        let x = column
            .saturating_sub(first_column)
            .min(usize::from(area.width - 1)) as u16;
        let y = line
            .saturating_sub(first_line)
            .min(usize::from(area.height - 1)) as u16;
        frame.set_cursor_position((area.x + x, area.y + y));
    }
}
