use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use ratatui::{buffer::Buffer, style::Color};

const DESKTOP_CELL_W: f32 = 8.5;
const MOBILE_CELL_W: f32 = 9.6;
const DESKTOP_CELL_H: f32 = 18.0;
const MOBILE_CELL_H: f32 = 22.0;
const PAD: f32 = 12.0;
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/JetBrainsMono-Latin.woff2");

pub fn render(buffer: &Buffer) -> String {
    render_with_theme(buffer, false)
}

pub fn render_dark(buffer: &Buffer) -> String {
    render_with_theme(buffer, true)
}

fn render_with_theme(buffer: &Buffer, dark: bool) -> String {
    let mobile = buffer.area.width == 68 && buffer.area.height == 52;
    let cell_w = if mobile {
        MOBILE_CELL_W
    } else {
        DESKTOP_CELL_W
    };
    let cell_h = if mobile {
        MOBILE_CELL_H
    } else {
        DESKTOP_CELL_H
    };
    let font_size = if mobile { 16 } else { 12 };
    let baseline = if mobile { 18.0 } else { 14.0 };
    let width = buffer.area.width as f32 * cell_w + PAD * 2.0;
    let height = buffer.area.height as f32 * cell_h + PAD * 2.0;
    let font = STANDARD.encode(JETBRAINS_MONO);
    let background = if dark { "#1A1B26" } else { "#FFFFFF" };
    let mut svg = String::new();
    let _ = write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.1}" height="{height:.0}" viewBox="0 0 {width:.1} {height:.0}" role="img" aria-labelledby="title desc" font-family="JetBrains Mono,monospace" font-size="{font_size}" font-weight="400" shape-rendering="crispEdges" text-rendering="geometricPrecision"><title id="title">questicles · Nexus Operations profile</title><desc id="desc">Light blue coding dashboard for web development, web design, systems integration, AI agents, workflow engineering, and TUI and ASCII art interests.</desc><defs><style>@font-face{{font-family:'JetBrains Mono';src:url(data:font/woff2;base64,{font}) format('woff2');font-style:normal;font-weight:400;}}</style></defs><rect width="100%" height="100%" rx="12" fill="{background}"/><g transform="translate({PAD} {PAD})">"##
    );

    for y in buffer.area.top()..buffer.area.bottom() {
        for x in buffer.area.left()..buffer.area.right() {
            let cell = &buffer[(x, y)];
            let px = (x - buffer.area.left()) as f32 * cell_w;
            let py = (y - buffer.area.top()) as f32 * cell_h;
            if let Some(rgb) = if dark {
                to_dark_rgb(cell.bg)
            } else {
                to_rgb(cell.bg)
            } {
                let _ = write!(
                    svg,
                    r#"<rect x="{px}" y="{py}" width="{cell_w}" height="{cell_h}" fill="{rgb}"/>"#
                );
            }

            let symbol = cell.symbol();
            if symbol.trim().is_empty() {
                continue;
            }
            let color = if dark {
                to_dark_rgb(cell.fg)
            } else {
                to_rgb(cell.fg)
            }
            .unwrap_or_else(|| if dark { "#C0CAF5" } else { "#1E293B" }.into());
            if draw_terminal_shape(&mut svg, symbol, px, py, cell_w, cell_h, &color) {
                continue;
            }
            let _ = write!(
                svg,
                r#"<text x="{px}" y="{}" fill="{color}">{}</text>"#,
                py + baseline,
                escape(symbol)
            );
        }
    }
    svg.push_str("</g></svg>");
    svg
}

fn to_dark_rgb(color: Color) -> Option<String> {
    Some(match color {
        Color::Reset => return None,
        Color::Rgb(0xFF, 0xFF, 0xFF) => "#1A1B26".into(),
        Color::Rgb(0x93, 0xC5, 0xFD) => "#414868".into(),
        Color::Rgb(0x25, 0x63, 0xEB) => "#7AA2F7".into(),
        Color::Rgb(0x3B, 0x82, 0xF6) => "#BB9AF7".into(),
        Color::Rgb(0x03, 0x69, 0xA1) => "#7DCFFF".into(),
        Color::Rgb(0x16, 0x65, 0x34) => "#9ECE6A".into(),
        Color::Rgb(0x92, 0x4D, 0x0E) => "#E0AF68".into(),
        Color::Rgb(0xB9, 0x1C, 0x1C) => "#F7768E".into(),
        Color::Rgb(0x1E, 0x29, 0x3B) => "#C0CAF5".into(),
        Color::Rgb(0x47, 0x55, 0x69) => "#9AA5CE".into(),
        Color::Rgb(0x64, 0x74, 0x8B) => "#565F89".into(),
        other => return to_rgb(other),
    })
}

fn draw_terminal_shape(
    svg: &mut String,
    symbol: &str,
    x: f32,
    y: f32,
    cell_w: f32,
    cell_h: f32,
    color: &str,
) -> bool {
    let center_x = x + cell_w / 2.0;
    let center_y = y + cell_h / 2.0;
    let edge_x = x + cell_w;
    let edge_y = y + cell_h;
    let path = match symbol {
        "─" | "━" => format!("M{x} {center_y}H{edge_x}"),
        "│" | "┃" => format!("M{center_x} {y}V{edge_y}"),
        "╭" | "┏" => format!("M{center_x} {center_y}V{edge_y}M{center_x} {center_y}H{edge_x}"),
        "╮" | "┓" => format!("M{x} {center_y}H{center_x}M{center_x} {center_y}V{edge_y}"),
        "╰" | "┗" => format!("M{center_x} {y}V{center_y}M{center_x} {center_y}H{edge_x}"),
        "╯" | "┛" => format!("M{x} {center_y}H{center_x}M{center_x} {center_y}V{y}"),
        "●" => {
            let _ = write!(
                svg,
                r#"<circle cx="{center_x}" cy="{center_y}" r="2.5" fill="{color}"/>"#
            );
            return true;
        }
        "○" => {
            let _ = write!(
                svg,
                r#"<circle cx="{center_x}" cy="{center_y}" r="2.5" fill="none" stroke="{color}" stroke-width="1.2"/>"#
            );
            return true;
        }
        _ => return false,
    };
    let _ = write!(
        svg,
        r#"<path d="{path}" fill="none" stroke="{color}" stroke-width="1.8" stroke-linecap="square"/>"#
    );
    true
}

fn escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn to_rgb(color: Color) -> Option<String> {
    Some(match color {
        Color::Reset => return None,
        Color::Black => "#1E293B".into(),
        Color::Red => "#B91C1C".into(),
        Color::Green => "#166534".into(),
        Color::Yellow => "#924D0E".into(),
        Color::Blue => "#2563EB".into(),
        Color::Magenta => "#3B82F6".into(),
        Color::Cyan => "#0369A1".into(),
        Color::Gray => "#475569".into(),
        Color::DarkGray => "#64748B".into(),
        Color::White => "#1E293B".into(),
        Color::Rgb(r, g, b) => format!("#{r:02X}{g:02X}{b:02X}"),
        _ => "#1E293B".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use ratatui::{buffer::Buffer, layout::Rect, style::Style};

    #[test]
    fn emits_jetbrains_mono_svg_and_escapes_markup() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
        buffer.set_string(0, 0, "A<&", Style::default().fg(Color::White));
        let svg = render(&buffer);
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains("font-family=\"JetBrains Mono,monospace\""));
        assert!(svg.contains("data:font/woff2;base64,"));
        assert!(svg.contains("font-weight=\"400\""));
        assert!(!svg.contains("font-weight=\"700\""));
        assert!(svg.contains("fill=\"#FFFFFF\""));
        assert!(svg.contains("&lt;"));
        assert!(svg.contains("&amp;"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn dark_svg_uses_tokyo_night_background_and_accents() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
        buffer.set_string(0, 0, "Blue", Style::default().fg(theme::BLUE));
        let svg = render_dark(&buffer);
        assert!(svg.contains("fill=\"#1A1B26\""));
        assert!(svg.contains("fill=\"#7AA2F7\""));
    }

    #[test]
    fn mobile_svg_uses_a_narrow_viewport_and_larger_type() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 68, 52));
        buffer.set_string(0, 0, "Mobile", Style::default().fg(Color::White));
        let svg = render(&buffer);
        assert!(svg.contains("width=\"676.8\" height=\"1168\""));
        assert!(svg.contains("font-size=\"16\""));
    }

    #[test]
    fn draws_terminal_borders_as_pixel_paths() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
        buffer.set_string(0, 0, "─", Style::default().fg(theme::BLUE));
        let svg = render(&buffer);
        assert!(svg.contains("<path d=\"M0 9H8.5\""));
    }

    #[test]
    fn draws_thick_frame_glyphs_toward_their_matching_edges() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 2));
        buffer.set_string(0, 0, "┏┓", Style::default().fg(theme::BLUE));
        buffer.set_string(0, 1, "┗┛", Style::default().fg(theme::BLUE));
        let svg = render(&buffer);
        assert!(svg.contains("d=\"M4.25 9V18M4.25 9H8.5\""));
        assert!(svg.contains("d=\"M8.5 9H12.75M12.75 9V18\""));
        assert!(svg.contains("d=\"M4.25 18V27M4.25 27H8.5\""));
        assert!(svg.contains("d=\"M8.5 27H12.75M12.75 27V18\""));
        assert!(!svg.contains("<text x=\"0\""));
    }
}
