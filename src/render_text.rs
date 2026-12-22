use ttf_parser::{self, Face};

use crate::units::Font;

pub fn get_text_line_length(text: &str, face: &Face, font_size: &f32) -> f32 {
    let mut len = 0.;
    for char in text.chars() {
        let id = face.glyph_index(char);
        if let Some(glyph) = id {
            if let Some(width) = face.glyph_hor_advance(glyph) {
                len += width as f32 * font_size / face.units_per_em() as f32;
            }
        }
    }
    len
}

fn wrap_word<'a>(text: &'a str, face: &Face, font: &Font, max_length: &f32) -> Vec<&'a str> {
    let mut lines = Vec::new();
    let mut text = text;

    let dash_length = get_text_line_length("-", face, &font.size);
    while !text.is_empty() {
        // Loop from the length of text, down until it fits
        //for (i,_) in text.char_indices().skip(1); TODO
        for i in 0..text.len() {
            let last_point = text.len() - i;
            let test_slice = &text[..last_point];
            let dash_check = if i != 0 { dash_length } else { 0. };
            if get_text_line_length(test_slice, face, &font.size) + dash_check < *max_length {
                lines.push(test_slice);
                text = &text[last_point..];
                break;
            }
        }
    }

    lines
}

pub fn wrap_text(text: &str, face: &Face, font: &Font, max_length: &f32) -> Vec<String> {
    let mut char_indices = text.char_indices();
    let mut last_word = 0;
    let mut line_start = 0;
    let mut line_end = 0;
    let mut lines = Vec::new();
    // TODO clean up this mess or at least comment it a bit
    loop {
        let next = char_indices.next();
        if let Some(n) = next {
            if n.1 == ' ' || n.1 == '\n' || n.0 == text.len() - 1 {
                let line_slice = &text[line_start..n.0 + 1];
                let len = get_text_line_length(line_slice, face, &font.size);
                if len > *max_length {
                    let last_word_slice = &text[line_end..n.0 + 1];
                    // If the last word is longer than a line,
                    // slice the whole thing
                    if get_text_line_length(last_word_slice, face, &font.size) > *max_length {
                        let slice_lines = wrap_word(line_slice, face, font, max_length);
                        let mut chars_added = 0;
                        for line in 0..(slice_lines.len() - 1) {
                            chars_added += slice_lines[line].len();
                            lines.push(format!("{}-", slice_lines[line]));
                        }
                        // Cut off length of final slice
                        line_start = n.0 + 1 - slice_lines[slice_lines.len() - 1].len();
                        line_end = n.0;
                        //TODO
                    } else {
                        if line_end == 0 {
                            lines.push(String::from(line_slice));
                            line_start = n.0;
                        } else {
                            let last_line_slice = &text[line_start..line_end];
                            lines.push(String::from(last_line_slice));
                            line_start = line_end;
                            line_end = n.0;
                        }
                    }
                } else {
                    // Update for next line to end at this word
                    line_end = n.0;
                }
                last_word = n.0;
            }
        } else {
            let line_slice = &text[line_start..text.len()];
            lines.push(String::from(line_slice));
            break;
        }
    }
    lines
}
