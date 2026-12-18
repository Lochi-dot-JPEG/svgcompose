use ttf_parser::{self, Face};

use crate::units::Font;

pub fn get_text_line_length(text: &str, face: Face, font_size: &f32) -> f32 {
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

pub fn wrap_text(text: &str, face: Face, font: Font, max_length: f32) {
    let progress = 0;

    let mut char_indices = text.char_indices();

    let mut last_word = 0;
    loop {
        let next = char_indices.next();
        if let Some(n) = next {
            if n.1 == ' ' || n.1 == '\n' {
                println!("new word '{}'", &text[last_word..n.0]);
                last_word = n.0;
            }
        } else {
            break;
        }
    }
}
