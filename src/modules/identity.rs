use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use super::{ProfileModule, panel};
use crate::{model::ProfileData, theme};

pub struct Identity;
pub static IDENTITY: Identity = Identity;

impl ProfileModule for Identity {
    fn id(&self) -> &'static str {
        "identity"
    }
    fn title(&self) -> &'static str {
        "Identity"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, _profile: &ProfileData) {
        let inner = panel("01 / Identity", area, buf);
        Paragraph::new(vec![
            Line::default(),
            Line::from(vec![
                Span::styled("[ USER ] ", Style::default().fg(theme::COMMENT)),
                Span::styled("questicles", Style::default().fg(theme::GREEN).bold()),
            ]),
            Line::from("github.com/iwasraisedonedm").fg(theme::BLUE),
            Line::default(),
            Line::from(vec![
                Span::styled("[ ORG  ] ", Style::default().fg(theme::COMMENT)),
                Span::styled("Nexus Operations", Style::default().fg(theme::CYAN).bold()),
            ]),
            Line::from("github.com/nexusoperations").fg(theme::BLUE),
            Line::from("nexusoperations.tech").fg(theme::MUTED),
        ])
        .render(inner, buf);
    }
}
