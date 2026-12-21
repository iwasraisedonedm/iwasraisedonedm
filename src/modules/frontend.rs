use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use super::{ProfileModule, panel};
use crate::{model::ProfileData, theme};

pub struct Frontend;
pub static FRONTEND: Frontend = Frontend;

impl ProfileModule for Frontend {
    fn id(&self) -> &'static str {
        "frontend"
    }
    fn title(&self) -> &'static str {
        "Frontend"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, _profile: &ProfileData) {
        let inner = panel("03 / Frontend", area, buf);
        Paragraph::new(vec![
            Line::default(),
            stack_line("LANG ", "TypeScript · JavaScript"),
            stack_line("UI   ", "React · Next.js"),
            stack_line("META ", "Astro · TanStack"),
            stack_line("WEB  ", "HTML · CSS · Tailwind CSS"),
        ])
        .render(inner, buf);
    }
}

fn stack_line(label: &'static str, value: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(label, Style::default().fg(theme::COMMENT)),
        Span::styled(value, Style::default().fg(theme::FG)),
    ])
}
