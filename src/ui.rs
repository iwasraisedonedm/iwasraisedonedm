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

pub const WIDTH: u16 = 112;
pub const HEIGHT: u16 = 35;
const MOBILE_WIDTH: u16 = 68;
const MOBILE_HEIGHT: u16 = 52;

pub fn draw(profile: &ProfileData) -> Buffer {
    draw_layout(profile, false)
}

pub fn draw_mobile(profile: &ProfileData) -> Buffer {
    draw_layout(profile, true)
}

fn draw_layout(profile: &ProfileData, mobile: bool) -> Buffer {
    let (width, height) = if mobile {
        (MOBILE_WIDTH, MOBILE_HEIGHT)
    } else {
        (WIDTH, HEIGHT)
    };
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    let outer = Block::bordered()
        .border_type(BorderType::Thick)
        .title_alignment(Alignment::Left)
        .border_style(Style::default().fg(theme::BLUE))
        .title(Span::styled(
            "        QUESTICLES :: NEXUS OPERATIONS WORKSPACE  ",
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

    let intro_lines = if mobile {
        vec![
            Line::from(vec![
                Span::styled("$ ", Style::default().fg(theme::GREEN)),
                Span::styled("full stack developer", Style::default().fg(theme::FG)),
            ]),
            Line::from("web development · web design").fg(theme::MUTED),
            Line::from("systems integration · AI agents").fg(theme::CYAN),
            Line::from("workflow optimization · automation").fg(theme::CYAN),
            Line::from(format!(
                "{} repos · {} followers · github.com/{}",
                profile.public_repos, profile.followers, profile.login
            ))
            .fg(theme::COMMENT),
        ]
    } else {
        vec![
            Line::default(),
            Line::from(vec![
                Span::styled("$ ", Style::default().fg(theme::GREEN)),
                Span::styled("full stack developer", Style::default().fg(theme::FG)),
                Span::styled(
                    "  /  web development · web design · systems integration",
                    Style::default().fg(theme::MUTED),
                ),
            ]),
            Line::from("AI agents  ·  workflow optimization · automation").fg(theme::CYAN),
            Line::from(format!(
                "{} public repos  ·  {} followers  ·  github.com/{}",
                profile.public_repos, profile.followers, profile.login
            ))
            .fg(theme::COMMENT),
        ]
    };
    Paragraph::new(intro_lines).render(intro, &mut buf);

    if mobile {
        let panels = Layout::vertical([
            Constraint::Length(9),
            Constraint::Length(14),
            Constraint::Length(7),
            Constraint::Length(8),
        ])
        .spacing(1)
        .areas::<4>(modules);
        for (module, panel) in crate::modules::registry().into_iter().zip(panels) {
            module.render(panel, &mut buf, profile);
        }
    } else {
        let [_, left, right, _] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(42),
            Constraint::Length(42),
            Constraint::Fill(1),
        ])
        .spacing(1)
        .areas::<4>(modules);
        let left_panels = Layout::vertical([
            Constraint::Length(9),
            Constraint::Length(7),
            Constraint::Fill(1),
        ])
        .spacing(1)
        .areas::<3>(left);
        let right_panels = Layout::vertical([
            Constraint::Length(14),
            Constraint::Length(8),
            Constraint::Fill(1),
        ])
        .spacing(1)
        .areas::<3>(right);
        let panels = [
            left_panels[0],
            right_panels[0],
            left_panels[1],
            right_panels[1],
        ];
        for (module, panel) in crate::modules::registry().into_iter().zip(panels) {
            module.render(panel, &mut buf, profile);
        }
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
    let footer_lines = if mobile {
        vec![
            Line::from("github.com/iwasraisedonedm · github.com/nexusoperations")
                .fg(theme::COMMENT),
            source_line,
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("WORKSPACE  ", Style::default().fg(theme::COMMENT)),
                Span::styled(
                    "github.com/iwasraisedonedm",
                    Style::default().fg(theme::BLUE),
                ),
                Span::styled(
                    "  ·  github.com/nexusoperations",
                    Style::default().fg(theme::CYAN),
                ),
            ]),
            source_line,
        ]
    };
    Paragraph::new(footer_lines).render(footer, &mut buf);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_panels_are_narrow_enough_to_wrap_their_content() {
        let buffer = draw(&ProfileData::fallback());
        let title_y = (0..buffer.area.height)
            .find(|&y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    .contains("01 / Identity")
            })
            .unwrap();
        let left = (0..buffer.area.width)
            .find(|&x| buffer[(x, title_y)].symbol() == "┏")
            .unwrap();
        let right = (0..buffer.area.width)
            .find(|&x| buffer[(x, title_y)].symbol() == "┓")
            .unwrap();
        assert_eq!(right - left + 1, 42);
    }

    #[test]
    fn desktop_identity_border_fits_its_content() {
        let buffer = draw(&ProfileData::fallback());
        let title_y = (0..buffer.area.height)
            .find(|&y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    .contains("01 / Identity")
            })
            .unwrap();
        let left = (0..buffer.area.width)
            .find(|&x| buffer[(x, title_y)].symbol() == "┏")
            .unwrap();
        let bottom_y = (title_y + 1..buffer.area.height)
            .find(|&y| buffer[(left, y)].symbol() == "┗")
            .unwrap();
        assert_eq!(bottom_y - title_y, 8);
    }

    #[test]
    fn desktop_panels_fit_all_specialties_content_inside_their_borders() {
        let buffer = draw(&ProfileData::fallback());
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("INTERESTS"));
        assert!(text.contains("TUI · ASCII art"));
    }

    #[test]
    fn fallback_draws_a_profile_snapshot_state() {
        let buffer = draw(&ProfileData::fallback());
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("PROFILE SNAPSHOT"));
    }
}
