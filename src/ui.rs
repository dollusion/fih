use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Paragraph, Widget},
};

use crate::app::App;

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered().border_type(BorderType::Rounded);

        let text = vec![
            Line::from("This is fih!").bold(),
            Line::from("Press Ctrl-C to quit"),
        ];

        let inner = block
            .inner(area)
            .centered_vertically(Constraint::Length(text.len() as u16));
        block.render(area, buf);

        let paragraph = Paragraph::new(text).centered();

        paragraph.render(inner, buf);
    }
}
