mod focus;
mod frontend;
mod identity;
mod systems;

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Style,
    text::Span,
    widgets::{Block, BorderType, Widget},
};

use crate::model::ProfileData;

pub trait ProfileModule {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn render(&self, area: Rect, buf: &mut Buffer, profile: &ProfileData);
}

pub(super) fn panel(title: &'static str, area: Rect, buf: &mut Buffer) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Thick)
        .title_alignment(Alignment::Left)
        .border_style(Style::default().fg(crate::theme::PANEL_BORDER))
        .title(Span::styled(
            format!("        {title} "),
            Style::default().fg(crate::theme::PURPLE).bold(),
        ));
    let inner = block.inner(area);
    block.render(area, buf);
    inner
}

pub fn registry() -> [&'static dyn ProfileModule; 4] {
    [
        &identity::IDENTITY,
        &focus::FOCUS,
        &frontend::FRONTEND,
        &systems::SYSTEMS,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_unique_ids_and_titles() {
        let modules = registry();
        let ids: Vec<_> = modules.iter().map(|module| module.id()).collect();
        let titles: Vec<_> = modules.iter().map(|module| module.title()).collect();
        assert_eq!(ids, ["identity", "focus", "frontend", "systems"]);
        assert_eq!(
            titles,
            ["Identity", "Specialties", "Frontend", "Backend + Systems"]
        );
    }
}
