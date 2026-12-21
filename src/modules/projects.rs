use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget, Wrap},
};

use super::ProfileModule;
use crate::{model::ProfileData, theme};

pub struct Projects;
pub static PROJECTS: Projects = Projects;

impl ProfileModule for Projects {
    fn id(&self) -> &'static str {
        "projects"
    }
    fn title(&self) -> &'static str {
        "Projects"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, profile: &ProfileData) {
        let block = Block::bordered()
            .border_type(BorderType::Thick)
            .title_alignment(ratatui::layout::Alignment::Left)
            .border_style(Style::default().fg(theme::PANEL_BORDER))
            .title(Span::styled(
                " 02 / Projects ",
                Style::default().fg(theme::PURPLE).bold(),
            ));
        let inner = block.inner(area);
        block.render(area, buf);

        let repo = &profile.featured_repo;
        let description = repo
            .description
            .as_deref()
            .filter(|value| !value.eq_ignore_ascii_case(&repo.name))
            .unwrap_or("Pay · Transfer · Manage · Track");
        let language = repo.language.as_deref().unwrap_or("—");
        let demo_host = repo
            .homepage
            .as_deref()
            .and_then(|url| url.strip_prefix("https://"))
            .unwrap_or("payram-six.vercel.app");
        Paragraph::new(vec![
            Line::default(),
            Line::from(repo.name.as_str()).bold().fg(theme::GREEN),
            Line::default(),
            Line::from(description).fg(theme::FG),
            Line::default(),
            Line::from(vec![
                Span::styled("LANG ", Style::default().fg(theme::COMMENT)),
                Span::styled(language, Style::default().fg(theme::YELLOW)),
            ]),
            Line::from(vec![
                Span::styled("* ", Style::default().fg(theme::YELLOW)),
                Span::styled(repo.stars.to_string(), Style::default().fg(theme::FG)),
            ]),
            Line::default(),
            Line::from("LIVE DEMO").fg(theme::COMMENT),
            Line::from(demo_host).fg(theme::GREEN),
            Line::default(),
            Line::from("SOURCE").fg(theme::COMMENT),
            Line::from("github.com/").fg(theme::BLUE),
            Line::from(format!("iwasraisedonedm/{}", repo.name)).fg(theme::BLUE),
        ])
        .wrap(Wrap { trim: true })
        .render(inner, buf);
    }
}
