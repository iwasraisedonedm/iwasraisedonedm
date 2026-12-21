use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

use super::ProfileModule;
use crate::{model::ProfileData, theme};

pub struct About;
pub static ABOUT: About = About;

impl ProfileModule for About {
    fn id(&self) -> &'static str {
        "about"
    }
    fn title(&self) -> &'static str {
        "About"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, profile: &ProfileData) {
        let inner = panel("01 / About", area, buf);
        Paragraph::new(vec![
            Line::default(),
            Line::from("FULL STACK DEVELOPER").bold().fg(theme::PURPLE),
            Line::default(),
            Line::from("I build across the stack:").fg(theme::FG),
            Line::from("interfaces, APIs, data,").fg(theme::FG),
            Line::from("and delivery.").fg(theme::FG),
            Line::default(),
            Line::from(vec![
                Span::styled("$ whoami ", Style::default().fg(theme::COMMENT)),
                Span::styled(
                    format!("@{}", profile.login),
                    Style::default().fg(theme::GREEN).bold(),
                ),
            ]),
            Line::from("Curious about software").fg(theme::MUTED),
            Line::from("and dependable systems.").fg(theme::MUTED),
        ])
        .render(inner, buf);
    }
}

fn panel(title: &'static str, area: Rect, buf: &mut Buffer) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Thick)
        .title_alignment(ratatui::layout::Alignment::Left)
        .border_style(Style::default().fg(theme::PANEL_BORDER))
        .title(Span::styled(
            format!("  {title} "),
            Style::default().fg(theme::PURPLE).bold(),
        ));
    let inner = block.inner(area);
    block.render(area, buf);
    inner
}
