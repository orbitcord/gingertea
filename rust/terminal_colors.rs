//! Terminal output adaptation, after drawing: Apple Terminal needs indexed colors.
use ratatui::{buffer::Buffer, style::Color};
pub fn truecolor() -> bool {
    static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHE.get_or_init(detect_truecolor)
}
fn detect_truecolor() -> bool {
    let program = std::env::var("TERM_PROGRAM").unwrap_or_default();
    if program == "Apple_Terminal" {
        return false;
    }
    let color = std::env::var("COLORTERM")
        .unwrap_or_default()
        .to_ascii_lowercase();
    color == "truecolor"
        || color == "24bit"
        || ["iTerm.app", "WezTerm", "ghostty", "vscode"].contains(&program.as_str())
}
pub fn indexed(color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let table = nearest_table();
    let (ri, rd) = table[r as usize];
    let (gi, gd) = table[g as usize];
    let (bi, bd) = table[b as usize];
    let cube_distance = rd + gd + bd;
    let sum = r as i32 + g as i32 + b as i32;
    let gray = ((2 * sum - 18).div_euclid(60)).clamp(0, 23);
    let value = 8 + gray * 10;
    let gray_distance =
        (value - r as i32).pow(2) + (value - g as i32).pow(2) + (value - b as i32).pow(2);
    Color::Indexed(if gray_distance < cube_distance {
        232 + gray as u8
    } else {
        16 + (36 * ri + 6 * gi + bi)
    })
}
fn nearest_table() -> &'static [(u8, i32); 256] {
    static TABLE: std::sync::OnceLock<[(u8, i32); 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let levels = [0i32, 95, 135, 175, 215, 255];
        std::array::from_fn(|v| {
            let v = v as i32;
            let index = (0..6).min_by_key(|i| (levels[*i] - v).pow(2)).unwrap();
            (index as u8, (levels[index] - v).pow(2))
        })
    })
}
pub fn adapt(buffer: &mut Buffer, rgb: bool) {
    if !rgb {
        for cell in &mut buffer.content {
            cell.fg = indexed(cell.fg);
            cell.bg = indexed(cell.bg);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_palette_colors() {
        assert_eq!(indexed(Color::Rgb(255, 135, 0)), Color::Indexed(208));
        assert_eq!(indexed(Color::Rgb(175, 215, 135)), Color::Indexed(150));
        assert_eq!(indexed(Color::Rgb(18, 18, 18)), Color::Indexed(233));
        assert_eq!(indexed(Color::Reset), Color::Reset);
    }
}
