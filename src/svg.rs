use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use ratatui::{buffer::Buffer, style::Color};

use crate::theme;

const DESKTOP_CELL_W: f32 = 8.5;
const MOBILE_CELL_W: f32 = 9.6;
const DESKTOP_CELL_H: f32 = 18.0;
const MOBILE_CELL_H: f32 = 22.0;
const PAD: f32 = 12.0;
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/JetBrainsMono-Latin.woff2");

pub fn render(buffer: &Buffer) -> String {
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
    let background = to_rgb(theme::BG).unwrap_or_else(|| "#1A1B26".into());
    let mut svg = String::new();
    let _ = write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.1}" height="{height:.0}" viewBox="0 0 {width:.1} {height:.0}" role="img" aria-labelledby="title desc" font-family="JetBrains Mono,monospace" font-size="{font_size}" font-weight="400" shape-rendering="crispEdges" text-rendering="geometricPrecision"><title id="title">questicles · Nexus Operations profile</title><desc id="desc">Tokyo Night coding dashboard for web development, web design, systems integration, AI agents, workflow engineering, and TUI and ASCII art interests.</desc><defs><style>@font-face{{font-family:'JetBrains Mono';src:url(data:font/woff2;base64,{font}) format('woff2');font-style:normal;font-weight:400;}}</style></defs><rect width="100%" height="100%" rx="12" fill="{background}"/><g transform="translate({PAD} {PAD})">"##
    );

    for y in buffer.area.top()..buffer.area.bottom() {
        for x in buffer.area.left()..buffer.area.right() {
            let cell = &buffer[(x, y)];
            let px = (x - buffer.area.left()) as f32 * cell_w;
            let py = (y - buffer.area.top()) as f32 * cell_h;
            if let Some(rgb) = to_rgb(cell.bg) {
                let _ = write!(
                    svg,
                    r#"<rect x="{px}" y="{py}" width="{cell_w}" height="{cell_h}" fill="{rgb}"/>"#
                );
            }

            let symbol = cell.symbol();
            if symbol.trim().is_empty() {
                continue;
            }
            let color = to_rgb(cell.fg).unwrap_or_else(|| "#C0CAF5".into());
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
        "╭" | "┏" => format!("M{center_x} {center_y}V{edge_y}H{edge_x}"),
        "╮" | "┓" => format!("M{x} {center_y}H{center_x}V{edge_y}"),
        "╰" | "┗" => format!("M{center_x} {y}V{center_y}H{edge_x}"),
        "╯" | "┛" => format!("M{x} {center_y}H{center_x}V{y}"),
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
        Color::Black => "#1A1B26".into(),
        Color::Red => "#F7768E".into(),
        Color::Green => "#9ECE6A".into(),
        Color::Yellow => "#E0AF68".into(),
        Color::Blue => "#7AA2F7".into(),
        Color::Magenta => "#BB9AF7".into(),
        Color::Cyan => "#7DCFFF".into(),
        Color::Gray => "#9AA5CE".into(),
        Color::DarkGray => "#565F89".into(),
        Color::White => "#C0CAF5".into(),
        Color::Rgb(r, g, b) => format!("#{r:02X}{g:02X}{b:02X}"),
        _ => "#C0CAF5".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(svg.contains("fill=\"#1A1B26\""));
        assert!(svg.contains("&lt;"));
        assert!(svg.contains("&amp;"));
        assert!(svg.contains("</svg>"));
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
        assert!(svg.contains("d=\"M4.25 9V18H8.5\""));
        assert!(svg.contains("d=\"M8.5 9H12.75V18\""));
        assert!(svg.contains("d=\"M4.25 18V27H8.5\""));
        assert!(svg.contains("d=\"M8.5 27H12.75V18\""));
        assert!(!svg.contains("<text x=\"0\""));
    }
}
