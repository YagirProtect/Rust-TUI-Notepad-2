use super::initial_ui::create_initial_ui;
use crate::tui::c_ui_renderer::UiRenderer;
use crate::tui::layout::c_ui_layout_engine::UiLayoutEngine;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

#[test]
fn initial_screen_renders_header_sidebar_center_and_footer() {
    let tree = create_initial_ui().unwrap();
    let mut terminal = Terminal::new(TestBackend::new(60, 18)).unwrap();
    terminal
        .draw(|frame| {
            let rectangles = UiLayoutEngine::new().compute(&tree, frame.area());
            UiRenderer::new().render(frame, &tree, &rectangles);
        })
        .unwrap();

    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "N");
    assert_eq!(buffer[(0, 2)].symbol(), "П");
    assert_eq!(buffer[(20, 2)].symbol(), "Ц");
    assert_eq!(buffer[(0, 17)].symbol(), "E");
    assert_eq!(buffer[(59, 0)].bg, Color::Rgb(30, 80, 150));
    assert_eq!(buffer[(0, 10)].bg, Color::Rgb(36, 44, 58));
    assert_eq!(buffer[(59, 10)].bg, Color::Rgb(24, 28, 36));
    assert_eq!(buffer[(13, 17)].bg, Color::Rgb(220, 170, 40));
}
