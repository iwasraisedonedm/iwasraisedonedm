use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use super::{ProfileModule, panel};
use crate::{model::ProfileData, theme};

pub struct Focus;
pub static FOCUS: Focus = Focus;

impl ProfileModule for Focus {
    fn id(&self) -> &'static str {
        "focus"
    }
    fn title(&self) -> &'static str {
        "Specialties"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, _profile: &ProfileData) {
        let inner = panel("02 / Specialties", area, buf);
        Paragraph::new(vec![
            Line::default(),
            Line::from(vec![
                Span::styled("FULL STACK  ", Style::default().fg(theme::PURPLE).bold()),
                Span::styled("frontend / backend", Style::default().fg(theme::FG)),
            ]),
            Line::default(),
            Line::from("SYSTEMS INTEGRATION").fg(theme::CYAN).bold(),
            Line::from("APIs · services · delivery").fg(theme::MUTED),
            Line::default(),
            Line::from(vec![
                Span::styled("AI AGENTS  ", Style::default().fg(theme::YELLOW).bold()),
                Span::styled("workflow / automation", Style::default().fg(theme::FG)),
            ]),
        ])
        .render(inner, buf);
    }
}
