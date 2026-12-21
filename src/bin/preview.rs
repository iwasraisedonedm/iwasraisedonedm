use std::{fs, path::Path};

use readme_tui_profile::{model::ProfileData, svg, ui};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut profile = ProfileData::fallback();
    if let Ok(json) = fs::read_to_string("profile.json") {
        profile = serde_json::from_str(&json)?;
    }
    let output = svg::render(&ui::draw(&profile));
    let mobile_output = svg::render(&ui::draw_mobile(&profile));
    fs::create_dir_all("preview")?;
    fs::write(Path::new("preview/profile.svg"), output)?;
    fs::write(Path::new("preview/profile-mobile.svg"), mobile_output)?;
    println!("Wrote desktop and mobile profile previews");
    Ok(())
}
