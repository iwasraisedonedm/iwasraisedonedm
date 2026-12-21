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
            Line::default(),
            Line::from(vec![
                Span::styled("WORKFLOWS  ", Style::default().fg(theme::YELLOW).bold()),
                Span::styled("optimization · automation", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("AGENTS     ", Style::default().fg(theme::GREEN).bold()),
                Span::styled("agent engineering", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("PROMPTS    ", Style::default().fg(theme::PURPLE).bold()),
                Span::styled("prompt engineering", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("CONTEXT    ", Style::default().fg(theme::CYAN).bold()),
                Span::styled("context engineering", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("WEB DEV    ", Style::default().fg(theme::BLUE).bold()),
                Span::styled("web development", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("WEB DESIGN ", Style::default().fg(theme::YELLOW).bold()),
                Span::styled("interfaces · UX", Style::default().fg(theme::FG)),
            ]),
            Line::from(vec![
                Span::styled("INTERESTS  ", Style::default().fg(theme::GREEN).bold()),
                Span::styled("TUI · ASCII art", Style::default().fg(theme::FG)),
            ]),
        ])
        .render(inner, buf);
    }
}
