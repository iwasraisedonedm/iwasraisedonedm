mod about;
mod projects;
mod stack;

use ratatui::{buffer::Buffer, layout::Rect};

use crate::model::ProfileData;

pub trait ProfileModule {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn render(&self, area: Rect, buf: &mut Buffer, profile: &ProfileData);
}

pub fn registry() -> [&'static dyn ProfileModule; 3] {
    [&about::ABOUT, &projects::PROJECTS, &stack::STACK]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_unique_ids_and_titles() {
        let modules = registry();
        let ids: Vec<_> = modules.iter().map(|module| module.id()).collect();
        let titles: Vec<_> = modules.iter().map(|module| module.title()).collect();
        assert_eq!(ids, ["about", "projects", "stack"]);
        assert_eq!(titles, ["About", "Projects", "Stack"]);
    }
}
