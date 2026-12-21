use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

use crate::{
    model::{DataStatus, ProfileData},
    theme,
};

pub const WIDTH: u16 = 96;
pub const HEIGHT: u16 = 31;

pub fn draw(profile: &ProfileData) -> Buffer {
    let area = Rect::new(0, 0, WIDTH, HEIGHT);
    let mut buf = Buffer::empty(area);
    let outer = Block::bordered()
        .border_type(BorderType::Thick)
        .title_alignment(Alignment::Left)
        .border_style(Style::default().fg(theme::BLUE))
        .title(Span::styled(
            "  iwasraisedonedm :: profile workspace  ",
            Style::default().fg(theme::PURPLE).bold(),
        ));
    let inner = outer.inner(area);
    outer.render(area, &mut buf);

    let [intro, modules, footer] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .margin(1)
    .areas(inner);

    Paragraph::new(vec![
        Line::default(),
        Line::from(vec![
            Span::styled("$ ", Style::default().fg(theme::GREEN)),
            Span::styled(
                "full stack developer",
                Style::default().fg(theme::FG).bold(),
            ),
            Span::styled(
                "  /  building across the stack",
                Style::default().fg(theme::MUTED),
            ),
        ]),
        Line::from(format!(
            "{} public repos  ·  {} followers  ·  github.com/{}",
            profile.public_repos, profile.followers, profile.login
        ))
        .fg(theme::COMMENT),
    ])
    .render(intro, &mut buf);

    let columns = Layout::horizontal([
        Constraint::Percentage(33),
        Constraint::Percentage(34),
        Constraint::Percentage(33),
    ])
    .spacing(1)
    .areas::<3>(modules);
    for (module, column) in crate::modules::registry().into_iter().zip(columns) {
        module.render(column, &mut buf, profile);
    }

    let source_line = match profile.source_status {
        DataStatus::Live => Line::from(vec![
            Span::styled("● LIVE GITHUB DATA  ", Style::default().fg(theme::GREEN)),
            Span::styled("public API", Style::default().fg(theme::COMMENT)),
        ]),
        DataStatus::Snapshot => Line::from(vec![
            Span::styled("● PROFILE SNAPSHOT  ", Style::default().fg(theme::BLUE)),
            Span::styled("static data", Style::default().fg(theme::COMMENT)),
        ]),
        DataStatus::Unavailable => Line::from(vec![
            Span::styled("○ API UNAVAILABLE  ", Style::default().fg(theme::YELLOW)),
            Span::styled(
                "using profile snapshot",
                Style::default().fg(theme::COMMENT),
            ),
        ]),
    };
    Paragraph::new(vec![
        Line::from("────────────────────────────────────────────────────────────────────────────────────────────").fg(theme::PANEL_BORDER),
        source_line,
    ])
    .render(footer, &mut buf);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_draws_a_profile_snapshot_state() {
        let buffer = draw(&ProfileData::fallback());
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("PROFILE SNAPSHOT"));
    }
}
