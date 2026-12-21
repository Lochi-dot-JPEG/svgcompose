use ttf_parser::{self, Face};

use crate::units::Font;

pub fn get_text_line_length(text: &str, face: &Face, font_size: &f32) -> f32 {
    let mut len = 0.;
    for char in text.chars() {
        let id = face.glyph_index(char);
        if let Some(glyph) = id {
            if let Some(width) = face.glyph_hor_advance(glyph) {
                len += width as f32 * font_size / 1024.;
            }
        }
    }
    len
}

pub fn wrap_text<'a>(text: &'a str, face: &Face, font: &Font, max_length: &f32) -> Vec<&'a str> {
    let mut char_indices = text.char_indices();

    let mut last_word = 0;
    let mut line_start = 0;
    let mut line_end = 0;
    let mut lines = Vec::new();
    loop {
        let next = char_indices.next();
        if let Some(n) = next {
            if n.1 == ' ' || n.1 == '\n' || n.0 == text.len() - 1 {
                let line_slice = &text[line_start..n.0];
                let len = get_text_line_length(line_slice, face, &font.size);
                if len > *max_length {
                    if line_end == 0 {
                        lines.push(line_slice);
                    } else {
                        let last_line_slice = &text[line_start..line_end];
                        lines.push(last_line_slice);
                        line_start = line_end;
                        line_end = n.0;
                        // TODO check if this line is finished too??
                    }
                } else {
                    line_end = n.0;
                }
                last_word = n.0;
            }
        } else {
            let line_slice = &text[line_start..text.len()];
            lines.push(line_slice);
            break;
        }
    }
    lines
}
