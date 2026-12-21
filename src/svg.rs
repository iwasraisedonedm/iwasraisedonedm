use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier},
};

use crate::theme;

const CELL_W: f32 = 8.5;
const CELL_H: f32 = 18.0;
const PAD: f32 = 12.0;
const TINY5: &[u8] = include_bytes!("../assets/Tiny5-Latin.woff2");

pub fn render(buffer: &Buffer) -> String {
    let width = buffer.area.width as f32 * CELL_W + PAD * 2.0;
    let height = buffer.area.height as f32 * CELL_H + PAD * 2.0;
    let font = STANDARD.encode(TINY5);
    let background = to_rgb(theme::BG).unwrap_or_else(|| "#1A1B26".into());
    let mut svg = String::new();
    let _ = write!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-labelledby="title desc" font-family="Tiny5,monospace" font-size="11" shape-rendering="crispEdges" text-rendering="geometricPrecision"><title id="title">iwasraisedonedm GitHub profile console</title><desc id="desc">A Tokyo Night terminal dashboard with about, projects, and stack panels.</desc><defs><style>@font-face{{font-family:Tiny5;src:url(data:font/woff2;base64,{font}) format('woff2');font-style:normal;font-weight:400;}}</style></defs><rect width="100%" height="100%" rx="12" fill="{background}"/><g transform="translate({PAD} {PAD})">"##
    );

    for y in buffer.area.top()..buffer.area.bottom() {
        for x in buffer.area.left()..buffer.area.right() {
            let cell = &buffer[(x, y)];
            let px = (x - buffer.area.left()) as f32 * CELL_W;
            let py = (y - buffer.area.top()) as f32 * CELL_H;
            if let Some(rgb) = to_rgb(cell.bg) {
                let _ = write!(
                    svg,
                    r#"<rect x="{px}" y="{py}" width="{CELL_W}" height="{CELL_H}" fill="{rgb}"/>"#
                );
            }

            let symbol = cell.symbol();
            if symbol.trim().is_empty() {
                continue;
            }
            let color = to_rgb(cell.fg).unwrap_or_else(|| "#C0CAF5".into());
            if draw_terminal_shape(&mut svg, symbol, px, py, &color) {
                continue;
            }
            let weight = if cell.modifier.contains(Modifier::BOLD) {
                " font-weight=\"700\""
            } else {
                ""
            };
            let _ = write!(
                svg,
                r#"<text x="{px}" y="{}" fill="{color}"{weight}>{}</text>"#,
                py + 13.0,
                escape(symbol)
            );
        }
    }
    svg.push_str("</g></svg>");
    svg
}

fn draw_terminal_shape(svg: &mut String, symbol: &str, x: f32, y: f32, color: &str) -> bool {
    let center_x = x + CELL_W / 2.0;
    let center_y = y + CELL_H / 2.0;
    let edge_x = x + CELL_W;
    let edge_y = y + CELL_H;
    let path = match symbol {
        "─" | "━" => format!("M{x} {center_y}H{edge_x}"),
        "│" | "┃" => format!("M{center_x} {y}V{edge_y}"),
        "╭" => format!("M{center_x} {edge_y}V{center_y}H{edge_x}"),
        "╮" => format!("M{x} {center_y}H{center_x}V{edge_y}"),
        "╰" => format!("M{center_x} {y}V{center_y}H{edge_x}"),
        "╯" => format!("M{x} {center_y}H{center_x}V{y}"),
        "┏" => format!("M{center_x} {edge_y}V{center_y}H{edge_x}"),
        "┓" => format!("M{x} {center_y}H{center_x}V{edge_y}"),
        "┗" => format!("M{center_x} {y}V{center_y}H{edge_x}"),
        "┛" => format!("M{x} {center_y}H{center_x}V{y}"),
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
    fn emits_tiny5_svg_and_escapes_markup() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
        buffer.set_string(0, 0, "A<&", Style::default().fg(Color::White));
        let svg = render(&buffer);
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains("font-family=\"Tiny5,monospace\""));
        assert!(svg.contains("data:font/woff2;base64,"));
        assert!(svg.contains("fill=\"#1A1B26\""));
        assert!(svg.contains("&lt;"));
        assert!(svg.contains("&amp;"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn draws_terminal_borders_as_pixel_paths() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
        buffer.set_string(0, 0, "─", Style::default().fg(theme::BLUE));
        let svg = render(&buffer);
        assert!(svg.contains("<path d=\"M0 9H8.5\""));
    }

    #[test]
    fn draws_thick_frame_glyphs_without_a_system_font() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 1));
        buffer.set_string(0, 0, "┏━┓", Style::default().fg(theme::BLUE));
        let svg = render(&buffer);
        assert_eq!(svg.matches("<path ").count(), 3);
        assert!(!svg.contains("<text x=\"0\""));
    }
}
