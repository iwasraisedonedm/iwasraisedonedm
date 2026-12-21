use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use super::{ProfileModule, panel};
use crate::{model::ProfileData, theme};

pub struct Systems;
pub static SYSTEMS: Systems = Systems;

impl ProfileModule for Systems {
    fn id(&self) -> &'static str {
        "systems"
    }
    fn title(&self) -> &'static str {
        "Backend + Systems"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, _profile: &ProfileData) {
        let inner = panel("04 / Backend + Systems", area, buf);
        Paragraph::new(vec![
            Line::default(),
            stack_line("LANG  ", "Rust · Go · Python"),
            stack_line("API   ", "FastAPI · Node.js"),
            stack_line("DATA  ", "PostgreSQL · SQL"),
            stack_line("OPS   ", "Docker"),
            stack_line("BUILD ", "systems integration"),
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
