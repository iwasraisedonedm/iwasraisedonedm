use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

use super::ProfileModule;
use crate::{model::ProfileData, theme};

pub struct Stack;
pub static STACK: Stack = Stack;

impl ProfileModule for Stack {
    fn id(&self) -> &'static str {
        "stack"
    }
    fn title(&self) -> &'static str {
        "Stack"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, _profile: &ProfileData) {
        let block = Block::bordered()
            .border_type(BorderType::Thick)
            .title_alignment(ratatui::layout::Alignment::Left)
            .border_style(Style::default().fg(theme::PANEL_BORDER))
            .title(Span::styled(
                " 03 / Stack ",
                Style::default().fg(theme::PURPLE).bold(),
            ));
        let inner = block.inner(area);
        block.render(area, buf);

        Paragraph::new(vec![
            Line::default(),
            Line::from(vec![
                Span::styled("UI    ", Style::default().fg(theme::COMMENT)),
                Span::styled("interfaces", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("API   ", Style::default().fg(theme::COMMENT)),
                Span::styled("services", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("DATA  ", Style::default().fg(theme::COMMENT)),
                Span::styled("persistence", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("CLOUD ", Style::default().fg(theme::COMMENT)),
                Span::styled("delivery", Style::default().fg(theme::FG)),
            ]),
            Line::default(),
            Line::from("Ship from idea to user.").fg(theme::MUTED),
            Line::default(),
            Line::from("README links below ↓").fg(theme::GREEN),
        ])
        .render(inner, buf);
    }
}
